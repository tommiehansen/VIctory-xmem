// SPDX-License-Identifier: GPL-3.0-or-later
// Engine fields and reservation classification adapted from Mandy #150
// (0db9a7e) and Larp AMD a02f9164, GPL-3.0-or-later.
//! Production lifecycle event adapter. Observe only: no refresh bypass,
//! GPU-owned admission or replica allocation is authorized by this module.

use crate::semantic_memory::{Registry, Span, Version};
use std::cell::{Cell, RefCell};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static GRAPHICS_EPOCH: AtomicU64 = AtomicU64::new(0);
static GRAPHICS_REVISION: AtomicU64 = AtomicU64::new(0);
// A published fully drained cut, not another ownership map. Every
// registry mutator invalidates it under the same lock before changing state.
#[cfg(windows)]
static GRAPHICS_CLEAN_CUT:AtomicU64=AtomicU64::new(0);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
#[cfg(windows)]
static PIECES_OPEN:AtomicBool=AtomicBool::new(false);
#[cfg(windows)]
static PIECES_BASE:AtomicU64=AtomicU64::new(0);
#[cfg(windows)]
static PIECES_END:AtomicU64=AtomicU64::new(0);
#[cfg(windows)]
static PIECE_DIRECTORY_REVISION:AtomicU64=AtomicU64::new(0);

pub fn active() -> bool { ACTIVE.load(Ordering::Acquire) }

fn with_registry(f: impl FnOnce(&mut Registry)) {
    if !active() { return; }
    let mut registry = REGISTRY.get().expect("activated registry")
        .lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(windows)]
    if GRAPHICS_CLEAN_CUT.load(Ordering::Relaxed)!=0 {
        GRAPHICS_CLEAN_CUT.store(0,Ordering::Release);
    }
    f(&mut registry);
    GRAPHICS_EPOCH.store(registry.graphics.published_epoch(), Ordering::Release);
    GRAPHICS_REVISION.store(registry.graphics.revision(),Ordering::Release);
    #[cfg(windows)]
    if PIECES_OPEN.load(Ordering::Relaxed){PIECE_DIRECTORY_REVISION.store(registry.piece_directory_revision(),Ordering::Release);}
}

#[cfg(windows)]
fn read_registry<T>(f:impl FnOnce(&Registry)->T)->Option<T>{
    let r=REGISTRY.get()?.lock().unwrap_or_else(|e|e.into_inner());
    Some(f(&r))
}

/// Called before title execution, only after all lifecycle hooks succeeded.
pub fn hooked() {
    REGISTRY.get_or_init(|| Mutex::new(Registry::default()));
    ACTIVE.store(true, Ordering::Release);
}

#[derive(Clone, Copy)]
struct Creation {
    object: usize,
    allocates: bool,
    initial_data: bool,
    ring: bool,
    streamed:Option<(Version,Span)>,
}

#[derive(Clone, Copy)]
struct Resource {
    mem_flags: u16,
    bind: u16,
    memory: usize,
    len: usize,
    lock_offset:usize,
}

impl Resource {
    fn candidate(self, creation: Creation) -> bool {
        creation.allocates && !creation.ring
            && self.mem_flags & 4 != 0 && self.mem_flags & 3 <= 1
            && self.mem_flags & 0x1f80 != 0x980
            && self.mem_flags & 0x10 == 0
            && self.bind & (0x80 | 0x100) == 0
    }
}

thread_local! {
    static CREATING: RefCell<Vec<Creation>> = const { RefCell::new(Vec::new()) };
    static RING_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// All ring classes are excluded until GPU ownership and ordering are proved.
pub fn ring(entering: bool) {
    if !active() { return; }
    RING_DEPTH.with(|depth| {
        if entering {
            depth.set(depth.get().checked_add(1).expect("ring depth"));
        } else {
            depth.set(depth.get().saturating_sub(1));
        }
    });
}

unsafe fn load<T: Copy>(at: usize) -> T {
    // SAFETY: caller provides a live engine field of the validated build.
    unsafe { (at as *const T).read_unaligned() }
}

unsafe fn resource_at(object: usize) -> Resource {
    // SAFETY: the title's buffer header is live for the callback.
    unsafe {
        let flags=load::<u16>(object+0x10);
        Resource {
            mem_flags:flags,
            lock_offset:if flags&0x2040!=0{load::<u32>(object+0x14) as usize}else{0},
            bind: load(object + 0xe),
            memory: load::<u64>(object + 0x18) as usize,
            len: (load::<u32>(object + 8) as usize)
                * usize::from(load::<u16>(object + 0xc) & 0xfff),
        }
    }
}

fn created(registry: &mut Registry, object: usize, resource: Resource, before: Creation,aliased:bool) {
    if let Some((version,span))=before.streamed{
        // The creation replacement prepared the piece before making the
        // resource/view. The wrapper must not allocate a second lifetime.
        assert!(!aliased && registry.version(object)==Some(version) && registry.current(version)
            && registry.object_span(object)==Some(span) && Span::new(resource.memory,resource.len)==Some(span)
            && if resource.mem_flags&0x1f80==0x1600{
                registry.object_dynamic_lock(object) &&
                    registry.object_lock_span(object).is_some_and(|s|s.start()==span.start() && s.contains(span))
            }else{
                !registry.object_dynamic_lock(object) &&
                    resource.memory.checked_add(resource.lock_offset).and_then(|at|Span::new(at,resource.len))==registry.object_lock_span(object)
            },
            "streamed creation identity changed");
        return;
    }
    if let Some(span) = Span::new(resource.memory, resource.len) {
        let eligible = !aliased && before.object == object && resource.candidate(before)
            && registry.in_write_combined(span);
        registry.allocate(object, span, eligible, before.initial_data);
    } else {
        registry.invalidate_object(object);
    }
}

/// # Safety
/// object and nonzero init are the live records passed to the verified hook.
pub unsafe fn create(object: usize, init: usize, done: Option<bool>) {
    if !active() || object == 0 { return; }
    match done {
        None => {
            with_registry(|r| r.release(object));
            // SAFETY: the engine's initial-data record is live.
            let (allocates, initial_data) = if init == 0 { (true, false) }
                else { unsafe { (load::<u64>(init + 0x10) == 0, load::<u64>(init) != 0) } };
            CREATING.with(|stack| stack.borrow_mut().push(Creation {
                object, allocates, initial_data,
                ring: RING_DEPTH.with(|d| d.get() != 0),
                streamed:None,
            }));
        }
        Some(ok) => {
            let before = CREATING.with(|stack| {
                let mut stack = stack.borrow_mut();
                let before = stack.pop();
                if before.is_none_or(|b| b.object != object) {
                    stack.clear();
                    None
                } else { before }
            });
            let Some(before) = before else {
                with_registry(Registry::invalidate_all);
                return;
            };
            if ok {
                // SAFETY: successful creation returned a live resource.
                let resource = unsafe { resource_at(object) };
                // Prepared streamed placement already passed the mapping
                // gate; an actual intervening alias invalidates its version.
                // An unrelated busy mapping gate is not proof of aliasing.
                if before.streamed.is_some(){
                    with_registry(|r|created(r,object,resource,before,false));
                    return;
                }
                // The alias lookup and generation publication must be one
                // classification against the existing remap transaction.
                #[cfg(windows)]
                if crate::watch::stable_mapping(||{
                    let aliased=crate::inplace::semantic_aliased(resource.memory,resource.len);
                    with_registry(|r|created(r,object,resource,before,aliased));
                }).is_none(){
                    with_registry(|r|created(r,object,resource,before,true));
                }
                #[cfg(not(windows))]
                with_registry(|r|created(r,object,resource,before,false));
            }else if before.streamed.is_some(){
                with_registry(|r|r.release(object));
            }
        }
    }
}

unsafe fn lock_fields(lock: usize) -> (usize, Option<Span>, u8) {
    // SAFETY: caller provides the live lock record from the verified hook.
    unsafe {
        (load::<u64>(lock + 0x30) as usize,
         Span::new(load::<u64>(lock) as usize, load::<u32>(lock + 0x18) as usize),
         load::<u8>(lock + 0x3c))
    }
}

/// # Safety
/// lock is the live successful engine lock record.
pub unsafe fn locked(lock: usize) {
    if !active() || lock == 0 { return; }
    let (object, span, mode) = unsafe { lock_fields(lock) };
    with_registry(|r|{
        #[cfg(windows)]
        if r.confirm_native_lock(lock,object,span,mode){return;}
        r.lock_open_fields(lock,object,span,mode);
    });
}

/// # Safety
/// lock is the live engine unlock record.
pub unsafe fn unlocking(lock: usize) {
    if !active() || lock == 0 { return; }
    let (object, span, mode) = unsafe { lock_fields(lock) };
    #[cfg(windows)]
    if pieces_open(){
        if let Some((old,range,needs))=read_registry(|r|r.piece_unlock_plan(lock,object,span,mode)).flatten(){
            let host=crate::host::host().expect("piece host");
            let mut arena=needs.then(||crate::host::send::EventStaging::reserve_piece(host,range.len())
                .unwrap_or_else(||crate::host::fail(format_args!("piece unlock staging refused"))));
            for _ in 0..2{
                let copied=crate::watch::stable_mapping(||{
                    if !private_piece_system(range.start(),range.len()){return None;}
                    let mut copied=None;
                    with_registry(|r|{
                        copied=r.close_piece_lock(lock,old,range,arena.take());
                        if copied==Some(true){PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
                    });
                    copied
                }).flatten();
                match copied{
                    Some(true)=>return,
                    Some(false)=>arena=Some(crate::host::send::EventStaging::reserve_piece(host,range.len())
                        .unwrap_or_else(||crate::host::fail(format_args!("piece unlock staging refused")))),
                    None=>break,
                }
            }
            crate::host::fail(format_args!("live piece unlock could not publish exact bytes"));
        }
    }
    with_registry(|r|r.lock_close_fields(lock,object,span,mode));
}

/// # Safety
/// parts is the live release record, as in Mandy #150.
pub unsafe fn parts_released(parts: usize) {
    if !active() || parts == 0 { return; }
    let memory = unsafe { load::<u64>(parts + 0x18) as usize };
    with_registry(|r|r.release_parts(memory));
}

/// # Safety
/// object is the live buffer object about to be released.
pub unsafe fn buffer_releasing(object: usize) {
    with_registry(|r| r.release(object));
}

pub fn reserved(at: usize, len: usize, kind: u32, flags: u64, protect: u32) {
    if !active() { return; }
    if let Some(span) = Span::new(at, len) {
        with_registry(|r| r.reserve(span, kind, flags, protect));
    }
}

pub fn invalidated(at: usize, len: usize) {
    if !active() { return; }
    if let Some(span) = Span::new(at, len) {
        with_registry(|r| r.invalidate(span));
    } else if len != 0 {
        with_registry(Registry::invalidate_all);
    }
}

/// Open the exact reserved synthetic aperture after the unified title hook
/// transaction. This does not certify any buffer or rewrite its address.
/// # Safety
/// The caller owns the entire reserved aperture until shutdown.
#[cfg(windows)]
pub unsafe fn open_pieces(base:u64,slots:u32)->bool {
    crate::memory::admit_piece_aperture(base,slots,||{
        let mut opened=false;
        with_registry(|r|opened=r.open_pieces(base,slots));
        if opened {
            PIECES_BASE.store(base,Ordering::Relaxed);
            PIECES_END.store(base+u64::from(slots)*(256<<20),Ordering::Relaxed);
            PIECE_DIRECTORY_REVISION.store(1,Ordering::Release);
            PIECES_OPEN.store(true,Ordering::Release);
        }
        opened
    })
}

#[cfg(windows)]
pub fn holds_piece(address:u64,len:usize)->bool {
    // The aperture is immutable after its release publication. Only
    // actual placement lookup needs the registry lock.
    pieces_open() && len!=0 && address>=PIECES_BASE.load(Ordering::Relaxed) &&
        address.checked_add(len as u64).is_some_and(|end|end<=PIECES_END.load(Ordering::Relaxed))
}

#[cfg(windows)]
pub(crate) fn pieces_open()->bool {PIECES_OPEN.load(Ordering::Acquire)}

#[cfg(windows)]
pub(crate) fn piece_aperture()->Option<(u64,u64)>{
    pieces_open().then(||(PIECES_BASE.load(Ordering::Relaxed),PIECES_END.load(Ordering::Relaxed)))
}

#[cfg(windows)]
pub(crate) fn piece_overlaps(address:u64,len:usize)->bool {
    pieces_open() && len!=0 && address<PIECES_END.load(Ordering::Relaxed)
        && address.saturating_add(len as u64)>PIECES_BASE.load(Ordering::Relaxed)
}

#[cfg(windows)]
pub(crate) fn piece_view(address:u64,len:usize)->Option<crate::semantic_pieces::native::View> {
    if !PIECES_OPEN.load(Ordering::Acquire){return None;}
    read_registry(|r|r.piece_view(address,len)).flatten()
}

// Both guest GPU and original system addresses can name the same
// native value. Resolve both before choosing a raw CPU fallback.
#[cfg(windows)]
pub(crate) fn native_value_address(address:u64,len:usize)->Result<Option<(u64,u64)>,()>{
    if !pieces_open() || address==0{return Ok(None);}
    if piece_overlaps(address,len){
        let view=piece_view(address,len).ok_or(())?;
        return Ok(Some((address,view.version.lifetime)));
    }
    let span=Span::new(usize::try_from(address).map_err(|_|())?,len).ok_or(())?;
    read_registry(|r|r.native_value_address(span)).ok_or(())?
}

#[cfg(windows)]
pub(crate) fn piece_directory_revision()->u64{PIECE_DIRECTORY_REVISION.load(Ordering::Acquire)}

#[cfg(windows)]
pub(crate) fn piece_directory(reader:bool,known:u64)->Option<(Option<std::sync::Arc<crate::semantic_pieces::DirectoryReader>>,u64,Option<Vec<crate::semantic_pieces::native::DirectorySlot>>)> {
    if !pieces_open(){return None;}
    let mut result=None;
    with_registry(|r|result=r.piece_directory(reader,known));result
}

#[cfg(windows)]
pub(crate) fn piece_tail(address:u64)->Option<crate::semantic_pieces::native::View>{
    if !piece_overlaps(address,1){return None;}
    read_registry(|r|r.piece_tail(address)).flatten()
}

/// The CPU must never dereference a reserved synthetic GPU address.
/// Only a current immutable piece provides an exact system range.
#[cfg(windows)]
pub(crate) fn piece_readable(address:u64,len:usize)->Option<u64>{
    if !piece_overlaps(address,len.max(1)){return Some(address);}
    let view=piece_view(address,len.max(1))?;
    view.cpu_current.then_some(view.system as u64)
}

#[cfg(windows)]
pub(crate) fn declare_piece_writer(list:&crate::host::HostList,address:u64,len:usize)->Option<crate::semantic_pieces::native::View>{
    declare_piece_writer_inner(list,address,len,false)
}

#[cfg(windows)]
pub(crate) fn declare_piece_directory_writer(list:&crate::host::HostList,address:u64,len:usize)->Option<crate::semantic_pieces::native::View>{
    declare_piece_writer_inner(list,address,len,true)
}

#[cfg(windows)]
fn declare_piece_writer_inner(list:&crate::host::HostList,address:u64,len:usize,directory:bool)->Option<crate::semantic_pieces::native::View>{
    if !pieces_open(){return None;}
    let mut result=None;
    // Register the pending GPU writer before releasing ownership authority.
    with_registry(|r|result=(if directory{r.declare_piece_directory_writer(address,len)}else{r.declare_piece_writer(address,len)}).map(|view|{
        let writer=view.binding.writer(view.system,view.len);
        (view,writer)
    }));
    let (view,writer)=result?;
    view.binding.retain(list);
    list.keep_piece_writer(writer);
    Some(view)
}

#[cfg(all(windows,test))]
static PIECE_MAP_READBACKS:AtomicU64=AtomicU64::new(0);
#[cfg(all(windows,test))]
static PIECE_MAP_READBACK_BYTES:AtomicU64=AtomicU64::new(0);

#[cfg(all(windows,test))]
pub(crate) fn test_piece_map_readbacks()->u64{PIECE_MAP_READBACKS.load(Ordering::Relaxed)}

#[cfg(all(windows,test))]
pub(crate) fn test_piece_map_readback_bytes()->u64{PIECE_MAP_READBACK_BYTES.load(Ordering::Relaxed)}

/// Explicit synchronized readback only. No ordinary CPU probe may trigger
/// a GPU wait or turn GPU ownership into immutable CPU ownership.
/// The caller owns a live, CPU-accessible title allocation and its access
/// ordering (Map/lock contract); unsubmitted writers are refused.
#[cfg(windows)]
pub unsafe fn readback_piece(address:u64,len:usize)->Option<usize>{
    unsafe{readback_piece_inner(address,len,None,None,false)}.map(|(view,_,_)|view.system)
}

/// Native title lock: reserve the exact access before returning the
/// pointer, so the shared post-lock observer only confirms the ABI.
#[cfg(windows)]
pub unsafe fn prepare_piece_lock(lock:usize,object:usize,address:u64,len:usize,mode:u8)->Option<usize>{
    if !matches!(mode,1..=5){return None;}
    unsafe{readback_piece_inner(address,len,Some((lock,object,mode)),None,false)}.map(|(view,_,_)|view.system)
}

#[cfg(windows)]
unsafe fn readback_piece_inner(address:u64,len:usize,lock:Option<(usize,usize,u8)>,
    expected:Option<&crate::semantic_pieces::native::View>,map:bool)
    ->Option<(crate::semantic_pieces::native::View,u64,Option<crate::semantic_pieces::native::MapLease>)>{
    if len==0 || !pieces_open() || !crate::safecopy::on(){return None;}
    let host=crate::host::host()?;
    crate::queue::before_sync();
    let (view,stamp)=read_registry(|r|{
        let view=r.piece_view(address,len)?;
        if !r.piece_readback_allowed(view.version) ||
            expected.is_some_and(|prior|!view.same_view(prior)){return None;}
        if let Some((lock,object,mode))=lock{
            let span=Span::new(view.system,len)?;
            if !r.can_begin_native_lock(lock,object,span,mode,view.version){return None;}
        }
        let stamp=view.binding.read_stamp()?;
        Some((view,stamp))
    }).flatten()?;
    let finish=|r:&mut Registry,current:&crate::semantic_pieces::native::View|{
        if let Some((lock,object,mode))=lock{
            let Some(span)=Span::new(current.system,len)else{return false;};
            r.begin_native_lock(lock,object,span,mode,current.version)
        }else{true}
    };
    let mut lease=None;
    if view.cpu_current || lock.is_some_and(|(_,_,mode)|matches!(mode,2|4)){
        // Even a CPU-current or write-only access must prove the system
        // mapping has not changed before publishing the pointer/lock.
        let ok=crate::watch::stable_mapping(||{
            if !private_piece_system(view.system,len) ||
                !crate::texture::committed(view.system as *const u8,len){return false;}
            let mut ok=false;
            with_registry(|r|{
                let Some(current)=r.piece_view(address,len)else{return;};
                if current.same_view(&view) && current.version==view.version &&
                    r.piece_readback_allowed(current.version) && current.binding.read_stamp()==Some(stamp){
                    if map{
                        lease=unsafe{current.binding.map_scope(current.system,len,stamp,None)};
                        if lease.is_none(){return;}
                    }
                    ok=finish(r,&current);
                }
            });
            ok
        }).unwrap_or(false);
        return ok.then_some((view,stamp,lease));
    }
    if !view.gpu_owned || view.read_only{return None;}
    if map && lock.is_none(){
        // A still-live alias already owns the complete requested CPU
        // interval. Keep the existing synchronization and mapping proofs,
        // but do not allocate, submit or overwrite any covered bytes.
        let covered=crate::watch::stable_mapping(||{
            if !private_piece_system(view.system,len) ||
                !crate::texture::committed(view.system as *const u8,len){return None;}
            read_registry(|r|{
                let current=r.piece_view(address,len)?;
                if !current.same_view(&view) || current.version!=view.version ||
                    !r.piece_readback_allowed(current.version){return None;}
                current.binding.map_scope_covered(current.system,len,stamp)
            }).flatten()
        }).flatten();
        if let Some(covered)=covered{return Some((view,stamp,Some(covered)));}
    }
    // A one-gap plan is advisory until landing. Keep the ordinary full
    // path as a bounded retry if CPU scope coverage changes in flight.
    let gap=if map{view.binding.map_single_gap(view.system,len,stamp)}else{None};
    for (from,to) in gap.into_iter().chain(std::iter::once((0,len))){
        let captured=to.checked_sub(from)?;
        if captured==0{return None;}
        let back=host.read_back_buffer(captured as u64)?;
        let list=host.new_list().ok()?;
        view.binding.retain(&list);list.keep(&back);
        if map{list.mark_map_landing_readback();}
        unsafe{list.list.CopyBufferRegion(&back,0,view.binding.buffer(),view.offset.checked_add(from as u64)?,captured as u64);}
        list.close();
        host.execute(&[&list]);
        #[cfg(test)]
        if map{
            PIECE_MAP_READBACKS.fetch_add(1,Ordering::Relaxed);
            PIECE_MAP_READBACK_BYTES.fetch_add((to-from) as u64,Ordering::Relaxed);
        }
        if unsafe{host.device.GetDeviceRemovedReason()}.is_err(){return None;}
        let mut mapped=std::ptr::null_mut();
        unsafe{back.Map(0,None,Some(&mut mapped)).ok()?;}
        if mapped.is_null(){return None;}
        let ok=crate::watch::stable_mapping(||{
            if !private_piece_system(view.system,len) ||
                !crate::texture::committed(view.system as *const u8,len){return false;}
            let _guard=crate::watch::piece_readback_writing(view.system,len);
            let mut copied=false;
            with_registry(|r|{
                let Some(current)=r.piece_view(address,len)else{return;};
                if !current.same_view(&view) || current.version!=view.version ||
                    !r.piece_readback_allowed(current.version) ||
                    current.binding.read_stamp()!=Some(stamp){return;}
                // A new CPU scope cannot overwrite bytes of another live
                // alias. For an explicit non-Map readback, refuse overlapping
                // scopes rather than replacing unannounced CPU writes.
                if map{
                    lease=unsafe{current.binding.map_scope_captured(current.system,len,stamp,Some(mapped.cast::<u8>()),(from,to))};
                    if lease.is_none(){return;}
                }else{
                    if current.binding.has_mapped_overlap(current.system,len){return;}
                    if !unsafe{crate::safecopy::copy_event(view.system as *mut u8,mapped.cast::<u8>(),len)}{return;}
                }
                copied=finish(r,&current);
            });
            if copied{crate::watch::wrote(view.system,len);}
            copied
        }).unwrap_or(false);
        unsafe{back.Unmap(0,None);}
        if ok{return Some((view,stamp,lease));}
        if from==0 && to==len{return None;}
    }
    None
}

// Wait probes cannot treat an unmapped synthetic address as satisfied.
// Recording/joining probes never wait for the GPU. Only the queue worker's
// readiness check may perform the existing synchronized native readback.
#[cfg(windows)]
pub(crate) fn native_wait_value(address:u64,len:usize,lifetime:u64,synchronous:bool)->Option<u64>{
    if !matches!(len,4|8) || lifetime==0{return None;}
    let initial=piece_view(address,len)?;
    if initial.version.lifetime!=lifetime{return None;}
    let (view,stamp)=if synchronous{
        let (view,stamp,_)=unsafe{readback_piece_inner(address,len,None,Some(&initial),false)}?;
        (view,stamp)
    }else{
        if !initial.cpu_current{return None;}
        let stamp=initial.binding.read_stamp()?;
        (initial,stamp)
    };
    crate::watch::stable_mapping(||{
        if !private_piece_system(view.system,len) ||
            !crate::texture::committed(view.system as *const u8,len){return None;}
        read_registry(|r|{
            let current=r.piece_view(address,len)?;
            if !current.same_view(&view) || current.version!=view.version ||
                current.version.lifetime!=lifetime ||
                current.binding.read_stamp()!=Some(stamp) || !r.piece_readback_allowed(current.version){
                return None;
            }
            let mut raw=[0u8;8];
            read_exact(current.system,&mut raw[..len]).then(||u64::from_le_bytes(raw))
        }).flatten()
    }).flatten()
}

// Keep only the last fence-ordered scalar observation on this worker.
// No resource lease or independent ownership map is introduced. Every
// reuse requires the live registry version and the same writer stamp.
#[cfg(windows)]
#[derive(Clone,Copy)]
struct WaitObservation{
    version:Version,
    address:u64,
    len:usize,
    stamp:u64,
    value:u64,
}

#[cfg(windows)]
thread_local!{
    static WAIT_OBSERVATION:Cell<Option<WaitObservation>>=const{Cell::new(None)};
    #[cfg(test)]
    static WAIT_READBACKS:Cell<u64>=const{Cell::new(0)};
}

#[cfg(all(windows,test,feature="diagnostics"))]
pub(crate) fn test_wait_readbacks()->u64{WAIT_READBACKS.get()}

// Queue readiness observes the already submitted GPU contents, not a
// future writer merely recorded on another list. Unlike Map, this
// readback never updates the system snapshot or grants CPU ownership.
// The synchronous host submission orders the probe after prior work;
// the exact placement and generation must still be live on return.
#[cfg(windows)]
pub(crate) fn native_queue_wait_value(address:u64,len:usize,lifetime:u64)->Option<u64>{
    if !matches!(len,4|8) || lifetime==0{return None;}
    if let Some(value)=native_wait_value(address,len,lifetime,false){return Some(value);}
    let (view,stamp,cached)=read_registry(|r|{
        let v=r.piece_view(address,len)?;
        if v.version.lifetime!=lifetime || !v.gpu_owned || v.read_only ||
            !r.piece_readback_allowed(v.version){return None;}
        let stamp=v.binding.read_stamp();
        let cached=stamp.and_then(|stamp|WAIT_OBSERVATION.get().filter(|old|
            old.version==v.version && old.address==address && old.len==len && old.stamp==stamp))
            .map(|old|old.value);
        Some((v,stamp,cached))
    }).flatten()?;
    if let Some(value)=cached{return Some(value);}
    let host=crate::host::host()?;
    let back=host.read_back_buffer(len as u64)?;
    let list=host.new_list().ok()?;
    view.binding.retain(&list);list.keep(&back);
    unsafe{list.list.CopyBufferRegion(&back,0,view.binding.buffer(),view.offset,len as u64);}
    list.close();host.execute(&[&list]);
    #[cfg(test)]
    WAIT_READBACKS.set(WAIT_READBACKS.get()+1);
    if unsafe{host.device.GetDeviceRemovedReason()}.is_err(){return None;}
    let mut mapped=std::ptr::null_mut();
    unsafe{back.Map(0,None,Some(&mut mapped)).ok()?;}
    if mapped.is_null(){return None;}
    let mut raw=[0u8;8];
    unsafe{
        std::ptr::copy_nonoverlapping(mapped.cast::<u8>(),raw.as_mut_ptr(),len);
        back.Unmap(0,None);
    }
    read_registry(|r|{
        let current=r.piece_view(address,len)?;
        if !current.same_view(&view) || current.version!=view.version ||
            !r.piece_readback_allowed(current.version){return None;}
        let value=u64::from_le_bytes(raw);
        // Pending writers can submit without changing the generation.
        // Never memoize their prior contents; a closed-list replay also
        // advances the writer stamp on every actual submission.
        if let Some(stamp)=stamp.filter(|&stamp|current.binding.read_stamp()==Some(stamp)){
            WAIT_OBSERVATION.set(Some(WaitObservation{version:current.version,address,len,stamp,value}));
        }
        Some(value)
    }).flatten()
}

// A scoped D3D12 Map is not the title's exclusive lock. Retain the exact
// placement and GPU-writer stamp until an explicit Unmap announces bytes.
// The caller must order CPU access against GPU work, as with D3D12 Map.
#[cfg(windows)]
pub(crate) unsafe fn map_piece_snapshot(address:u64,len:usize,
    expected:&crate::semantic_pieces::native::View)
    ->Option<(crate::semantic_pieces::native::View,u64,crate::semantic_pieces::native::MapLease)>{
    let (view,stamp,lease)=unsafe{readback_piece_inner(address,len,None,Some(expected),true)}?;
    Some((view,stamp,lease?))
}

// CPU-only fills can advance the generation while an alias is mapped.
// The original placement, system view, ownership and GPU writer stamp
// must remain exact. A generation advance by itself does not invalidate
// an already exposed CPU pointer to that same allocation.
#[cfg(windows)]
fn mapped_view_compatible(current:&crate::semantic_pieces::native::View,
    expected:&crate::semantic_pieces::native::View,stamp:u64)->bool{
    current.same_view(expected) && current.system==expected.system &&
        current.version.lifetime==expected.version.lifetime &&
        current.version.span==expected.version.span &&
        (current.version.owner==expected.version.owner || (!current.read_only && !expected.read_only &&
            expected.version.owner==crate::semantic_memory::Ownership::Immutable && current.version.owner==crate::semantic_memory::Ownership::GpuMutable)) &&
        current.version.generation>=expected.version.generation &&
        current.binding.read_stamp()==Some(stamp)
}

#[cfg(windows)]
pub(crate) fn mapped_piece_current(address:u64,len:usize,
    expected:&crate::semantic_pieces::native::View,stamp:u64)->bool{
    crate::watch::stable_mapping(||{
        if !private_piece_system(expected.system,len) ||
            !crate::texture::committed(expected.system as *const u8,len){return false;}
        read_registry(|r|r.piece_view(address,len).is_some_and(|view|
            mapped_view_compatible(&view,expected,stamp) &&
                r.piece_readback_allowed(view.version))).unwrap_or(false)
    }).unwrap_or(false)
}

// Only open CPU scopes actually read during persistent-map preparation.
// Gather under the registry lock, then drop it before waiting for a flight.
#[cfg(windows)]
pub(crate) fn persistent_map_read_ranges(wanted:Option<&std::collections::BTreeSet<usize>>)->Option<Vec<(usize,usize)>>{
    read_registry(|r|{
        let mut ranges=Vec::new();
        for view in r.mapped_piece_views(wanted){
            view.binding.append_mapped_ranges(&mut ranges);
        }
        ranges
    })
}

// An open D3D12 Map is a CPU write source even without Unmap. Capture
// only live, consumed DEFAULT pieces, with the original submission lock
// held and before recorded GPU writers advance their submission stamp.
// A dynamic directory consumer may address any live piece.
#[cfg(windows)]
pub(crate) fn flush_persistent_maps(host:&crate::host::Host,wanted:Option<&std::collections::BTreeSet<usize>>)->bool{
    if !crate::semantic_pieces::native::maps_active(){return true;}
    let planned=crate::watch::stable_mapping(||read_registry(|r|{
        let mut writes=Vec::new();
        for view in r.mapped_piece_views(wanted){
            if !r.piece_readback_allowed(view.version) ||
                !private_piece_system(view.system,view.len) ||
                !crate::texture::committed(view.system as *const u8,view.len){return None;}
            let (stamp,changes)=view.binding.mapped_changes()?;
            for (span,bytes) in changes{writes.push((view.clone(),stamp,span,bytes));}
        }
        Some(writes)
    }).flatten()).flatten();
    let Some(planned)=planned else{return false;};
    if planned.is_empty(){return true;}
    let Some(size)=planned.iter().try_fold(0usize,|sum,(_,_,span,_)|
        sum.checked_add(span.len().checked_next_multiple_of(16)?))else{return false;};
    let Some(mut arena)=crate::host::send::EventStaging::reserve_piece(host,size)else{return false;};
    let mut writes=Vec::new();
    if writes.try_reserve_exact(planned.len()).is_err(){return false;}
    for (view,stamp,span,bytes) in planned{
        let Some(source)=arena.capture_snapshot(&bytes)else{return false;};
        writes.push((view,stamp,span,bytes,source));
    }
    crate::watch::stable_mapping(||{
        if writes.iter().any(|(view,_,_,_,_)|!private_piece_system(view.system,view.len) ||
            !crate::texture::committed(view.system as *const u8,view.len)){return false;}
        let mut queued=false;
        with_registry(|r|{
            queued=r.queue_persistent_map_writes(writes);
            if queued{PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
        });
        queued
    }).unwrap_or(false)
}

// Read back only live Map intervals of actual GPU writers. This command
// is executed after the producer body in a separate queue call and before
// its real fence; landing precedes title fence signals on both host routes.
#[cfg(windows)]
pub(crate) struct PersistentMapReadback{
    // Eager directory returns share the ordered postlude and landing
    // path, but own a separate exact mapping ticket.
    eager:Option<crate::texback::RawWrite>,
    address:u64,
    view:crate::semantic_pieces::native::View,
    gpu_stamp:u64,
    stamp:u64,
    spans:Vec<(Span,usize)>,
    waiting:Vec<(usize,usize)>,
    back:Option<windows::Win32::Graphics::Direct3D12::ID3D12Resource>,
}

#[cfg(windows)]
impl PersistentMapReadback{
    pub(crate) fn ranges(&self)->impl Iterator<Item=(usize,usize)>+'_{
        self.waiting.iter().copied()
    }

    pub(crate) fn has_copy(&self)->bool{self.back.is_some()}

    pub(crate) unsafe fn record(&self,list:&windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList){
        let Some(back)=&self.back else{return;};
        for (span,at) in &self.spans{
            let offset=self.view.offset.checked_add((span.start()-self.view.system) as u64).expect("mapped readback offset");
            unsafe{list.CopyBufferRegion(back,*at as u64,self.view.binding.buffer(),offset,span.len() as u64);}
        }
    }

    pub(crate) fn land(self)->bool{
        if self.eager.as_ref().is_some_and(|ticket|!ticket.valid()){return true;}
        let mut data=std::ptr::null_mut();
        if let Some(back)=&self.back{
            if unsafe{back.Map(0,None,Some(&mut data))}.is_err() || data.is_null(){return false;}
        }
        let address=self.address;
        let ok=crate::watch::stable_mapping(||{
            // A retired resource no longer grants any CPU pointer. Its
            // retained readback may finish, but must never touch a reused
            // title allocation.
            let live=read_registry(|r|r.piece_view(address,self.view.len)).flatten();
            let Some(live)=live else{return true;};
            if !live.same_view(&self.view) || live.version.lifetime!=self.view.version.lifetime{return true;}
            if !private_piece_system(live.system,live.len) ||
                !crate::texture::committed(live.system as *const u8,live.len){return false;}
            let _guard=(!self.spans.is_empty()).then(||crate::watch::piece_readback_writing(live.system,live.len));
            let landed=if let Some(ticket)=&self.eager{
                ticket.with_live(||read_registry(|r|{
                    let Some(current)=r.piece_view(address,self.view.len)else{return true;};
                    if !current.same_view(&self.view) || current.version.lifetime!=self.view.version.lifetime{return true;}
                    if !r.piece_readback_allowed(current.version) ||
                        !current.binding.mapped_stamp_current(self.gpu_stamp){return false;}
                    // The declared GPU destination is the sole returned
                    // range. Do not copy it back to the GPU or promote
                    // unrelated bytes to CPU-current ownership.
                    for (span,offset) in &self.spans{
                        let src=unsafe{data.cast::<u8>().add(*offset)};
                        if !unsafe{crate::safecopy::copy_event(span.start() as *mut u8,src,span.len())}{return false;}
                        current.binding.mapped_published(*span,unsafe{std::slice::from_raw_parts(src,span.len())});
                    }
                    true
                }).unwrap_or(false)).unwrap_or(true)
            }else{read_registry(|r|{
                let Some(current)=r.piece_view(address,self.view.len)else{return true;};
                if !current.same_view(&self.view) || current.version.lifetime!=self.view.version.lifetime{return true;}
                if !r.piece_readback_allowed(current.version){return false;}
                unsafe{current.binding.land_mapped_readback(self.gpu_stamp,self.stamp,&self.spans,data.cast::<u8>())}
            }).unwrap_or(false)};
            if landed{
                for (span,_) in &self.spans{crate::watch::wrote(span.start(),span.len());}
            }
            landed
        }).unwrap_or(false);
        if let Some(back)=&self.back{unsafe{back.Unmap(0,None);}}
        ok
    }
}

#[cfg(windows)]
pub(crate) fn prepare_persistent_map_readbacks(host:&crate::host::Host,
    writers:&std::collections::BTreeMap<usize,Vec<(usize,usize)>>)->Option<Vec<PersistentMapReadback>>{
    if writers.is_empty() || !crate::semantic_pieces::native::maps_active(){return Some(Vec::new());}
    let ids=writers.keys().copied().collect::<std::collections::BTreeSet<_>>();
    let plans=read_registry(|r|{
        let mut plans=Vec::new();
        for view in r.mapped_piece_views(Some(&ids)){
            let writes=writers.get(&view.binding.identity())?;
            let (gpu_stamp,stamp,spans,waiting)=view.binding.mapped_readback_plan(writes)?;
            if !waiting.is_empty(){plans.push((view,gpu_stamp,stamp,spans,waiting));}
        }
        Some(plans)
    }).flatten()?;
    let mut readbacks=Vec::new();
    for (view,gpu_stamp,stamp,spans,waiting) in plans{
        let mut total=0usize;
        let mut ranges=Vec::new();
        for span in spans{
            ranges.push((span,total));
            total=total.checked_add(span.len())?;
        }
        let back=if total==0{None}else{Some(host.read_back_buffer(total as u64)?)};
        let address=view.binding.synthetic_address();
        readbacks.push(PersistentMapReadback{eager:None,address,view,gpu_stamp,stamp,spans:ranges,waiting,back});
    }
    Some(readbacks)
}

// A CPU-return request retains the original exact placement and mapping.
// Resolve it at submission, after writer stamps have advanced. Retirement
// is a no-op, not an invitation to land into the next allocation.
#[cfg(windows)]
#[derive(Clone)]
pub(crate) struct DirectoryReturn{
    address:u64,
    view:crate::semantic_pieces::native::View,
    ticket:crate::texback::RawWrite,
}

#[cfg(windows)]
impl DirectoryReturn{
    pub(crate) fn new(address:u64,view:&crate::semantic_pieces::native::View)->Option<Self>{
        if view.read_only || view.len==0{return None;}
        let ticket=crate::texback::RawWrite::new(view.system,view.len)?;
        Some(Self{address,view:view.clone(),ticket})
    }

    pub(crate) fn range(&self)->(usize,usize){self.ticket.range()}

    pub(crate) fn key(&self)->(usize,usize,usize){
        (self.view.binding.identity(),self.view.system,self.view.len)
    }

    pub(crate) fn prepare(&self,host:&crate::host::Host)->Option<Option<PersistentMapReadback>>{
        if !self.ticket.valid(){return Some(None);}
        let live=read_registry(|r|{
            let Some(view)=r.piece_view(self.address,self.view.len)else{return Some(None);};
            if !view.same_view(&self.view) || view.version.lifetime!=self.view.version.lifetime{return Some(None);}
            if !view.gpu_owned || !r.piece_readback_allowed(view.version){return None;}
            let (gpu_stamp,stamp,..)=view.binding.mapped_readback_plan(&[])?;
            Some(Some((view,gpu_stamp,stamp)))
        }).flatten()?;
        let Some((view,gpu_stamp,stamp))=live else{return Some(None);};
        let span=Span::new(view.system,view.len)?;
        let back=host.read_back_buffer(view.len as u64)?;
        Some(Some(PersistentMapReadback{eager:Some(self.ticket.clone()),address:self.address,
            view,gpu_stamp,stamp,spans:vec![(span,0)],waiting:vec![(span.start(),span.end())],back:Some(back)}))
    }
}

// Exact explicit written range only. Allocation and staging retry happen
// outside the mapping/registry locks; publication revalidates the original
// snapshot and advances its generation as one transaction.
#[cfg(windows)]
pub(crate) fn unmap_piece_written(address:u64,len:usize,
    expected:&crate::semantic_pieces::native::View,stamp:u64,from:usize,to:usize)
    ->Option<crate::semantic_pieces::native::View>{
    if from>=to || to>len || expected.read_only{return None;}
    let span=Span::new(expected.system.checked_add(from)?,to-from)?;
    let host=crate::host::host()?;
    let needs=read_registry(|r|{
        let view=r.piece_view(address,len)?;
        if !mapped_view_compatible(&view,expected,stamp) ||
            !r.piece_readback_allowed(view.version){return None;}
        r.piece_fill_needs_staging(view.version,span)
    }).flatten()?;
    let mut arena=if needs{Some(crate::host::send::EventStaging::reserve_piece(host,span.len())?)}else{None};
    for _ in 0..2{
        let mut result=None;
        let mut retry=false;
        crate::watch::stable_mapping(||{
            if !private_piece_system(expected.system,len) ||
                !crate::texture::committed(expected.system as *const u8,len){return;}
            with_registry(|r|{
                let Some(view)=r.piece_view(address,len)else{return;};
                if !mapped_view_compatible(&view,expected,stamp) ||
                    !r.piece_readback_allowed(view.version){return;}
                // The caller's written interval is stable throughout
                // Unmap; retain its baseline so a nested/persistent scope
                // does not subsequently publish the same bytes again.
                let mut baseline=Vec::new();
                if baseline.try_reserve_exact(span.len()).is_err(){return;}
                baseline.resize(span.len(),0);
                if !read_exact(span.start(),&mut baseline){return;}
                if r.queue_piece_fill(span,view.version,span,arena.take()){
                    view.binding.mapped_published(span,&baseline);
                    PIECE_UPLOADS_PENDING.store(true,Ordering::Release);
                    result=r.piece_view(address,len);
                }else{
                    retry=r.piece_fill_needs_staging(view.version,span)==Some(true);
                }
            });
        })?;
        if result.is_some(){return result;}
        if !retry{return None;}
        arena=Some(crate::host::send::EventStaging::reserve_piece(host,span.len())?);
    }
    None
}

#[cfg(windows)]
pub fn piece_cpu_current(address:u64,len:usize)->bool{
    piece_view(address,len.max(1)).is_some_and(|view|view.cpu_current)
}

#[cfg(windows)]
pub(crate) fn maintain_pieces(host:&crate::host::Host){
    if PIECES_OPEN.load(Ordering::Acquire){with_registry(|r|r.maintain_pieces(host));}
}

#[cfg(windows)]
pub fn release_piece_memory(at:usize,len:usize){invalidated(at,len);}

#[cfg(windows)]
static PIECE_UPLOADS_PENDING:AtomicBool=AtomicBool::new(false);

/// Reference streamed-piece producer. Only exact immutable generations
/// already certified by the lifecycle registry may use it.
/// # Safety
/// Caller owns the source at the title's creation/fill boundary and no
/// unsignalled external writer can modify that generation.
#[cfg(windows)]
pub unsafe fn make_uploaded_piece(object:usize)->Option<u64>{
    if !pieces_open(){return None;}
    let host=crate::host::host()?;
    let version=read_registry(|r|r.version(object)).flatten()?;
    let needs=read_registry(|r|r.piece_upload_needs_staging(version)).flatten()?;
    let mut arena=if needs{Some(crate::host::send::EventStaging::reserve_piece(host,version.span.len().checked_next_multiple_of(256)?)?)}else{None};
    // Arena contention can consume the predicted room. Retry at most once
    // with an allocation made outside the registry and mapping locks.
    for _ in 0..2{
        let result=crate::watch::stable_mapping(||{
            if !private_piece_system(version.span.start(),version.span.len()){return None;}
            let mut result=None;
            with_registry(|r|{
                result=r.queue_piece_upload(host,version,arena.take());
                if result.is_some(){PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
            });
            result
        }).flatten();
        if result.is_some(){return result;}
        if !read_registry(|r|r.piece_upload_needs_staging(version)).flatten()?{return None;}
        arena=Some(crate::host::send::EventStaging::reserve_piece(host,version.span.len().checked_next_multiple_of(256)?)?);
    }
    None
}

/// Called only by the reference creation replacement, inside its live
/// pager allocation and DirectStorage exclusion guard. Placed read-only
/// buffers need not have the write-combined heap's allocation flags.
/// # Safety
/// Caller proves exact live initialized pager bytes, not merely an arena
/// address. The creation wrapper is active and the title owns the object.
#[cfg(windows)]
pub unsafe fn prepare_streamed_piece(object:usize,at:usize,len:usize,_bind:u16)->Option<u64>{
    // DEFAULT placements support native GPU writers as well as read-only
    // consumers. Ownership changes on actual writer recording, not bind.
    if !pieces_open(){return None;}
    let span=Span::new(at,len)?;
    let allowed=CREATING.with(|stack|stack.borrow().last().is_some_and(|c|
        c.object==object && !c.ring && c.streamed.is_none()));
    if !allowed{return None;}
    // Refuse unknown/physical/bound/uncommitted backing before mutating
    // the ownership registry. A failed native admission must leave the
    // original title creation path untouched.
    let version=crate::watch::stable_mapping(||{
        if !private_piece_system(at,len) || !crate::texture::committed(at as *const u8,len){
            return None;
        }
        let mut version=None;
        with_registry(|r|{
            if r.can_admit_streamed(object,span){version=r.allocate(object,span,true,true);}
        });
        version
    }).flatten()?;
    let result=unsafe{make_uploaded_piece(object)};
    if result.is_some(){
        CREATING.with(|stack|stack.borrow_mut().last_mut().expect("creation wrapper").streamed=Some((version,span)));
    }else{
        with_registry(|r|{if r.current(version){r.release(object);}});
    }
    result
}

#[cfg(windows)]
pub fn piece_alias_source(object:usize,len:usize)->Option<u64>{
    if !pieces_open(){return None;}
    read_registry(|r|r.piece_alias_source(object,len)).flatten()
}

/// The alias's creation is owned by the shared CREATE wrapper. The
/// synthetic init address names the same native placement and lifetime.
#[cfg(windows)]
pub fn prepare_piece_alias(object:usize,address:u64,len:usize)->Option<usize>{
    prepare_piece_alias_offset(object,address,len,0)
}

#[cfg(windows)]
pub fn prepare_piece_alias_offset(object:usize,address:u64,len:usize,offset:usize)->Option<usize>{
    prepare_piece_alias_range(object,address,len,Some(offset))
}

#[cfg(windows)]
pub fn prepare_piece_alias_dynamic(object:usize,address:u64,len:usize)->Option<usize>{
    prepare_piece_alias_range(object,address,len,None)
}

#[cfg(windows)]
fn prepare_piece_alias_range(object:usize,address:u64,len:usize,offset:Option<usize>)->Option<usize>{
    if !pieces_open(){return None;}
    if !CREATING.with(|s|s.borrow().last().is_some_and(|c|c.object==object && !c.ring && c.streamed.is_none())){return None;}
    let mut attached=None;
    with_registry(|r|attached=match offset{
        Some(offset)=>r.attach_piece_alias_offset(object,address,len,offset),
        None=>r.attach_piece_alias_dynamic(object,address,len),
    });
    let (version,span)=attached?;
    CREATING.with(|s|s.borrow_mut().last_mut().expect("alias creation").streamed=Some((version,span)));
    Some(span.start())
}

#[cfg(windows)]
pub fn has_piece_fill_targets(at:usize,len:usize)->bool{
    pieces_open() && Span::new(at,len).is_some_and(|span|
        read_registry(|r|r.has_published_piece_overlap(span)).unwrap_or(false))
}

#[cfg(windows)]
pub(crate) struct NativeCpuFillPlan{
    span:Span,
    fills:Vec<(Version,Span,crate::host::send::StagedCapture)>,
}

// The readback buffer is already complete and mapped. Reserve and capture
// exact intersections outside the registry/mapping locks.
#[cfg(windows)]
pub(crate) fn prepare_native_cpu_copy(host:&crate::host::Host,at:usize,len:usize,source:usize)->Option<NativeCpuFillPlan>{
    let span=Span::new(at,len)?;
    if !crate::safecopy::on(){return None;}
    let targets=read_registry(|r|r.native_cpu_copy_targets(span)).flatten()?;
    let mut fills=Vec::with_capacity(targets.len());
    if !targets.is_empty(){
        let size=targets.iter().try_fold(0usize,|sum,(_,range)|
            sum.checked_add(range.len().checked_next_multiple_of(16)?))?;
        let mut arena=crate::host::send::EventStaging::reserve_piece(host,size)?;
        for (old,range) in targets{
            let src=source.checked_add(range.start()-at)?;
            let capture=arena.capture(src,range.len()).ok().flatten()?;
            fills.push((old,range,capture));
        }
    }
    Some(NativeCpuFillPlan{span,fills})
}

// A deferred native query/value write must still target the placement
// retained at recording time. A recycled CPU address alone is not proof.
#[cfg(windows)]
pub(crate) fn prepare_native_piece_value(host:&crate::host::Host,address:u64,
    expected:&crate::semantic_pieces::native::View,source:&[u8],
    arena:&mut Option<crate::host::send::EventStaging>)
    ->Option<NativeCpuFillPlan>{
    if source.len()!=expected.len || expected.read_only{return None;}
    let current=piece_view(address,source.len())?;
    if !current.same_view(expected) || current.version.lifetime!=expected.version.lifetime ||
        current.system!=expected.system{return None;}
    let span=Span::new(current.system,source.len())?;
    let targets=read_registry(|r|r.native_cpu_copy_targets(span)).flatten()?;
    let [(old,range)]=targets.as_slice()else{return None;};
    if old.lifetime!=expected.version.lifetime || *range!=span{return None;}
    let staged=match arena.as_mut().and_then(|a|a.capture_snapshot(source)){
        Some(staged)=>staged,
        None=>{
            let mut fresh=crate::host::send::EventStaging::reserve_values(host)?;
            let staged=fresh.capture_snapshot(source)?;
            *arena=Some(fresh);
            staged
        }
    };
    Some(NativeCpuFillPlan{span,fills:vec![(*old,*range,staged)]})
}

// Caller holds the recording-time destination ticket and stable_mapping.
// Keep guard/watch work outside the registry, then commit the CPU write
// and every exact native fill together without reacquiring mapping locks.
#[cfg(windows)]
pub(crate) fn land_native_cpu_copy(plan:NativeCpuFillPlan,source:usize)->bool{
    let span=plan.span;
    let native=!plan.fills.is_empty();
    if native && !private_piece_system(span.start(),span.len()){return false;}
    let _guard=crate::watch::piece_readback_writing(span.start(),span.len());
    let mut landed=false;
    with_registry(|r|{
        landed=r.land_native_cpu_copy(span,plan.fills,||unsafe{
            crate::safecopy::copy_event(span.start() as *mut u8,source as *const u8,span.len())
        });
        if landed && native{PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
    });
    if landed{crate::watch::wrote(span.start(),span.len());}
    landed
}

/// Port of larp-amd pieces::filled. The caller has completed the known
/// title write; only exact intersections of existing DEFAULT pieces go up.
/// A false result must not be treated as a successful title fill.
/// # Safety
/// The announced system range is stable until this callback returns.
#[cfg(windows)]
pub unsafe fn fill_piece_memory(at:usize,len:usize)->bool{
    if !pieces_open() || len==0{return true;}
    let Some(span)=Span::new(at,len)else{return false;};
    let Some(host)=crate::host::host()else{return false;};
    let targets=read_registry(|r|r.native_cpu_copy_targets(span)).flatten();
    let Some(targets)=targets else{return false;};
    if targets.len()>1{
        let Some(size)=targets.iter().try_fold(0usize,|sum,(_,range)|
            sum.checked_add(range.len().checked_next_multiple_of(16)?))else{return false;};
        let Some(arena)=crate::host::send::EventStaging::reserve_piece(host,size)else{return false;};
        return crate::watch::stable_mapping(||{
            if targets.iter().any(|(_,range)|!private_piece_system(range.start(),range.len()) ||
                !crate::texture::committed(range.start() as *const u8,range.len())){return false;}
            let mut queued=false;
            with_registry(|r|{
                queued=r.queue_piece_fill_batch(span,&targets,arena);
                if queued{PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
            });
            queued
        }).unwrap_or(false);
    }
    for (old,range) in targets{
        let Some(needs)=read_registry(|r|r.piece_fill_needs_staging(old,range)).flatten()else{return false;};
        let mut arena=if needs{
            let Some(arena)=crate::host::send::EventStaging::reserve_piece(host,range.len())else{return false;};
            Some(arena)
        }else{None};
        let mut queued=false;
        for _ in 0..2{
            queued=crate::watch::stable_mapping(||{
                if !private_piece_system(range.start(),range.len()){return false;}
                let mut queued=false;
                with_registry(|r|{
                    queued=r.queue_piece_fill(span,old,range,arena.take());
                    if queued{PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
                });
                queued
            }).unwrap_or(false);
            if queued{break;}
            if read_registry(|r|r.piece_fill_needs_staging(old,range)).flatten()!=Some(true){return false;}
            let Some(fresh)=crate::host::send::EventStaging::reserve_piece(host,range.len())else{return false;};
            arena=Some(fresh);
        }
        if !queued{return false;}
    }
    true
}

// Only native direct-storage writes need this exclusion. The existing
// queued destination hold prevents new title admission until completion.
#[cfg(windows)]
static NATIVE_STORAGE:Mutex<()>=Mutex::new(());

#[cfg(windows)]
pub(crate) struct PieceStorage {
    _exclusive:std::sync::MutexGuard<'static,()>,
    targets:Vec<(Version,Span)>,
    done:bool,
}

/// Native pager placements are backed only by private committed virtual pages.
#[cfg(windows)]
fn private_piece_system(at:usize,len:usize)->bool{
    crate::inplace::shown_bytes(at,len).is_none() && !crate::um::lazy::touches(at,len)
}

/// A physical/bound storage destination must never bypass the native producer.
#[cfg(windows)]
pub fn native_piece_system_overlap(at:usize,len:usize)->bool{
    pieces_open() && Span::new(at,len).is_some_and(|span|
        read_registry(|r|r.storage_overlaps_piece(span)).unwrap_or(false))
}

#[cfg(windows)]
pub(crate) fn begin_piece_storage(at:usize,len:usize)->Result<Option<PieceStorage>,()>{
    if !pieces_open() || len==0{return Ok(None);}
    let span=Span::new(at,len).ok_or(())?;
    if !read_registry(|r|r.storage_overlaps_piece(span)).unwrap_or(false){return Ok(None);}
    let exclusive=NATIVE_STORAGE.lock().unwrap_or_else(|e|e.into_inner());
    // A short/failed read may modify only part of its declared range.
    // Seed GPU-owned intersections before exposing the CPU destination;
    // otherwise the final whole-range capture would upload stale bytes.
    // Immutable targets need no GPU readback.
    let (targets,views)=read_registry(|r|{
        let targets=r.native_cpu_copy_targets(span)?;
        let mut views=Vec::new();
        for &(version,range) in &targets{
            if version.owner!=crate::semantic_memory::Ownership::GpuMutable{continue;}
            let (gpu,lifetime)=r.native_value_address(range).ok()??;
            let view=r.piece_view(gpu,range.len())?;
            if lifetime!=version.lifetime || view.version!=version || view.system!=range.start(){return None;}
            // Keep the synthetic guest address distinct from the host GPU VA.
            views.push((gpu,view));
        }
        Some((targets,views))
    }).flatten().ok_or(())?;
    let mut snapshots=Vec::with_capacity(views.len());
    for (address,view) in &views{
        let (snapshot,stamp,_)=unsafe{readback_piece_inner(*address,view.len,None,Some(view),false)}.ok_or(())?;
        if snapshot.version!=view.version{return Err(());}
        snapshots.push((*address,snapshot,stamp));
    }
    let mut admitted=None;
    crate::watch::stable_mapping(||{
        if targets.iter().any(|(_,range)|!private_piece_system(range.start(),range.len()) ||
            !crate::texture::committed(range.start() as *const u8,range.len())){return;}
        with_registry(|r|{
            // A new writer, remap or changed lifetime after readback
            // must reject admission before the kernel can write.
            if r.native_cpu_copy_targets(span).as_deref()!=Some(targets.as_slice()) ||
                snapshots.iter().any(|(address,view,stamp)|!r.piece_view(*address,view.len)
                    .is_some_and(|current|current.same_view(view) && current.version==view.version &&
                        current.binding.read_stamp()==Some(*stamp))){return;}
            admitted=r.begin_piece_storage(span);
        });
    }).ok_or(())?;
    let targets=admitted.ok_or(())?;
    Ok(Some(PieceStorage{_exclusive:exclusive,targets,done:false}))
}

#[cfg(windows)]
impl PieceStorage{
    // Capture the declared range even on a failed or short read: the
    // producer can have changed some bytes before returning an error.
    pub(crate) fn finish(mut self)->bool{
        let ok=self.capture();
        with_registry(|r|for (old,_) in &self.targets{r.end_piece_storage(*old,ok);});
        self.done=true;
        ok
    }

    fn capture(&self)->bool{
        if self.targets.is_empty(){return true;}
        let Some(host)=crate::host::host()else{return false;};
        // A storage operation spanning several placements publishes only
        // after every surviving destination has been captured exactly.
        if self.targets.len()>1{
            for _ in 0..2{
                let Some(live)=read_registry(|r|r.storage_fill_targets(&self.targets)).flatten()else{return false;};
                if live.is_empty(){return true;}
                let Some(size)=live.iter().try_fold(0usize,|sum,(_,span)|
                    sum.checked_add(span.len().checked_next_multiple_of(16)?))else{return false;};
                let Some(arena)=crate::host::send::EventStaging::reserve_piece(host,size)else{return false;};
                let queued=crate::watch::stable_mapping(||{
                    if live.iter().any(|(_,span)|!private_piece_system(span.start(),span.len()) ||
                        !crate::texture::committed(span.start() as *const u8,span.len())){return false;}
                    let mut queued=false;
                    with_registry(|r|{
                        queued=r.queue_piece_storage_batch(&self.targets,&live,arena);
                        if queued{PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
                    });
                    queued
                }).unwrap_or(false);
                if queued{return true;}
            }
            return false;
        }
        for &(old,span) in &self.targets{
            let mut captured=false;
            for _ in 0..2{
                let Some(Ok(current))=read_registry(|r|r.storage_version(old))else{return false;};
                let Some(current)=current else{captured=true;break;};
                let Some(needs)=read_registry(|r|r.piece_fill_needs_staging(current,span)).flatten()else{continue;};
                let arena=if needs{
                    let Some(a)=crate::host::send::EventStaging::reserve_piece(host,span.len())else{return false;};
                    Some(a)
                }else{None};
                captured=crate::watch::stable_mapping(||{
                    if !private_piece_system(span.start(),span.len()){return false;}
                    let mut queued=false;
                    with_registry(|r|{
                        match r.storage_version(old){
                            Ok(None)=>queued=true,
                            Ok(Some(_))=>{
                                queued=r.queue_piece_storage_fill(old,span,arena);
                                if queued{PIECE_UPLOADS_PENDING.store(true,Ordering::Release);}
                            }
                            Err(())=>{}
                        }
                    });
                    queued
                }).unwrap_or(false);
                if captured{break;}
            }
            if !captured{return false;}
        }
        true
    }
}

#[cfg(windows)]
impl Drop for PieceStorage{
    fn drop(&mut self){
        if !self.done{
            with_registry(|r|for (old,_) in &self.targets{r.end_piece_storage(*old,false);});
        }
    }
}

#[cfg(windows)]
pub(crate) fn take_piece_uploads()->Vec<crate::semantic_pieces::native::PieceUpload>{
    if !PIECE_UPLOADS_PENDING.load(Ordering::Acquire){return Vec::new();}
    let mut copies=Vec::new();
    with_registry(|r|{
        copies=r.take_piece_uploads();
        PIECE_UPLOADS_PENDING.store(false,Ordering::Release);
    });
    copies
}

#[cfg(windows)]
pub unsafe fn make_mapped_piece(object:usize)->Option<u64>{
    if !PIECES_OPEN.load(Ordering::Acquire){return None;}
    let host=crate::host::host()?;
    // revalidate physical alias classification under the mapping gate;
    // lock order matches creation and remap events.
    crate::watch::stable_mapping(||{
        let v=read_registry(|r|r.version(object)).flatten()?;
        if !private_piece_system(v.span.start(),v.span.len()){return None;}
        let mut result=None;
        with_registry(|r|{
            if r.current(v) {result=unsafe{r.make_mapped_piece(host,object)};}
        });
        result
    }).flatten()
}

pub(crate) fn legacy_gpu_write(at:usize,len:usize) {
    if !active(){return;}
    if let Some(span)=Span::new(at,len){with_registry(|r|r.legacy_gpu_write(span));}
    else if len!=0 {with_registry(Registry::invalidate_all);}
}

pub(crate) fn physical_alias_created(at:usize,len:usize,aliases:&[Span]) {
    if !active(){return;}
    with_registry(|r|{
        if let Some(span)=Span::new(at,len){r.forget_reservations(span);}
        else{r.invalidate_all();return;}
        for &span in aliases {r.forget_reservations(span);}
    });
}

pub fn remapped(at: usize, len: usize) {
    if !active() { return; }
    if let Some(span) = Span::new(at, len) {
        with_registry(|r| r.forget_reservations(span));
    } else if len != 0 {
        with_registry(|r| r.free_memory(at, len));
    }
}

pub fn freed(at: usize, len: usize) {
    with_registry(|r| r.free_memory(at, len));
}

// The graphics detours use the same registry. Diagnostic installation is
// independent of enabling a replica; no legacy synchronization is bypassed.
static GRAPHICS_ACTIVE: AtomicBool = AtomicBool::new(false);
// Select the whole-proof fallback at admission, not on every callback.
// The effective mode is only a hint; stale modes cannot authorize a cut.
#[cfg(windows)]
static GRAPHICS_HEAP_MODE:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
#[cfg(windows)]
fn requested_heap_mode()->u8{
    static MODE:OnceLock<u8>=OnceLock::new();
    *MODE.get_or_init(||{
        if std::env::var("VICTORY_HEAP_DEDUP").as_deref()==Ok("1"){1}
        else if std::env::var("VICTORY_HEAP_JOURNAL").as_deref()==Ok("1"){2}
        else{0}
    })
}
#[cfg(windows)]
fn publish_heap_mode(span:Span){
    let mode=match requested_heap_mode(){
        2 if !crate::watch::semantic_watch_available(span.start(),span.end())=>0,
        mode=>mode,
    };
    GRAPHICS_HEAP_MODE.store(mode,Ordering::Release);
}
#[cfg(all(windows,test))]
pub(crate) fn test_heap_mode()->u8{GRAPHICS_HEAP_MODE.load(Ordering::Acquire)}

#[cfg(all(windows,feature="diagnostics"))]
static GRAPHICS_AUDIT_ACTIVE:AtomicBool=AtomicBool::new(false);
#[cfg(windows)]
static GRAPHICS_PRODUCTION:AtomicBool=AtomicBool::new(false);

pub fn graphics_requested() -> bool {
    cfg!(feature="diagnostics") && active()
        && std::env::var("VICTORY_SEMANTIC_MEMORY_DIAGNOSTICS").as_deref()==Ok("1")
}
pub fn graphics_hooked() {
    if graphics_requested() {
        with_registry(|r|r.graphics.enable_audit());
        #[cfg(all(windows,feature="diagnostics"))]
        GRAPHICS_AUDIT_ACTIVE.store(true,Ordering::Release);
    }
    #[cfg(windows)]
    if !GRAPHICS_ACTIVE.load(Ordering::Acquire){
        GRAPHICS_HEAP_MODE.store(u8::from(requested_heap_mode()==1),Ordering::Release);
    }
    GRAPHICS_ACTIVE.store(true,Ordering::Release);
}
pub fn graphics_on() -> bool { GRAPHICS_ACTIVE.load(Ordering::Acquire) }

/// The launcher installed the complete lifecycle+heap group before title execution.
#[cfg(windows)]
pub fn graphics_production_hooked(){
    graphics_hooked();
    // diagnostics-only mode retains the existing independent audit oracle
    if !graphics_requested(){GRAPHICS_PRODUCTION.store(true,Ordering::Release);}
}
#[cfg(windows)]
pub(crate) fn graphics_production()->bool{GRAPHICS_PRODUCTION.load(Ordering::Acquire)}
#[cfg(windows)]
pub(crate) fn graphics_candidate(span:Span)->bool{
    graphics_production() && read_registry(|r|r.graphics.initial_candidate(span)).unwrap_or(false)
}
#[cfg(windows)]
pub(crate) fn graphics_outer(span:Span)->Option<Span>{
    if !graphics_production(){return None;}
    read_registry(|r|r.graphics.initial_outer(span)).flatten()
}
#[cfg(windows)]
pub(crate) fn graphics_legacy(span:Span)->bool{
    if !graphics_production(){return true;}
    // Only the single admitted heap can alias a legacy shadow from now on.
    // The persistent replica already publishes its extent atomically.
    if crate::host::semantic_feed::admitted(){return !crate::host::semantic_feed::overlaps(span.start() as u64,span.len() as u64);}
    let mut allowed=false;with_registry(|r|allowed=r.graphics.note_legacy(span));allowed
}

#[cfg(windows)]
use crate::semantic_heap::Boundary;
#[cfg(windows)]
thread_local! {
    static SUBMISSION_BOUNDARY:Cell<Option<Boundary>>=const{Cell::new(None)};
}
#[cfg(windows)]
pub(crate) fn submission_boundary()->Boundary {
    Boundary::at(if graphics_on(){GRAPHICS_REVISION.load(Ordering::Acquire)}else{0})
}
#[cfg(windows)]
pub(crate) fn with_submission_boundary<T>(boundary:Boundary,f:impl FnOnce()->T)->T {
    if !graphics_on() {return f();}
    struct Restore(Option<Boundary>);
    impl Drop for Restore {
        fn drop(&mut self){SUBMISSION_BOUNDARY.with(|s|s.set(self.0));}
    }
    let _restore=Restore(SUBMISSION_BOUNDARY.with(|s|s.replace(Some(boundary))));
    f()
}
#[cfg(all(windows,feature="diagnostics"))]
pub(crate) fn audit_submission_boundary() {
    if !GRAPHICS_AUDIT_ACTIVE.load(Ordering::Acquire) {return;}
    if let Some(b)=SUBMISSION_BOUNDARY.with(Cell::get) {
        // Only audit counters change; no capture, revision, or ownership
        // changes here. Do not invalidate the already drained cut or
        // republish the registry's unchanged epochs.
        let mut r=REGISTRY.get().expect("activated audit registry")
            .lock().unwrap_or_else(|e|e.into_inner());
        r.graphics.note_boundary(b);
    }
}

#[cfg(windows)]
fn read_exact(at:usize, bytes:&mut[u8])->bool {
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut done=0usize;
    // SAFETY: destination is owned, source is the title's announcement;
    // failure is reported rather than silently filling unreadable bytes.
    unsafe { ReadProcessMemory(GetCurrentProcess(),at as *const _,bytes.as_mut_ptr().cast(),
        bytes.len(),&mut done)!=0 && done==bytes.len() }
}
#[cfg(not(windows))]
fn read_exact(_:usize,_:&mut[u8])->bool { false }

// Test the real registry mutation boundary while a producer holds the lock.
#[cfg(all(windows,test,feature="diagnostics"))]
pub(crate) fn test_graphics_written_held(at:usize,len:usize,hold:impl FnOnce()){
    let span=Span::new(at,len).expect("exact test span");
    with_registry(|r|{
        hold();
        assert!(r.graphics.announced(span,read_exact));
    });
}

#[cfg(all(windows,test,feature="diagnostics"))]
pub(crate) fn test_reserve_graphics(at:usize,len:usize)->Option<crate::host::send::DeferredEventCopy>{
    let span=Span::new(at,len)?;
    let mut owed=None;
    with_registry(|r|owed=r.graphics.announced_staged(span,None,read_exact));
    owed
}

// Original lock-held capture for same-revision contention A/B only.
#[cfg(all(windows,test,feature="diagnostics"))]
pub(crate) fn test_graphics_written_serial(at:usize,len:usize){
    let span=Span::new(at,len).expect("exact test span");
    with_registry(|r|{assert!(r.graphics.announced(span,read_exact));});
}

// Diagnostic only. The strict replay/dedup runs never enable this;
// the separately invoked fixture measures the real callback phases.
#[cfg(all(windows,test,feature="diagnostics"))]
pub(crate) mod dedup_profile{
    use std::sync::atomic::{AtomicBool,AtomicU64,Ordering};
    pub(crate) static ON:AtomicBool=AtomicBool::new(false);
    static NS:[AtomicU64;5]=[const{AtomicU64::new(0)};5];
    static COUNT:[AtomicU64;5]=[const{AtomicU64::new(0)};5];
    pub(crate) fn start()->Option<std::time::Instant>{
        ON.load(Ordering::Relaxed).then(std::time::Instant::now)
    }
    pub(crate) fn end(phase:usize,start:Option<std::time::Instant>){
        if let Some(start)=start{
            NS[phase].fetch_add(start.elapsed().as_nanos() as u64,Ordering::Relaxed);
            COUNT[phase].fetch_add(1,Ordering::Relaxed);
        }
    }
    pub(crate) fn take()->([u64;5],[u64;5]){
        (NS.each_ref().map(|n|n.swap(0,Ordering::Relaxed)),
         COUNT.each_ref().map(|n|n.swap(0,Ordering::Relaxed)))
    }
}

// Thread-local hints can only select the original full-copy path. They
// are not journal proofs, cannot authorize a sparse copy, and do not
// survive admission epoch changes. A full capture invalidates old cuts.
#[cfg(windows)]
struct JournalBypass {
    epoch:u64,
    entries:[(usize,usize,u8,[u64;2]);8],
    next:usize,
}
#[cfg(windows)]
impl JournalBypass {
    const fn new()->Self{Self{epoch:0,entries:[(0,0,0,[0;2]);8],next:0}}
    fn reset_epoch(&mut self,epoch:u64){
        if self.epoch!=epoch{
            *self=Self::new();
            self.epoch=epoch;
        }
    }
    fn skip(&mut self,epoch:u64,at:usize,len:usize)->bool{
        self.reset_epoch(epoch);
        if epoch==0{return false;}
        if let Some(entry)=self.entries.iter_mut().find(|e|e.0==at && e.1==len && e.2!=0){
            if entry.2!=u8::MAX{entry.2-=1;}
            return true;
        }
        false
    }
    // The sample never authorizes a sparse copy. Only a fresh full
    // authoritative cut can rearm after a clean sample.
    fn probe(&self,epoch:u64,at:usize,len:usize)->Option<[u64;2]>{
        if epoch==0 || self.epoch!=epoch{return None;}
        self.entries.iter().find(|e|e.0==at && e.1==len && e.2==0).map(|e|e.3)
    }
    fn finish_probe(&mut self,epoch:u64,at:usize,len:usize,prior:[u64;2],
        result:Option<([u64;2],bool)>)->bool{
        self.reset_epoch(epoch);
        let Some(entry)=self.entries.iter_mut().find(|e|e.0==at && e.1==len && e.2==0 && e.3==prior)else{return true;};
        match result{
            Some((cuts,_)) if prior==[0;2]=>{entry.3=cuts;true}
            Some((_,false))=>{*entry=(0,0,0,[0;2]);false}
            _=>{entry.2=4;entry.3=[0;2];true}
        }
    }
    fn remember(&mut self,epoch:u64,at:usize,len:usize,count:u8){
        self.reset_epoch(epoch);
        if epoch==0 || count==0{return;}
        if let Some(entry)=self.entries.iter_mut().find(|e|e.0==at && e.1==len){
            entry.2=count;
            entry.3=[0;2];
        }else{
            self.entries[self.next]=(at,len,count,[0;2]);
            self.next=(self.next+1)%self.entries.len();
        }
    }
}
#[cfg(windows)]
thread_local!{
    static JOURNAL_BYPASS:std::cell::RefCell<JournalBypass>=const{std::cell::RefCell::new(JournalBypass::new())};
}
#[cfg(all(windows,test))]
pub(crate) static JOURNAL_FAST_FALLBACKS:AtomicU64=AtomicU64::new(0);

#[cfg(all(windows,test))]
#[test]
fn dr15_journal_bypass_hint_exact(){
    let mut hints=JournalBypass::new();
    hints.remember(1,0x10000,1<<20,8);
    assert!(!hints.skip(1,0x20000,1<<20));
    for _ in 0..8{assert!(hints.skip(1,0x10000,1<<20));}
    assert!(!hints.skip(1,0x10000,1<<20));
    hints.remember(1,0x10000,1<<20,u8::MAX);
    for _ in 0..32{assert!(hints.skip(1,0x10000,1<<20));}
    assert!(!hints.skip(2,0x10000,1<<20));
    for i in 0..9{hints.remember(2,0x10000+i*(1<<20),1<<20,8);}
    assert!(!hints.skip(2,0x10000,1<<20));
    assert!(hints.skip(2,0x10000+8*(1<<20),1<<20));
    assert!(!hints.skip(0,0x10000+8*(1<<20),1<<20));
    println!("DR15_JOURNAL_BYPASS_EXACT cooldown=8 sticky=1 epoch=1 bounded=8");
}

#[cfg(all(windows,test))]
#[test]
fn dr15_journal_probe_hint_exact(){
    let mut hints=JournalBypass::new();
    let at=0x10000;let len=4<<20;
    hints.remember(1,at,len,8);
    for _ in 0..8{assert!(hints.skip(1,at,len));}
    assert!(!hints.skip(1,at,len));
    assert_eq!(hints.probe(1,at,len),Some([0;2]));
    assert!(hints.finish_probe(1,at,len,[0;2],Some(([11,12],true))));
    assert_eq!(hints.probe(1,at,len),Some([11,12]));
    assert!(hints.finish_probe(1,at,len,[11,12],Some(([13,14],true))));
    for _ in 0..4{assert!(hints.skip(1,at,len));}
    assert_eq!(hints.probe(1,at,len),Some([0;2]));
    assert!(hints.finish_probe(1,at,len,[0;2],Some(([15,16],true))));
    assert!(!hints.finish_probe(1,at,len,[15,16],Some(([17,18],false))));
    assert_eq!(hints.probe(1,at,len),None);
    hints.remember(1,at,len,1);assert!(hints.skip(1,at,len));
    assert!(hints.finish_probe(1,at,len,[0;2],None));
    assert!(hints.skip(1,at,len));
    assert!(!hints.skip(2,at,len));assert_eq!(hints.probe(2,at,len),None);
    println!("DR15_JOURNAL_PROBE_HINT_EXACT dirty=1 clean=1 failure=1 epoch=1");
}

#[cfg(windows)]
fn journal_probe(at:usize,len:usize,prior:[u64;2])->Option<([u64;2],bool)>{
    const BLOCK:usize=64<<10;
    if len<1<<20 || at%BLOCK!=0 || len%BLOCK!=0{return None;}
    let a=at.checked_add((len/4/BLOCK)*BLOCK)?;
    let b=at.checked_add((len/4*3/BLOCK)*BLOCK)?;
    let (a,dirty_a)=crate::watch::semantic_probe_cut(a,prior[0])?;
    let (b,dirty_b)=crate::watch::semantic_probe_cut(b,prior[1])?;
    Some(([a,b],dirty_a||dirty_b))
}

pub fn graphics_written(at:usize,len:usize,_event:u8) {
    if !graphics_on() { return; }
    if let Some(span)=Span::new(at,len) {
        #[cfg(windows)]
        {
            // Opt-in larp-amd #248 candidate. Small events retain the
            // original path without consulting the snapshot registry.
            let mode=if len>=1<<20{GRAPHICS_HEAP_MODE.load(Ordering::Acquire)}else{0};
            // A separate default-off conservative journal candidate.
            // Forced byte dedup retains its original path and gates.
            let mut bypass=false;
            if mode==2{
                let epoch=GRAPHICS_EPOCH.load(Ordering::Acquire);
                let (skip,probe)=JOURNAL_BYPASS.with(|h|{
                    let mut h=h.borrow_mut();
                    let skip=h.skip(epoch,at,len);
                    (skip,if skip{None}else{h.probe(epoch,at,len)})
                });
                bypass=skip;
                if let Some(prior)=probe{
                    let result=journal_probe(at,len,prior);
                    let current=GRAPHICS_EPOCH.load(Ordering::Acquire);
                    bypass=JOURNAL_BYPASS.with(|h|h.borrow_mut().finish_probe(current,at,len,prior,result));
                }
            }
            #[cfg(test)]
            if bypass{JOURNAL_FAST_FALLBACKS.fetch_add(1,Ordering::Relaxed);}
            if mode==2 && !bypass{
                    let ticket=REGISTRY.get().and_then(|registry|
                        registry.lock().unwrap_or_else(|e|e.into_inner()).graphics.journal_ticket(span));
                    if let Some(capture)=ticket.map(|ticket|ticket.capture()){
                        let hint=capture.bypass_hint();
                        let hint_epoch=GRAPHICS_EPOCH.load(Ordering::Acquire);
                        let arena=if capture.full() && len>4<<20{
                            crate::host::host().and_then(|host|crate::host::send::EventStaging::reserve_dedicated(host,len))
                        }else{None};
                        let mut result=None;
                        with_registry(|r|result=r.graphics.publish_journal(capture,arena,read_exact));
                        if let Some(owed)=result{
                            if let Some(copy)=owed{
                                if !copy.finish(){with_registry(|r|r.graphics.invalidate(span));}
                            }
                            if hint!=0 && GRAPHICS_EPOCH.load(Ordering::Acquire)==hint_epoch{
                                JOURNAL_BYPASS.with(|h|h.borrow_mut().remember(hint_epoch,at,len,hint));
                            }
                            return;
                        }
                    }
            }
            if mode==1{
                // Taking cache scratch changes no published ownership,
                // epoch or revision. Preserve a valid clean consumer cut
                // until actual announcement publication.
                #[cfg(all(test,feature="diagnostics"))]
                let timer=dedup_profile::start();
                // Install/check the fault handler outside the registry lock.
                let inplace_supported=std::is_x86_feature_detected!("avx2") && crate::safecopy::on();
                let ticket=REGISTRY.get().and_then(|registry|{
                    registry.lock().unwrap_or_else(|e|e.into_inner()).graphics.dedup_native_ticket(span,inplace_supported)
                });
                #[cfg(all(test,feature="diagnostics"))]
                dedup_profile::end(0,timer);
                // The snapshot is ordinary owned memory, not a mapped
                // upload resource. Reuse the fault-safe direct copy with
                // the same exact kernel fallback as ordinary staging.
                #[cfg(all(test,feature="diagnostics"))]
                let timer=dedup_profile::start();
                let captured=ticket.and_then(|ticket|ticket.capture_native(|at,bytes|{
                    (crate::safecopy::on() && unsafe{
                        crate::safecopy::copy_event(bytes.as_mut_ptr(),at as *const u8,bytes.len())
                    }) || read_exact(at,bytes)
                }));
                #[cfg(all(test,feature="diagnostics"))]
                dedup_profile::end(1,timer);
                if let Some(capture)=captured{
                    #[cfg(all(test,feature="diagnostics"))]
                    let timer=dedup_profile::start();
                    let mut capture=Some(capture);
                    let mut published=false;
                    with_registry(|r|{
                        if r.graphics.dedup_requires_full(capture.as_ref().unwrap()){return;}
                        published=r.graphics.publish_dedup(capture.take().unwrap());
                    });
                    if let Some(capture)=capture{
                        // The immutable prior bytes reconstruct exact gaps
                        // without another source read or a full Arc clone
                        // while holding the registry. Publication rechecks
                        // the original revision and ownership epoch.
                        if let Some(capture)=capture.into_full(){
                            with_registry(|r|published=r.graphics.publish_dedup(capture));
                        }
                    }
                    #[cfg(all(test,feature="diagnostics"))]
                    dedup_profile::end(2,timer);
                    if published{return;}
                }
            }
            #[cfg(all(test,feature="diagnostics"))]
            let timer=dedup_profile::start();
            // Same dedicated-upload threshold as larp-amd staging.rs.
            // Allocation is outside the announcement lock.
            let arena=if len>4<<20 && crate::host::semantic_feed::overlaps(at as u64,len as u64){
                crate::host::host().and_then(|host|crate::host::send::EventStaging::reserve_dedicated(host,len))
            }else{None};
            let mut owed=None;
            with_registry(|r|{owed=r.graphics.announced_staged(span,arena,read_exact);});
            #[cfg(all(test,feature="diagnostics"))]
            dedup_profile::end(3,timer);
            #[cfg(all(test,feature="diagnostics"))]
            let timer=dedup_profile::start();
            // Reserved bytes and their queue position are immutable; the
            // worker performs no registry operation until readiness is
            // published, so an overlapping producer/drain can wait safely.
            if let Some(copy)=owed{
                if !copy.finish(){
                    with_registry(|r|r.graphics.invalidate(span));
                }
            }
            #[cfg(all(test,feature="diagnostics"))]
            dedup_profile::end(4,timer);
        }
        #[cfg(not(windows))]
        with_registry(|r| { r.graphics.announced(span,read_exact); });
    } else if len!=0 {
        with_registry(Registry::invalidate_all);
    }
}
pub fn graphics_cards_own(ranges:&[(usize,usize)]) {
    if graphics_on() { with_registry(|r| r.graphics.cards_own(ranges)); }
}
pub fn graphics_regions(regions: &[(&'static str,usize,usize)]) {
    if graphics_on(){with_registry(|r|r.graphics.audit_regions(regions));}
}
pub fn graphics_transient_pool(from:usize,to:usize) {
    if graphics_on(){with_registry(|r|r.graphics.audit_transient(from,to));}
}
/// Single-registry admission; called only after the backend has established
/// the resource's identity and initial GPU-owned content.
#[cfg(windows)]
pub(crate) fn begin_graphics(span:Span,gpu_initialized:bool,diagnostic:bool,
    arena:Option<crate::host::send::EventStaging>) -> Option<crate::semantic_heap::HeapProof> {
    if !graphics_on() { return None; }
    crate::watch::stable_mapping(||{
        // Recheck after taking the same gate used by XMem physical binds.
        if crate::inplace::shown_bytes(span.start(),span.len()).is_some(){return None;}
        let mut result=None;
        with_registry(|r| {result=r.graphics.begin_staged(span,gpu_initialized,diagnostic,arena,read_exact);});
        if result.is_some(){publish_heap_mode(span);}
        result
    }).flatten()
}

#[cfg(windows)]
pub(crate) fn begin_graphics_full(span:Span,arena:Option<crate::host::send::EventStaging>)->Option<crate::semantic_heap::HeapProof>{
    if !graphics_production(){return None;}
    crate::watch::stable_mapping(||{
        if crate::inplace::shown_bytes(span.start(),span.len()).is_some() || crate::inplace::semantic_aliased(span.start(),span.len()){return None;}
        let mut result=None;
        with_registry(|r|result=r.graphics.begin_staged_full(span,arena,read_exact));
        if result.is_some(){publish_heap_mode(span);}
        result
    }).flatten()
}

#[cfg(windows)]
pub(crate) fn install_graphics_staging(proof:&crate::semantic_heap::HeapProof,arena:crate::host::send::EventStaging) {
    with_registry(|r|r.graphics.install_staging(proof,arena));
}

// Only the singleton replica's immutable admitted proof may use this
// shortcut. The host submission lock serializes drains and GPU publication.
// A successful load linearizes the no-work cut before any overlapping
// registry mutation; an in-progress producer clears the cut before mutation.
// Exact historical cuts other than this already-drained revision must use
// the original locked path, including every validation and producer wait.
#[cfg(windows)]
pub(crate) fn replica_clean_cut(proof:&crate::semantic_heap::HeapProof)->bool {
    let cut=GRAPHICS_CLEAN_CUT.load(Ordering::Acquire);
    cut!=0 && SUBMISSION_BOUNDARY.with(Cell::get).is_none_or(|b|b.exact(cut))
        && graphics_current(proof)
}

#[cfg(windows)]
pub(crate) fn take_graphics(proof:&crate::semantic_heap::HeapProof) -> Result<Option<crate::semantic_heap::Captured>,()> {
    if !active(){return Err(());}
    let boundary=SUBMISSION_BOUNDARY.with(Cell::get);
    let mut registry=REGISTRY.get().ok_or(())?.lock().unwrap_or_else(|e|e.into_inner());
    let result=registry.graphics.take_upload_at(proof,boundary);
    let cut=if result.is_ok(){registry.graphics.clean_cut()}else{0};
    GRAPHICS_CLEAN_CUT.store(cut,Ordering::Release);
    // Taking an existing revision does not change the published event
    // revision or Piece directory. Avoid cache-line writes on every
    // clean submission. A failed unfinished capture can poison the proof.
    if result.is_err(){
        GRAPHICS_EPOCH.store(registry.graphics.published_epoch(),Ordering::Release);
    }
    result
}

#[cfg(windows)]
pub(crate) fn graphics_current(proof:&crate::semantic_heap::HeapProof) -> bool {
    proof.epoch != 0 && GRAPHICS_EPOCH.load(Ordering::Acquire) == proof.epoch
}

#[cfg(windows)]
pub(crate) fn check_graphics(span:Span) -> bool {
    let mut result=false;
    with_registry(|r| { result=r.graphics.check(span,read_exact); });
    result
}

#[cfg(all(windows,feature="diagnostics"))]
pub(crate) fn graphics_audit_read(at:usize,len:usize) {
    if !GRAPHICS_AUDIT_ACTIVE.load(Ordering::Acquire) {return;}
    if let Some(span)=Span::new(at,len) {with_registry(|r|r.graphics.audit_read(span,read_exact));}
}

pub fn graphics_flipped() {
    if !graphics_on() { return; }
    with_registry(|r| {
        let g=&mut r.graphics;
        g.flips=g.flips.saturating_add(1);
        // Sample at the engine's frame boundary, not in every normal bind.
        if g.flips.is_multiple_of(300) {
            g.audit_flip(read_exact);
            let flip=g.flip_audit_stats();
            let [asked,compared,mismatch,unreadable,unknown,dropped,resets,runs]=g.audit_stats();
            let [submissions,advanced,mixed,reordered]=g.boundary_stats();
            tracing::info!(flips=g.flips, statements=g.statements, bytes=g.announced_bytes,
                asked,compared,mismatch,unreadable,unknown,dropped,resets,runs,submissions,advanced,mixed,reordered,flip=?flip,
                "semantic graphics event coverage (legacy binding retained; submission-time sample)");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::semantic_memory::Ownership;
    #[test]
    fn admission_requires_exact_reservation_and_compatible_creation() {
        let mut r = Registry::default();
        let resource = Resource { mem_flags: 4, bind: 4, memory: 200, len: 40,lock_offset:0 };
        let before = Creation { object: 1, allocates: true, initial_data: true, ring: false, streamed:None };
        created(&mut r, 1, resource, before,false);
        assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
        r.reserve(Span::new(100, 1000).unwrap(), 0x2000_3000, 0x283, 0x2404);
        created(&mut r, 1, resource, before,false);
        assert_eq!(r.version(1).unwrap().owner, Ownership::Immutable);
        created(&mut r,1,resource,before,true);
        assert_eq!(r.version(1).unwrap().owner,Ownership::Legacy);
        for bind in [0x80, 0x104, 0x108, 0x180] {
            created(&mut r, 1, Resource { bind, ..resource }, before,false);
            assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
        }
        for mem_flags in [0, 6, 0x14, 0x984] {
            created(&mut r, 1, Resource { mem_flags, ..resource }, before,false);
            assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
        }
        for before in [Creation { ring: true, ..before }, Creation { allocates: false, ..before }] {
            created(&mut r, 1, resource, before,false);
            assert_eq!(r.version(1).unwrap().owner, Ownership::Legacy);
        }
    }

    #[test]
    fn synthetic_engine_fields_match_reference_layout() {
        let mut header = [0u8; 0x40];
        header[8..12].copy_from_slice(&5u32.to_le_bytes());
        header[0xc..0xe].copy_from_slice(&0xf020u16.to_le_bytes());
        header[0xe..0x10].copy_from_slice(&4u16.to_le_bytes());
        header[0x10..0x12].copy_from_slice(&4u16.to_le_bytes());
        header[0x18..0x20].copy_from_slice(&0x10000u64.to_le_bytes());
        let object = header.as_ptr() as usize;
        let resource = unsafe { resource_at(object) };
        assert_eq!((resource.len, resource.memory, resource.bind), (160, 0x10000, 4));
        let mut lock = [0u8; 0x40];
        lock[0..8].copy_from_slice(&0x10000u64.to_le_bytes());
        lock[0x18..0x1c].copy_from_slice(&160u32.to_le_bytes());
        lock[0x30..0x38].copy_from_slice(&(object as u64).to_le_bytes());
        lock[0x3c] = 2;
        assert_eq!(unsafe { lock_fields(lock.as_ptr() as usize) },
            (object, Span::new(0x10000, 160), 2));
    }
}

#[cfg(all(windows,test,feature="diagnostics"))]
pub(crate) unsafe fn test_allocate_piece(object:usize,system:&[u8])->Option<u64>{
    let mut version=None;
    with_registry(|r|version=r.allocate(object,Span::new(system.as_ptr() as usize,system.len()).unwrap(),true,true));
    version?;
    unsafe{make_uploaded_piece(object)}
}

#[cfg(all(windows,test,feature="diagnostics"))]
#[test]
#[ignore="requires WARP and an isolated process"]
fn dr15_queued_piece_upload_warp_exact(){
    use std::sync::atomic::Ordering;
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let host=crate::host::host().expect("WARP device");
    hooked();
    assert!(unsafe{open_pieces(1<<36,1)});
    let sizes=[4096usize,8192,(4<<20)+256];
    let mut sources:Vec<_>=sizes.iter().enumerate().map(|(i,&n)|
        (0..n).map(|k|((k+i*71)%251) as u8).collect::<Vec<_>>()).collect();
    let mut expected=sources.clone();
    let mut views=Vec::new();
    for (i,source) in sources.iter_mut().enumerate(){
        with_registry(|r|{
            r.allocate(i+1,Span::new(source.as_ptr() as usize,source.len()).unwrap(),true,true).unwrap();
        });
        let address=unsafe{make_uploaded_piece(i+1)}.expect("queued default piece");
        assert_eq!(unsafe{make_uploaded_piece(i+1)},Some(address),"same generation must not upload twice");
        views.push(piece_view(address,source.len()).unwrap());
        source.fill(0x99); // pending bytes are independent of later CPU memory
    }
    for (from,to,value) in [(128,512,0x53),(256,640,0x79)]{
        sources[0][from..to].fill(value);
        assert!(unsafe{fill_piece_memory(sources[0].as_ptr() as usize+from,to-from)});
        expected[0][from..to].fill(value);
    }
    // An ordinary partial CPU lock of a previously initialized DEFAULT
    // piece must preserve its address and copy only the unlocked bytes.
    let mut lock=[0u8;0x40];
    let from=768;let to=1024;
    lock[..8].copy_from_slice(&((sources[0].as_ptr() as usize+from) as u64).to_le_bytes());
    lock[0x18..0x1c].copy_from_slice(&((to-from) as u32).to_le_bytes());
    lock[0x30..0x38].copy_from_slice(&1u64.to_le_bytes());lock[0x3c]=2;
    let prior=unsafe{make_uploaded_piece(1)}.unwrap();
    unsafe{locked(lock.as_ptr() as usize);}
    assert!(piece_view(prior,1).is_none(),"open CPU write is not a current generation");
    sources[0][from..to].fill(0xab);expected[0][from..to].fill(0xab);
    unsafe{unlocking(lock.as_ptr() as usize);}
    let current=unsafe{make_uploaded_piece(1)}.expect("stable piece after fill");
    assert_eq!(current,prior);
    assert!(piece_view(current,sizes[0]).unwrap().same_view(&views[0]));
    let bytes=sizes.iter().sum::<usize>();
    let back=host.read_back_buffer(bytes as u64).unwrap();
    let list=host.new_list().unwrap();
    list.keep(&back);
    let mut offset=0;
    for (i,view) in views.iter().enumerate(){
        view.binding.retain(&list);
        unsafe{list.list.CopyBufferRegion(&back,offset,view.binding.buffer(),view.offset,sizes[i] as u64);}
        offset+=sizes[i] as u64;
        // The title ends the piece before its recorded consumer is sent.
        with_registry(|r|r.release(i+1));
    }
    list.close();
    crate::host::DR15_PIECE_COPY_UPLOADS.store(0,Ordering::Relaxed);
    host.execute(&[&list]);
    assert_eq!(crate::host::DR15_PIECE_COPY_UPLOADS.load(Ordering::Relaxed),6,
        "both small arena cuts and the dedicated upload must actually run through COPY");
    unsafe{
        let mut data=std::ptr::null_mut();
        back.Map(0,None,Some(&mut data)).unwrap();
        let actual=std::slice::from_raw_parts(data.cast::<u8>(),bytes);
        let mut at=0;
        for expected in &expected{
            assert_eq!(&actual[at..at+expected.len()],expected.as_slice());
            at+=expected.len();
        }
        back.Unmap(0,None);
    }
    assert!(take_piece_uploads().is_empty());
    drop(views);drop(list);
    maintain_pieces(host);
    println!("DR15_QUEUED_PIECES_WARP_EXACT uploads=6 bytes={bytes}");
}

#[cfg(all(test,windows,feature="diagnostics"))]
#[test]
#[ignore="requires WARP and an isolated process"]
fn dr15_multi_piece_fill_warp_exact(){
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let host=crate::host::host().expect("WARP");
    hooked();
    assert!(unsafe{open_pieces(1<<36,1)});
    const N:usize=8192;
    let end=(1u64<<36)+(256<<20);
    assert!(holds_piece(1<<36,1) && holds_piece(end-1,1));
    assert!(!holds_piece(end-1,2) && !holds_piece(end,1));
    assert!(!holds_piece(1<<36,0) && !holds_piece(u64::MAX,2));
    let mut system=vec![0x31u8;N];
    let base=system.as_ptr() as usize;
    let a=unsafe{test_allocate_piece(1,&system[..4096])}.unwrap();
    let b=unsafe{test_allocate_piece(2,&system[4096..])}.unwrap();
    let old_a=piece_view(a,4096).unwrap();
    let old_b=piece_view(b,4096).unwrap();
    let span=Span::new(base+3840,512).unwrap();
    let targets=read_registry(|r|r.native_cpu_copy_targets(span)).flatten().unwrap();
    assert_eq!(targets.len(),2);
    system[3840..4352].fill(0xa6);
    // A stale second target must reject the entire batch before capture.
    // No generation or queued fill may be partially published.
    let mut invalid=targets.clone();
    invalid[1].0.generation+=1;
    let arena=crate::host::send::EventStaging::reserve_piece(host,512).unwrap();
    with_registry(|r|assert!(!r.queue_piece_fill_batch(span,&invalid,arena)));
    assert_eq!(piece_view(a,4096).unwrap().version,old_a.version);
    assert_eq!(piece_view(b,4096).unwrap().version,old_b.version);
    assert!(unsafe{fill_piece_memory(base+3840,512)});
    let new_a=piece_view(a,4096).unwrap();
    let new_b=piece_view(b,4096).unwrap();
    assert!(new_a.same_view(&old_a) && new_b.same_view(&old_b));
    assert_ne!(new_a.version.generation,old_a.version.generation);
    assert_ne!(new_b.version.generation,old_b.version.generation);
    // One storage producer crosses the same placement boundary. Both
    // CPU-visible generations stay closed until the complete capture.
    let stream=begin_piece_storage(base+3968,256).unwrap().expect("cross-placement storage");
    with_registry(|r|assert!(r.attach_piece_alias(3,a,64).is_none(),"no alias admission during storage"));
    assert!(!piece_view(a,4096).unwrap().cpu_current);
    assert!(!piece_view(b,4096).unwrap().cpu_current);
    system[3968..4224].fill(0xc8);
    assert!(stream.finish());
    let new_a=piece_view(a,4096).unwrap();
    let new_b=piece_view(b,4096).unwrap();
    assert!(new_a.same_view(&old_a) && new_b.same_view(&old_b));
    assert!(new_a.cpu_current && new_b.cpu_current);
    // A logical alias at +1024 locks its exact offset range at +1536.
    // The logical GPU address remains unchanged and both ranges must
    // be within the same placement.
    with_registry(|r|{
        assert!(r.attach_piece_alias_offset(3,a+1024,256,512).is_some());
        assert!(r.attach_piece_alias_offset(4,a+3840,256,1).is_none());
        assert_eq!(r.piece_alias_source(3,256),Some(a+1024));
    });
    let mut lock=[0u8;0x40];
    let record=lock.as_mut_ptr() as usize;
    assert!(unsafe{prepare_piece_lock(record,3,a+1024,256,2)}.is_none());
    let data=unsafe{prepare_piece_lock(record,3,a+1536,256,2)}.unwrap();
    assert_eq!(data,base+1536);
    lock[..8].copy_from_slice(&(data as u64).to_le_bytes());
    lock[0x18..0x1c].copy_from_slice(&256u32.to_le_bytes());
    lock[0x30..0x38].copy_from_slice(&3u64.to_le_bytes());
    lock[0x3c]=2;
    unsafe{locked(record);}
    system[1536..1792].fill(0x5d);
    unsafe{unlocking(record);}
    with_registry(|r|{
        r.release(3);
        assert!(r.attach_piece_alias_dynamic(4,a+1024,256).is_some());
    });
    let mut lock=[0u8;0x40];
    let record=lock.as_mut_ptr() as usize;
    assert!(unsafe{prepare_piece_lock(record,4,a+3841,256,2)}.is_none());
    let data=unsafe{prepare_piece_lock(record,4,a+3840,256,2)}.unwrap();
    assert_eq!(data,base+3840);
    lock[..8].copy_from_slice(&(data as u64).to_le_bytes());
    lock[0x18..0x1c].copy_from_slice(&256u32.to_le_bytes());
    lock[0x30..0x38].copy_from_slice(&4u64.to_le_bytes());
    lock[0x3c]=2;
    unsafe{locked(record);}
    system[3840..4096].fill(0xd3);
    unsafe{unlocking(record);}
    with_registry(|r|r.release(4));
    // A cross-placement short read must seed the GPU-owned suffix
    // while preserving the adjacent CPU-current placement and identity.
    let writer=host.new_list().unwrap();
    let gpu_a=declare_piece_writer(&writer,a+4032,64).unwrap();
    let (source,data)=host.upload_buffer(64).unwrap();
    unsafe{data.write_bytes(0x47,64);}
    writer.keep(&source);
    unsafe{writer.list.CopyBufferRegion(gpu_a.binding.buffer(),gpu_a.offset,&source,0,64);}
    writer.close();host.execute(&[&writer]);
    assert_eq!(&system[4032..4096],&[0xd3;64]);
    let short=begin_piece_storage(base+4032,128).unwrap().expect("mixed ownership storage");
    assert_eq!(&system[4032..4096],&[0x47;64]);
    assert_eq!(&system[4096..4160],&[0xc8;64]);
    system[4032..4040].fill(0x52);
    assert!(short.finish());
    let new_a=piece_view(a,4096).unwrap();
    let new_b=piece_view(b,4096).unwrap();
    assert!(new_a.gpu_owned && new_a.same_view(&old_a));
    assert!(new_b.cpu_current && new_b.same_view(&old_b));
    let expected=system.clone();
    system.fill(0x99);
    let back=host.read_back_buffer(N as u64).unwrap();
    let list=host.new_list().unwrap();
    list.keep(&back);
    for (i,v) in [new_a,new_b].iter().enumerate(){
        v.binding.retain(&list);
        unsafe{list.list.CopyBufferRegion(&back,(i*4096) as u64,v.binding.buffer(),v.offset,4096);}
    }
    list.close();
    host.execute(&[&list]);
    unsafe{
        let mut p=std::ptr::null_mut();
        back.Map(0,None,Some(&mut p)).unwrap();
        assert_eq!(std::slice::from_raw_parts(p.cast::<u8>(),N),expected.as_slice());
        back.Unmap(0,None);
    }
    println!("DR15_MULTI_PIECE_FILL_EXACT bytes=8192 filled=512 stale_batch_rejected=1");
}

#[cfg(all(test,windows,feature="diagnostics"))]
#[test]
#[ignore = "requires WARP"]
fn dr15_gpu_written_piece_warp_exact(){
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let host=crate::host::host().expect("WARP");
    hooked();
    assert!(unsafe{open_pieces(1<<36,1)});
    let mut system=vec![0x11u8;4096];
    let base=system.as_ptr() as usize;
    let mut original_record=[0u8;0x40];
    let original_object=original_record.as_mut_ptr() as usize;
    original_record[8..12].copy_from_slice(&1024u32.to_le_bytes());
    original_record[0xc..0xe].copy_from_slice(&4u16.to_le_bytes());
    original_record[0xe..0x10].copy_from_slice(&0x88u16.to_le_bytes());
    let mut original_init=[0u8;0x28];
    // A reserved but uncommitted range cannot publish a synthetic
    // address or leave a provisional ownership entry on legacy fallback.
    use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,MEM_RESERVE,MEM_RELEASE,PAGE_READWRITE};
    let missing=unsafe{VirtualAlloc(std::ptr::null(),65536,MEM_RESERVE,PAGE_READWRITE)} as usize;
    assert_ne!(missing,0);
    original_init[0x10..0x18].copy_from_slice(&(missing as u64).to_le_bytes());
    unsafe{create(original_object,original_init.as_ptr() as usize,None);}
    assert!(unsafe{prepare_streamed_piece(original_object,missing,4096,0x88)}.is_none());
    assert!(read_registry(|r|r.version(original_object)).flatten().is_none());
    unsafe{create(original_object,original_init.as_ptr() as usize,Some(false));}
    assert_ne!(unsafe{VirtualFree(missing as *mut _,0,MEM_RELEASE)},0);
    original_init[0x10..0x18].copy_from_slice(&(base as u64).to_le_bytes());
    unsafe{create(original_object,original_init.as_ptr() as usize,None);}
    let address=unsafe{prepare_streamed_piece(original_object,base,4096,0x88)}.expect("writable original DEFAULT piece");
    original_record[0x18..0x20].copy_from_slice(&(base as u64).to_le_bytes());
    original_record[0x38..0x40].copy_from_slice(&address.to_le_bytes());
    unsafe{create(original_object,original_init.as_ptr() as usize,Some(true));}
    let original=piece_view(address,4096).unwrap();
    assert_eq!(piece_readable(address,4096),Some(base as u64));
    // No CPU pointer or lock may be published inside a mapping change,
    // including the CPU-current and write-only shortcuts.
    {
        let _remap=crate::watch::title_memory_remapping();
        assert!(unsafe{readback_piece(address,4096)}.is_none());
        assert!(unsafe{prepare_piece_lock(original_object+0x100,original_object,address,4096,2)}.is_none());
    }
    assert_eq!(unsafe{readback_piece(address,4096)},Some(base));
    assert!(piece_view(address,4096).unwrap().same_view(&original));
    let writer=host.new_list().unwrap();
    let owned=declare_piece_writer(&writer,address+256,512).expect("exact native writer");
    assert!(owned.gpu_owned && !owned.read_only);
    assert!(piece_readable(address,1).is_none());
    assert!(declare_piece_writer(&writer,address+4090,7).is_none());
    assert!(unsafe{readback_piece(address,4096)}.is_none(),"unsubmitted writer must not land old bytes");
    assert!(begin_piece_storage(base+256,128).is_err(),"storage must not seed from an unsubmitted writer");
    assert!(piece_view(address,4096).unwrap().same_view(&original));
    // Exercise the real shared creation wrapper for a native alias.
    let mut alias=[0u8;0x40];
    let object=alias.as_mut_ptr() as usize;
    alias[8..12].copy_from_slice(&128u32.to_le_bytes());
    alias[0xc..0xe].copy_from_slice(&4u16.to_le_bytes());
    alias[0xe..0x10].copy_from_slice(&0x88u16.to_le_bytes());
    let mut init=[0u8;0x28];
    init[0x10..0x18].copy_from_slice(&(address+256).to_le_bytes());
    unsafe{create(object,init.as_ptr() as usize,None);}
    assert_eq!(prepare_piece_alias(object,address+256,512),Some(base+256));
    alias[0x18..0x20].copy_from_slice(&((base+256) as u64).to_le_bytes());
    alias[0x38..0x40].copy_from_slice(&(address+256).to_le_bytes());
    unsafe{create(object,init.as_ptr() as usize,Some(true));}
    assert_eq!(piece_alias_source(object,512),Some(address+256));
    assert_eq!(piece_alias_source(object,513),None);
    with_registry(|r|r.release(original_object));
    assert!(piece_view(address,4096).unwrap().same_view(&original));
    let (upload,into)=host.upload_buffer(512).unwrap();
    unsafe{into.write_bytes(0x9a,512);}
    owned.binding.retain(&writer);writer.keep(&upload);
    unsafe{writer.list.CopyBufferRegion(owned.binding.buffer(),owned.offset,&upload,0,512);}
    writer.close();host.execute(&[&writer]);
    assert_eq!(&system[256..384],&[0x11;128]);
    // A short/failed storage read can leave an arbitrary suffix untouched.
    // The seed must be the current GPU contents, not the old system copy.
    let short=crate::begin_native_stream_write(base+256,128).unwrap().expect("GPU-owned storage seed");
    assert_eq!(&system[256..384],&[0x9a;128]);
    system[256..272].fill(0xc4);
    assert!(short.finish());
    assert!(piece_view(address,4096).unwrap().same_view(&original));
    // The title's exact announced fill affects a disjoint range, not
    // the GPU-owned bytes and not ownership of the remaining CPU copy.
    system[1024..1280].fill(0x63);
    assert!(unsafe{fill_piece_memory(base+1024,256)});
    let current=piece_view(address,4096).unwrap();
    assert!(current.gpu_owned && current.same_view(&original));
    let stream=crate::begin_native_stream_write(base+1536,256).unwrap().expect("native storage");
    system[1536..1792].fill(0x74);
    crate::stream_retry(base+1600,64);
    assert!(stream.finish());
    assert!(piece_view(address,4096).unwrap().same_view(&original));
    assert!(piece_readable(address+1024,1).is_none());
    // Exercise the production same-slot overlapping copy, then a
    // strided texture readback into the native placement. Padding survives.
    let copies=host.new_list().unwrap();
    assert!(copies.place_copy((address+512) as usize,(address+256) as usize,512)==crate::host::PlaceCopy::Copy);
    let (row_upload,row_data)=host.upload_buffer(512).unwrap();
    unsafe{row_data.write_bytes(0xaa,512);}
    let temp=host.uav_buffer(512).unwrap();
    copies.keep(&row_upload);
    unsafe{copies.list.CopyBufferRegion(&temp,0,&row_upload,0,512);}
    assert!(copies.piece_rows(&temp,address+2048,16,2,256,32));
    copies.close();host.execute(&[&copies]);
    let back=host.read_back_buffer(4096).unwrap();
    let reader=host.new_list().unwrap();
    let from=reader.place_source(address as usize,4096).expect("native texture source");
    reader.keep(&back);
    unsafe{reader.list.CopyBufferRegion(&back,0,&from,0,4096);}
    reader.close();host.execute(&[&reader]);
    let mut expected=vec![0x11u8;4096];
    expected[256..1024].fill(0x9a);expected[1024..1280].fill(0x63);
    expected[256..272].fill(0xc4);expected[512..528].fill(0xc4);
    expected[1536..1792].fill(0x74);
    expected[2048..2064].fill(0xaa);expected[2080..2096].fill(0xaa);
    unsafe{
        let mut data=std::ptr::null_mut();
        back.Map(0,None,Some(&mut data)).unwrap();
        assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),4096),expected.as_slice());
        back.Unmap(0,None);
    }
    assert_eq!(unsafe{readback_piece(address,4096)},Some(base));
    assert_eq!(system,expected);
    assert!(piece_readable(address,1).is_none(),"readback is not CPU ownership");
    let mut lock=[0u8;0x40];
    let id=lock.as_mut_ptr() as usize;
    let alias_address=address+256;
    let data=unsafe{prepare_piece_lock(id,object,alias_address,512,1)}.expect("read-only native lock");
    assert_eq!(data,base+256);
    lock[..8].copy_from_slice(&(data as u64).to_le_bytes());
    lock[0x18..0x1c].copy_from_slice(&512u32.to_le_bytes());
    lock[0x30..0x38].copy_from_slice(&(object as u64).to_le_bytes());
    lock[0x3c]=1;
    unsafe{locked(id);}
    let rejected=host.new_list().unwrap();
    assert!(declare_piece_writer(&rejected,alias_address,512).is_none());
    unsafe{unlocking(id);}
    assert!(piece_view(alias_address,512).is_some());
    lock[0x3c]=3;
    assert_eq!(unsafe{prepare_piece_lock(id,object,alias_address,512,3)},Some(data));
    unsafe{locked(id);}
    system[300..308].fill(0xce);
    unsafe{unlocking(id);}
    assert_eq!(unsafe{readback_piece(alias_address,512)},Some(data));
    assert_eq!(&system[300..308],&[0xce;8]);
    // No-overwrite snapshots the prior GPU bytes and changes only the
    // requested CPU content, while discard avoids a GPU readback.
    lock[0x3c]=5;
    assert_eq!(unsafe{prepare_piece_lock(id,object,alias_address,512,5)},Some(data));
    unsafe{locked(id);}
    system[320..328].fill(0x17);
    unsafe{unlocking(id);}
    assert_eq!(unsafe{readback_piece(alias_address,512)},Some(data));
    assert_eq!(&system[300..308],&[0xce;8]);
    assert_eq!(&system[320..328],&[0x17;8]);
    lock[0x3c]=4;
    assert_eq!(unsafe{prepare_piece_lock(id,object,alias_address,512,4)},Some(data));
    unsafe{locked(id);}
    system[256..768].fill(0xd2);
    unsafe{unlocking(id);}
    assert_eq!(unsafe{readback_piece(address,4096)},Some(base));
    assert_eq!(&system[256..768],&[0xd2;512]);
    assert_eq!(&system[768..1024],&[0x9a;256]);
    unsafe{buffer_releasing(object);}
    assert!(piece_view(address,1).is_none());
    println!("DR15_GPU_WRITTEN_PIECE_EXACT bytes=4096");
}


// Exercise the real memory::ready CPU-return path, including a recorded
// list replay and retirement before submission. The writer copies known
// bytes through the retained GPU placement, never through a CPU pointer.
#[cfg(all(test,windows,feature="diagnostics"))]
#[test]
#[ignore="requires WARP and an isolated process"]
fn dr15_native_directory_return_warp_exact(){
    use crate::memory::{self,Use};
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    assert_eq!(std::env::var("VICTORY_SEMANTIC_NATIVE").as_deref(),Ok("1"));
    let host=crate::host::host().expect("WARP device");
    hooked();
    assert!(unsafe{open_pieces(1<<36,1)});
    const N:usize=4096;
    let mut system=vec![0x11u8;N];
    let neighbor=vec![0x33u8;N];
    let object=system.as_ptr() as usize;
    let other=neighbor.as_ptr() as usize;
    let address=unsafe{test_allocate_piece(object,&system)}.expect("native allocation");
    let other_address=unsafe{test_allocate_piece(other,&neighbor)}.expect("packed neighbor");
    assert_eq!(address>>16,other_address>>16);
    let heap=crate::descriptor::host::HostHeap::new(false,16).expect("directory heap");
    let list=host.new_list().unwrap();
    let at=address+256;
    let len=N-256;
    let ready=memory::ready(&list,&heap,&[at],&[at],&[],Use::Builds{back:true},
        Some([1,1,1]),true).expect("actual scoped CPU return");
    assert!(ready.write_scope.is_some());
    assert!(list.needs_native_cpu_boundary());
    let view=piece_view(at,len).unwrap();
    assert!(view.gpu_owned);
    let (upload,into)=host.upload_buffer(len as u64).unwrap();
    unsafe{into.write_bytes(0x9a,len);}
    list.keep(&upload);
    unsafe{list.list.CopyBufferRegion(view.binding.buffer(),view.offset,&upload,0,len as u64);}
    list.close();
    assert_eq!(&system[..],&[0x11;N]);
    host.execute(&[&list]);
    assert_eq!(&system[..256],&[0x11;256]);
    assert_eq!(&system[256..],&[0x9a;N-256]);
    assert_eq!(&neighbor[..],&[0x33;N]);
    unsafe{into.write_bytes(0xb7,len);}
    host.execute(&[&list]);
    assert_eq!(&system[..256],&[0x11;256]);
    assert_eq!(&system[256..],&[0xb7;N-256]);
    assert_eq!(&neighbor[..],&[0x33;N]);
    // The closed list still owns its old GPU placement. A retired
    // CPU mapping must not receive the old writer's replay.
    with_registry(|r|r.release(object));
    system.fill(0x44);
    unsafe{into.write_bytes(0x55,len);}
    host.execute(&[&list]);
    assert_eq!(&system[..],&[0x44;N]);
    assert_eq!(&neighbor[..],&[0x33;N]);
    assert_eq!(unsafe{readback_piece(other_address,N)},Some(other));
    with_registry(|r|r.release(other));
    println!("DR15_NATIVE_DIRECTORY_RETURN_EXACT bytes={len} replay=1 retired=1 neighbor=1");
    drop(view);
    drop(list);

    // Large destinations follow the same ownership route as the legacy
    // non-small builder: no implicit CPU return, exact explicit readback.
    const BIG:usize=512<<10;
    let mut large=vec![0x21u8;BIG];
    let large_object=large.as_ptr() as usize;
    let large_address=unsafe{test_allocate_piece(large_object,&large)}.expect("large native allocation");
    let offset=65536+256;
    let bytes=BIG-offset;
    let at=large_address+offset as u64;
    let list=host.new_list().unwrap();
    let ready=memory::ready(&list,&heap,&[at],&[at],&[],Use::Builds{back:true},
        Some([1,1,1]),true).expect("large scoped destination");
    assert!(ready.write_scope.is_some());
    assert!(!list.needs_native_cpu_boundary(),"large GPU-owned write must not schedule an eager return");
    let view=piece_view(at,bytes).unwrap();
    assert!(view.gpu_owned);
    let (upload,into)=host.upload_buffer(bytes as u64).unwrap();
    unsafe{into.write_bytes(0x61,bytes);}
    list.keep(&upload);
    unsafe{list.list.CopyBufferRegion(view.binding.buffer(),view.offset,&upload,0,bytes as u64);}
    list.close();
    host.execute(&[&list]);
    assert!(large.iter().all(|&b|b==0x21));
    assert_eq!(unsafe{readback_piece(at,bytes)},Some(large_object+offset));
    assert!(large[..offset].iter().all(|&b|b==0x21));
    assert!(large[offset..].iter().all(|&b|b==0x61));
    unsafe{into.write_bytes(0x82,bytes);}
    host.execute(&[&list]);
    assert_eq!(unsafe{readback_piece(at,bytes)},Some(large_object+offset));
    assert!(large[..offset].iter().all(|&b|b==0x21));
    assert!(large[offset..].iter().all(|&b|b==0x82));
    with_registry(|r|r.release(large_object));
    println!("DR15_NATIVE_DIRECTORY_LARGE_EXACT bytes={bytes} lazy=1 replay=1 prefix=1");
}
