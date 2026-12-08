// SPDX-License-Identifier: GPL-3.0-or-later
//! Streamed GPU pieces allocation core. First-fit units and address layout
//! from Mandy #152 (2daa3ef8, main 0ae1217e), adapted from iceboerg00/larp-amd.
//! Registry remains the ownership authority. This book indexes native
//! placements only; no system-address or object ownership map is added.
//! The native backend must establish exact initial content and hold the
//! lease through recording, queued execution and the consumer fence.
//! Native slots and list lifetimes share the real host submission fence.
//! Title admission and engine address rewriting are not wired yet.

use crate::semantic_memory::{Ownership,Registry,Version};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::{Arc,atomic::{AtomicU64,Ordering}};

pub(crate) const LARGE:u64=256<<20;
const TAIL:u64=1<<20;
const UNIT:u64=256;
const PAD:u64=256;
const DIRECTORY_PAGE:u64=65536;
const UNITS:u32=((LARGE-TAIL)/UNIT) as u32;
const MIN_SLOT:u64=16<<20;

// Keep the virtual address stride independent of committed VRAM.
fn slot_bytes(used:usize)->Option<u64> {
    let need=u64::from(units_for(used)?)*UNIT+TAIL;
    Some(need.checked_next_power_of_two()?.max(MIN_SLOT).min(LARGE))
}

fn units_for(used:usize)->Option<u32> {
    let n=PAD.checked_add(u64::try_from(used.max(1)).ok()?)?.div_ceil(UNIT);
    (n<=u64::from(UNITS)).then_some(n as u32)
}

/// `n` units from the first free run that has them.
fn take_units(free: &mut BTreeMap<u32, u32>, n: u32) -> Option<u32> {
    let (&first, &len) = free.iter().find(|&(_, &len)| len >= n)?;
    free.remove(&first);
    if len > n {
        free.insert(first + n, len - n);
    }
    Some(first)
}

/// Units `[first, first + n)` free again, joined with their neighbours.
fn give(free: &mut BTreeMap<u32, u32>, mut first: u32, mut n: u32) {
    if let Some((&a, &len)) = free.range(..first).next_back()
        && a + len == first
    {
        free.remove(&a);
        first = a;
        n += len;
    }
    if let Some(&len) = free.get(&(first + n)) {
        free.remove(&(first + n));
        n += len;
    }
    free.insert(first, n);
}



#[cfg(windows)]
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct MapRange{start:usize,end:usize,stamp:u64,gpu_stamp:u64}

#[cfg(windows)]
struct MappedRange{range:MapRange,baseline:Vec<u8>,current_stamp:u64,current_gpu_stamp:u64}
#[cfg(windows)]
impl std::ops::Deref for MappedRange{
    type Target=MapRange;
    fn deref(&self)->&MapRange{&self.range}
}

pub(crate) struct Piece {
    pub(crate) version:Version,
    pub(crate) address:u64,
    slot:u32,
    first:u32,
    units:u32,
    last_fence:AtomicU64,
    write_stamp:AtomicU64,
    pending_writers:AtomicU64,
    // Earliest page of a declared by-address writer. Claims survive the
    // placement's retirement until all recorded readers and fences land.
    directory_first:AtomicU64,
    // Recording a writer is not the same as submitting it. An already
    // exposed CPU scope may still publish writes before that submission.
    submitted_writers:AtomicU64,
    #[cfg(windows)]
    mapped:std::sync::Mutex<Vec<MappedRange>>,
}

pub(crate) struct PieceWriter{
    piece:Arc<Piece>,
    pending:std::sync::atomic::AtomicBool,
    range:(usize,usize),
    extra:Vec<(usize,usize)>,
}

impl PieceWriter{
    pub(crate) fn identity(&self)->usize{Arc::as_ptr(&self.piece) as usize}

    fn add_range(&mut self,range:(usize,usize)){
        if range.0>=self.range.0 && range.1<=self.range.1{return;}
        if range.0<=self.range.1 && self.range.0<=range.1{
            self.range=(self.range.0.min(range.0),self.range.1.max(range.1));
        }else if !self.extra.iter().any(|&(from,to)|from<=range.0 && range.1<=to){
            self.extra.push(range);
        }
    }

    pub(crate) fn merge_ranges(&mut self,other:&Self){
        self.add_range(other.range);
        for &range in &other.extra{self.add_range(range);}
    }

    pub(crate) fn append_ranges(&self,out:&mut Vec<(usize,usize)>){
        out.push(self.range);
        out.extend_from_slice(&self.extra);
    }

    pub(crate) fn submitted(&self){
        self.piece.submitted_writers.fetch_add(1,Ordering::AcqRel);
        self.piece.write_stamp.fetch_add(1,Ordering::AcqRel);
        if self.pending.swap(false,Ordering::AcqRel){
            self.piece.pending_writers.fetch_sub(1,Ordering::AcqRel);
        }
    }
}
impl Drop for PieceWriter{
    fn drop(&mut self){
        if *self.pending.get_mut(){self.piece.pending_writers.fetch_sub(1,Ordering::AcqRel);}
    }
}

impl Piece {
    /// Caller records the actual consumer fence before dropping its list
    /// reference. A not-yet-submitted list retains its Arc until execution.
    pub(crate) fn submitted(&self,required:u64)->bool {
        if required==0 || required==u64::MAX {return false;}
        self.last_fence.fetch_max(required,Ordering::AcqRel);
        true
    }

    pub(crate) fn offset(&self,address:u64,len:usize)->Option<u64> {
        let n=u64::try_from(len).ok()?;
        let relative=address.checked_sub(self.address)?;
        if n==0 || relative.checked_add(n)?>self.version.span.len() as u64 {return None;}
        Some(u64::from(self.first)*UNIT+PAD+relative)
    }
}

/// Native placement allocation, independent of title object discovery.
/// Only the shared Registry can validate a current immutable generation.
struct Placement {
    piece:Arc<Piece>,
    // Stable placement identity survives an exact, announced fill. The
    // registry generation still controls whether this address is readable.
    version:Version,
    published:bool,
    padding_initialized:bool,
}

/// A shader can discover an address through a BVH without a root bind.
/// An epoch protects all placements retired while such a reader can still
/// run. The same token is shared by lists recorded between retirements.
/// No scan of the live pieces on a draw or dispatch.
pub(crate) struct DirectoryReader {
    last_fence:AtomicU64,
}

impl DirectoryReader {
    pub(crate) fn submitted(&self,fence:u64)->bool {
        if fence==0 || fence==u64::MAX{return false;}
        self.last_fence.fetch_max(fence,Ordering::AcqRel);
        true
    }
}

pub(crate) struct Book {
    base:u64,
    slots:u32,
    free:BTreeMap<u32,BTreeMap<u32,u32>>,
    capacities:BTreeMap<u32,u32>,
    live:BTreeMap<u64,Placement>,
    // placement index only: the registry remains the generation authority.
    objects:BTreeMap<u64,BTreeSet<u64>>,
    resting:Vec<(Arc<Piece>,u64)>,
    reader_epoch:u64,
    readers:BTreeMap<u64,Arc<DirectoryReader>>,
    directory_claims:BTreeMap<u64,u32>,
    directory_dirty:bool,
}

impl Book {
    pub(crate) fn new(base:u64,slots:u32)->Option<Self> {
        let end=base.checked_add(u64::from(slots).checked_mul(LARGE)?)?;
        // VIctory's shader directory has 21 bits of 64 KiB pages.
        // Its last entry is the permanent null entry.
        if base==0 || !base.is_multiple_of(65536) || slots==0 || end>(1u64<<37)-65536 {return None;}
        Some(Self{base,slots,free:BTreeMap::new(),capacities:BTreeMap::new(),live:BTreeMap::new(),objects:BTreeMap::new(),resting:Vec::new(),reader_epoch:1,readers:BTreeMap::new(),directory_claims:BTreeMap::new(),directory_dirty:false})
    }

    pub(crate) fn directory_reader(&mut self)->Arc<DirectoryReader>{
        self.readers.entry(self.reader_epoch).or_insert_with(||Arc::new(DirectoryReader{last_fence:AtomicU64::new(0)})).clone()
    }

    fn retire_epoch(&mut self)->u64{
        let old=self.reader_epoch;
        self.reader_epoch=old.checked_add(1).expect("piece directory reader epoch exhausted");
        old
    }

    pub(crate) fn next_slot(&self)->Option<u32> {
        (0..self.slots).find(|s|!self.free.contains_key(s))
    }

    /// The caller has already made this native buffer and proved its
    /// address slot. Never reset an existing buffer's free space.
    pub(crate) fn add_buffer(&mut self,slot:u32)->bool {
        self.add_buffer_sized(slot,LARGE)
    }

    fn add_buffer_sized(&mut self,slot:u32,bytes:u64)->bool {
        if slot>=self.slots || self.free.contains_key(&slot) || !(MIN_SLOT..=LARGE).contains(&bytes) || !bytes.is_power_of_two(){return false;}
        let units=((bytes-TAIL)/UNIT) as u32;
        self.capacities.insert(slot,units);
        self.free.insert(slot,BTreeMap::from([(0,units)]));
        true
    }

    /// The caller reserves one piece for a current generation and
    /// publishes it only after the backend has established exact bytes.
    pub(crate) fn reserve(&mut self,registry:&Registry,version:Version)->Option<Arc<Piece>> {
        self.reserve_where(registry,version,|_|true)
    }

    fn reserve_where(&mut self,registry:&Registry,version:Version,allowed:impl Fn(u32)->bool)->Option<Arc<Piece>> {
        if version.owner!=Ownership::Immutable || !registry.current(version) {return None;}
        let units=units_for(version.span.len())?;
        let (slot,first)=self.free.iter_mut().find_map(|(&slot,free)|{
            if !allowed(slot){return None;}
            Some((slot,take_units(free,units)?))
        })?;
        let address=self.base+u64::from(slot)*LARGE+u64::from(first)*UNIT+PAD;
        let piece=Arc::new(Piece{version,address,slot,first,units,last_fence:AtomicU64::new(0),write_stamp:AtomicU64::new(0),pending_writers:AtomicU64::new(0),directory_first:AtomicU64::new(u64::MAX),submitted_writers:AtomicU64::new(0),#[cfg(windows)] mapped:std::sync::Mutex::new(Vec::new())});
        // Track the exact reservation before publication so a foreign,
        // retired or already released lease can never alter this book.
        let prior=self.live.insert(address,Placement{piece:piece.clone(),version,published:false,padding_initialized:false});
        assert!(prior.is_none(),"piece allocator reused live units");
        assert!(self.objects.entry(version.lifetime).or_default().insert(address));
        Some(piece)
    }

    pub(crate) fn publish(&mut self,registry:&Registry,piece:&Arc<Piece>)->bool {
        if !registry.current(piece.version) || piece.version.owner!=Ownership::Immutable {return false;}
        let Some(entry)=self.live.get_mut(&piece.address) else{return false;};
        if entry.published || !Arc::ptr_eq(&entry.piece,piece) {return false;}
        entry.published=true;
        true
    }

    fn lookup_ref(&self,registry:&Registry,address:u64,len:usize)->Option<&Arc<Piece>> {
        let (_,entry)=self.live.range(..=address).next_back()?;
        if !entry.published || !registry.current(entry.version) {return None;}
        entry.piece.offset(address,len)?;
        Some(&entry.piece)
    }

    pub(crate) fn lookup(&self,registry:&Registry,address:u64,len:usize)->Option<Arc<Piece>> {
        self.lookup_ref(registry,address,len).cloned()
    }

    /// Remove the address from lookup immediately. An older queued list
    /// still owns its immutable placement. Abandoned unpublished
    /// reservations use the same retirement path.
    pub(crate) fn release(&mut self,piece:Arc<Piece>)->bool {
        let Some(entry)=self.live.get(&piece.address) else{return false;};
        if !Arc::ptr_eq(&entry.piece,&piece) {return false;}
        self.live.remove(&piece.address);
        let lifetime=piece.version.lifetime;
        let addresses=self.objects.get_mut(&lifetime).expect("indexed placement");
        assert!(addresses.remove(&piece.address));
        if addresses.is_empty(){self.objects.remove(&lifetime);}
        let epoch=self.retire_epoch();
        self.resting.push((piece,epoch));
        true
    }

    // Revoke lookup immediately at a registry mutation; queued consumers
    // retain the exact prior placement until their actual fence completes.
    fn revoke_lifetime(&mut self,lifetime:u64)->usize {
        let Some(addresses)=self.objects.remove(&lifetime) else{return 0;};
        let count=addresses.len();
        let epoch=self.retire_epoch();
        for address in addresses {
            let placement=self.live.remove(&address).expect("indexed placement");
            self.resting.push((placement.piece,epoch));
        }
        count
    }

    fn holds(&self,address:u64,len:usize)->bool {
        let Some(end)=address.checked_add(len as u64) else{return false;};
        len!=0 && address>=self.base && end<=self.base+u64::from(self.slots)*LARGE
    }

    fn overlaps(&self,address:u64,len:usize)->bool {
        len!=0 && address<self.base+u64::from(self.slots)*LARGE && address.saturating_add(len as u64)>self.base
    }

    // A fully coalesced slot has neither live nor resting units.
    fn empty_slots(&self)->impl Iterator<Item=u32>+'_ {
        self.free.iter().filter_map(|(&slot,runs)|
            (runs.len()==1 && runs.get(&0)==self.capacities.get(&slot)).then_some(slot))
    }

    fn remove_empty(&mut self,slot:u32)->bool {
        if self.free.get(&slot).is_none_or(|runs|runs.len()!=1 || runs.get(&0)!=self.capacities.get(&slot)){
            return false;
        }
        debug_assert!(!self.live.values().any(|e|e.piece.slot==slot));
        debug_assert!(!self.resting.iter().any(|(p,_)|p.slot==slot));
        self.free.remove(&slot);
        self.capacities.remove(&slot);
        true
    }

    // Free bytes and largest contiguous free run, per slot. Never count
    // pending retirement as available space.
    fn fragmentation(&self,slot:u32)->Option<(u64,u64)> {
        let runs=self.free.get(&slot)?;
        Some((runs.values().map(|&n|u64::from(n)*UNIT).sum(),
            runs.values().copied().max().map_or(0,|n|u64::from(n)*UNIT)))
    }

    // A named directory writer always declares the tail of its placement.
    // Count page claims independently of slot topology: a new immutable
    // placement must not inherit a previously retired writer's permission.
    fn mark_directory_writer(&mut self,address:u64,len:usize)->Option<()> {
        let (_,entry)=self.live.range(..=address).next_back()?;
        if !entry.published{return None;}
        let piece=&entry.piece;
        piece.offset(address,len)?;
        let end=piece.address.checked_add(piece.version.span.len() as u64)?;
        if address.checked_add(len as u64)?!=end{return None;}
        let first=address/DIRECTORY_PAGE;
        let last=end.div_ceil(DIRECTORY_PAGE);
        let previous=piece.directory_first.load(Ordering::Relaxed).min(last);
        if first>=previous{return Some(());}
        for page in first..previous {
            let count=self.directory_claims.entry(page).or_insert(0);
            if *count==0{self.directory_dirty=true;}
            *count=count.checked_add(1).expect("directory page claim count");
        }
        piece.directory_first.store(first,Ordering::Relaxed);
        Some(())
    }

    pub(crate) fn settle(&mut self,completed:u64)->usize {
        if completed==u64::MAX {return 0;}
        // A dropped recorded reader is not sufficient if its real fence
        // is still in flight. Book owns one Arc; every deferred list owns
        // another. New leases can only be obtained under the Registry lock.
        self.readers.retain(|_,r|Arc::strong_count(r)!=1 || r.last_fence.load(Ordering::Acquire)>completed);
        let oldest=self.readers.keys().next().copied();
        let before=self.resting.len();
        self.resting.retain_mut(|(p,epoch)| {
            if oldest.is_some_and(|reader|reader<=*epoch){return true;}
            // Establish exclusive Arc ownership, including against a
            // concurrent deferred-list reference, before reading its fence.
            let Some(piece)=Arc::get_mut(p) else{return true;};
            if piece.last_fence.load(Ordering::Acquire)>completed {return true;}
            let first=*piece.directory_first.get_mut();
            if first!=u64::MAX {
                let last=(piece.address+piece.version.span.len() as u64).div_ceil(DIRECTORY_PAGE);
                for page in first..last {
                    let count=self.directory_claims.get_mut(&page).expect("live directory claim");
                    *count-=1;
                    if *count==0{
                        self.directory_claims.remove(&page);
                        self.directory_dirty=true;
                    }
                }
            }
            give(self.free.get_mut(&piece.slot).expect("live native slot"),piece.first,piece.units);
            false
        });
        before-self.resting.len()
    }
}

#[cfg(windows)]
pub(crate) mod native {
    use super::*;
    use crate::host::{Host,HostList};
    use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

    #[derive(Clone)]
    pub(crate) struct Binding {
        piece:Arc<Piece>,
        // The list holds the actual resource as well as the suballocation,
        // so destruction of the placement book cannot invalidate commands.
        buffer:ID3D12Resource,
    }

    // One scoped CPU pointer lease per resource (nested Map shares it).
    // Store coverage on the retained placement, never a second registry.
    static ACTIVE_MAPS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
    pub(crate) fn maps_active()->bool{ACTIVE_MAPS.load(Ordering::Acquire)!=0}

    pub(crate) struct MapLease{piece:Arc<Piece>,range:MapRange}
    impl MapLease{
        pub(crate) fn stamp(&self)->Option<u64>{
            let mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            mapped.iter().find(|r|r.range==self.range).map(|r|r.current_stamp)
        }
    }
    impl Drop for MapLease{
        fn drop(&mut self){
            let mut mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            let i=mapped.iter().position(|r|r.range==self.range).expect("live native Map scope");
            mapped.remove(i);
            ACTIVE_MAPS.fetch_sub(1,Ordering::Release);
        }
    }

    impl Binding {
        pub(crate) fn new(piece:&Arc<Piece>,buffer:&ID3D12Resource)->Self {
            Self{piece:piece.clone(),buffer:buffer.clone()}
        }
        pub(crate) fn submitted(&self,fence:u64)->bool {self.piece.submitted(fence)}
        pub(crate) fn same_placement(&self,other:&Self)->bool {Arc::ptr_eq(&self.piece,&other.piece)}
        pub(crate) fn identity(&self)->usize{Arc::as_ptr(&self.piece) as usize}
        pub(crate) fn buffer(&self)->&ID3D12Resource {&self.buffer}
        pub(crate) fn retain(&self,list:&HostList){list.keep_piece(&self.piece,&self.buffer);}
        pub(crate) fn writer(&self,start:usize,len:usize)->PieceWriter{
            let end=start.checked_add(len).expect("exact native writer range");
            self.piece.pending_writers.fetch_add(1,Ordering::AcqRel);
            self.piece.write_stamp.fetch_add(1,Ordering::AcqRel);
            PieceWriter{piece:self.piece.clone(),pending:std::sync::atomic::AtomicBool::new(true),
                range:(start,end),extra:Vec::new()}
        }
        pub(crate) fn append_mapped_ranges(&self,out:&mut Vec<(usize,usize)>){
            let mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            out.extend(mapped.iter().map(|r|(r.start,r.end)));
        }

        pub(crate) fn has_mapped_overlap(&self,start:usize,len:usize)->bool{
            let Some(end)=start.checked_add(len)else{return true;};
            self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner())
                .iter().any(|r|r.start<end && start<r.end)
        }

        // Return a single uncovered interval only if all other bytes
        // are already owned by live CPU scopes at the same writer stamp.
        // No extra GPU copy commands for a fragmented set of gaps.
        pub(crate) fn map_single_gap(&self,start:usize,len:usize,stamp:u64)->Option<(usize,usize)>{
            let end=start.checked_add(len)?;
            let mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            if self.read_stamp()!=Some(stamp) || mapped.iter().any(|r|
                r.start<end && start<r.end && r.current_stamp!=stamp){return None;}
            let mut at=start;
            let mut gap=None;
            for r in &*mapped{
                if r.end<=at{continue;}
                if r.start>=end{break;}
                if r.start>at && gap.replace((at-start,r.start-start)).is_some(){return None;}
                at=at.max(r.end.min(end));
                if at==end{break;}
            }
            if at<end && gap.replace((at-start,len)).is_some(){return None;}
            gap.filter(|&(from,to)|from!=0 || to!=len)
        }

        // A second alias can reuse fully covered CPU bytes without another
        // GPU copy. Validate and extend the lease under the same mutex.
        pub(crate) fn map_scope_covered(&self,start:usize,len:usize,stamp:u64)->Option<MapLease>{
            let end=start.checked_add(len)?;
            if start>=end{return None;}
            let mut mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            if self.read_stamp()!=Some(stamp) || mapped.iter().any(|r|
                r.start<end && start<r.end && r.current_stamp!=stamp){return None;}
            let mut at=start;
            for r in &*mapped{
                if r.end<=at{continue;}
                if r.start>at{break;}
                at=at.max(r.end);
                if at>=end{break;}
            }
            if at<end{return None;}
            mapped.try_reserve(1).ok()?;
            self.install_map(&mut mapped,start,end,stamp)
        }

        // Called only after validating the live Registry and writer stamp.
        // Overlapping CPU scopes already own their system bytes. A newly
        // mapped view may land GPU bytes only in uncovered gaps.
        // A scope from a different GPU writer stamp cannot be reused.
        pub(crate) unsafe fn map_scope(&self,start:usize,len:usize,stamp:u64,src:Option<*const u8>)->Option<MapLease>{
            unsafe{self.map_scope_captured(start,len,stamp,src,(0,len))}
        }

        // The source starts at captured.0 and contains captured.1-captured.0 bytes. Revalidate every
        // uncovered gap before writing any system bytes. If an earlier
        // scope closed during the GPU copy, the caller retries full readback.
        pub(crate) unsafe fn map_scope_captured(&self,start:usize,len:usize,stamp:u64,
            src:Option<*const u8>,captured:(usize,usize))->Option<MapLease>{
            let end=start.checked_add(len)?;
            let mut mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            if self.read_stamp()!=Some(stamp) || mapped.iter().any(|r|r.start<end && start<r.end && r.current_stamp!=stamp){return None;}
            mapped.try_reserve(1).ok()?;
            if let Some(src)=src{
                let (from,to)=captured;
                if from>to || to>len{return None;}
                if captured!=(0,len){
                    let mut at=start;
                    for r in &*mapped{
                        if r.end<=at{continue;}
                        if r.start>=end{break;}
                        if r.start>at && (at-start<from || r.start-start>to){return None;}
                        at=at.max(r.end.min(end));
                        if at==end{break;}
                    }
                    if at<end && (at-start<from || len>to){return None;}
                }
                // The GPU readback allocation begins at captured.0, not
                // the resource start. Never form a pointer before that allocation.
                let copy=|from:usize,to:usize|{
                    if from==to{return true;}
                    let offset=from-start;
                    if offset<captured.0 || to-start>captured.1{return false;}
                    unsafe{crate::safecopy::copy_event(from as *mut u8,src.add(offset-captured.0),to-from)}
                };
                let mut at=start;
                for r in &*mapped{
                    if r.end<=at{continue;}
                    if r.start>=end{break;}
                    let gap=r.start.max(at);
                    if !copy(at,gap){return None;}
                    at=at.max(r.end.min(end));
                    if at==end{break;}
                }
                if !copy(at,end){return None;}
            }
            self.install_map(&mut mapped,start,end,stamp)
        }

        // Keep the last published CPU contents for every open scope.
        // Overlapping scopes inherit the existing baseline, not the live
        // bytes: a new alias must never hide an earlier unannounced store.
        fn install_map(&self,mapped:&mut Vec<MappedRange>,start:usize,end:usize,stamp:u64)->Option<MapLease>{
            let gpu_stamp=self.piece.submitted_writers.load(Ordering::Acquire);
            let range=MapRange{start,end,stamp,gpu_stamp};
            let mut baseline=Vec::new();
            baseline.try_reserve_exact(end-start).ok()?;
            // The fault-safe copy initializes the entire reserved range on
            // success. Never expose a partially initialized baseline.
            if !unsafe{crate::safecopy::copy_event(baseline.as_mut_ptr(),start as *const u8,end-start)}{return None;}
            unsafe{baseline.set_len(end-start);}
            for old in mapped.iter(){
                let from=start.max(old.start);
                let to=end.min(old.end);
                if from<to{
                    if old.current_gpu_stamp!=gpu_stamp{return None;}
                    baseline[from-start..to-start].copy_from_slice(&old.baseline[from-old.start..to-old.start]);
                }
            }
            if self.read_stamp()!=Some(stamp) || self.piece.submitted_writers.load(Ordering::Acquire)!=gpu_stamp{return None;}
            let at=mapped.partition_point(|r|r.start<=start);
            mapped.insert(at,MappedRange{range,baseline,current_stamp:stamp,current_gpu_stamp:gpu_stamp});
            ACTIVE_MAPS.fetch_add(1,Ordering::Release);
            Some(MapLease{piece:self.piece.clone(),range})
        }

        // Capture live CPU writes once, before the next GPU consumer.
        // Every selected byte comes from this immutable local capture.
        // Unchanged CPU bytes from a stale GPU generation are not sent.
        // A dirty stale scope has no exact ownership proof and is refused.
        pub(crate) fn mapped_changes(&self)->Option<(u64,Vec<(crate::semantic_memory::Span,Vec<u8>)>)>{
            let gpu_stamp=self.piece.submitted_writers.load(Ordering::Acquire);
            let mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            let mut changes=Vec::new();
            let mut covered_end=0;
            // Sorted scopes share identical published baselines on their
            // overlap. Capture each covered byte at most once.
            for r in mapped.iter(){
                let start=r.start.max(covered_end);
                if start>=r.end{continue;}
                covered_end=r.end;
                let baseline=&r.baseline[start-r.start..];
                let mut bytes=Vec::new();
                bytes.try_reserve_exact(r.end-start).ok()?;
                // Capture directly into reserved storage; a failed copy
                // leaves the vector empty and cannot publish partial bytes.
                if !unsafe{crate::safecopy::copy_event(bytes.as_mut_ptr(),start as *const u8,r.end-start)}{return None;}
                unsafe{bytes.set_len(r.end-start);}
                if bytes.as_slice()==baseline{continue;}
                if r.current_gpu_stamp!=gpu_stamp{return None;}
                let mut at=0;
                while at<bytes.len(){
                    let end=(at+4096).min(bytes.len());
                    if bytes[at..end]==baseline[at..end]{at=end;continue;}
                    let first=at;
                    at=end;
                    while at<bytes.len(){
                        let end=(at+4096).min(bytes.len());
                        if bytes[at..end]==baseline[at..end]{break;}
                        at=end;
                    }
                    // Coalesce only contiguous dirty chunks within this
                    // exact GPU-current scope. Never fill an unmapped gap.
                    let span=crate::semantic_memory::Span::new(start+first,at-first)?;
                    if first==0 && at==bytes.len(){
                        changes.push((span,bytes));
                        break;
                    }
                    changes.push((span,bytes[first..at].to_vec()));
                }
            }
            (self.piece.submitted_writers.load(Ordering::Acquire)==gpu_stamp).then_some((gpu_stamp,changes))
        }

        pub(crate) fn synthetic_address(&self)->u64{self.piece.address}

        // Snapshot the union of open scopes after the writer's actual
        // submission stamp has advanced. Each interval is GPU-readable
        // in this retained DEFAULT placement; gaps are not read back.
        pub(crate) fn mapped_readback_plan(&self,writes:&[(usize,usize)])
            ->Option<(u64,u64,Vec<crate::semantic_memory::Span>,Vec<(usize,usize)>)>{
            let gpu_stamp=self.piece.submitted_writers.load(Ordering::Acquire);
            let stamp=self.piece.write_stamp.load(Ordering::Acquire);
            let mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            let mut selected=Vec::new();
            let mut waiting=Vec::new();
            for r in mapped.iter(){
                if r.current_gpu_stamp>=gpu_stamp{continue;}
                waiting.push((r.start,r.end));
                for &(from,to) in writes{
                    let a=r.start.max(from);
                    let b=r.end.min(to);
                    if a<b{selected.push((a,b));}
                }
            }
            selected.sort_unstable();
            let mut merged:Vec<(usize,usize)>=Vec::new();
            for (a,b) in selected{
                match merged.last_mut(){
                    Some(last) if a<=last.1=>last.1=last.1.max(b),
                    _=>merged.push((a,b)),
                }
            }
            let spans=merged.into_iter().map(|(a,b)|crate::semantic_memory::Span::new(a,b-a))
                .collect::<Option<Vec<_>>>()?;
            Some((gpu_stamp,stamp,spans,waiting))
        }

        // Land only intersections of declared GPU writes and still-open
        // scopes. A CPU store to a disjoint interval may have happened
        // during the flight and must survive the GPU readback.
        pub(crate) unsafe fn land_mapped_readback(&self,gpu_stamp:u64,stamp:u64,
            spans:&[(crate::semantic_memory::Span,usize)],src:*const u8)->bool{
            let mut mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            for r in mapped.iter_mut(){
                if r.current_gpu_stamp>=gpu_stamp{continue;}
                for (span,offset) in spans{
                    let from=span.start().max(r.start);
                    let to=span.end().min(r.end);
                    if from>=to{continue;}
                    let len=to-from;
                    let Some(offset)=offset.checked_add(from-span.start())else{return false;};
                    let data=unsafe{src.add(offset)};
                    if !unsafe{crate::safecopy::copy_event(from as *mut u8,data,len)}{return false;}
                    let start=r.start;
                    r.baseline[from-start..to-start].copy_from_slice(unsafe{std::slice::from_raw_parts(data,len)});
                }
                r.current_gpu_stamp=gpu_stamp;
                r.current_stamp=stamp;
            }
            true
        }

        pub(crate) fn mapped_stamp_current(&self,stamp:u64)->bool{
            self.piece.submitted_writers.load(Ordering::Acquire)==stamp
        }

        // Advance the baseline using exactly the captured bytes that were
        // queued, including every overlapping alias. No second live read.
        pub(crate) fn mapped_published(&self,span:crate::semantic_memory::Span,bytes:&[u8]){
            let mut mapped=self.piece.mapped.lock().unwrap_or_else(|e|e.into_inner());
            let stamp=self.piece.submitted_writers.load(Ordering::Acquire);
            for r in mapped.iter_mut().filter(|r|r.current_gpu_stamp==stamp){
                let from=span.start().max(r.start);
                let to=span.end().min(r.end);
                if from<to{
                    let start=r.start;
                    r.baseline[from-start..to-start].copy_from_slice(&bytes[from-span.start()..to-span.start()]);
                }
            }
        }

        pub(crate) fn read_stamp(&self)->Option<u64>{
            let stamp=self.piece.write_stamp.load(Ordering::Acquire);
            (self.piece.pending_writers.load(Ordering::Acquire)==0 &&
                self.piece.write_stamp.load(Ordering::Acquire)==stamp).then_some(stamp)
        }
    }

    /// exact descriptor/root view; COM identity alone does not identify a piece.
    #[derive(Clone)]
    pub(crate) struct View {
        pub(crate) binding:Binding,
        pub(crate) offset:u64,
        pub(crate) gpu:u64,
        pub(crate) system:usize,
        pub(crate) len:usize,
        pub(crate) read_only:bool,
        pub(crate) gpu_owned:bool,
        pub(crate) cpu_current:bool,
        pub(crate) version:Version,
        pub(crate) cbv_capacity:usize,
    }
    impl View {
        pub(crate) fn same_view(&self,other:&Self)->bool {
            self.binding.same_placement(&other.binding) && self.offset==other.offset && self.len==other.len
        }
    }

    // larp-amd pieces::go_up / take (52b27468). A queued copy owns
    // both the immutable staging bytes and the exact native placement.
    pub(crate) struct PieceUpload {
        binding:Binding,
        source:crate::host::send::StagedCapture,
        relative:usize,
    }
    impl PieceUpload {
        pub(crate) fn submitted(&self,fence:u64)->bool{self.binding.submitted(fence)}
        unsafe fn record_range(&self,list:&windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList,from:usize,len:usize){
            let piece=&self.binding.piece;
            let at=u64::from(piece.first)*UNIT+PAD+self.relative as u64+from as u64;
            unsafe{self.source.copy_range_to(list,self.binding.buffer(),at,from,len);}
        }

        // Larp copy_runs separates overlapping destination writes. Here
        // reuse HeapFeed's existing exact last-writer overlay so all
        // final ranges can share one COPY command list. Distinct retained
        // placements cannot alias even when they share the same buffer.
        pub(crate) unsafe fn record_batch(copies:&[Self],list:&windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList){
            use crate::semantic_ranges::{CopyRange,final_ranges};
            if copies.is_empty(){return;}
            if let [copy]=copies{unsafe{copy.record_range(list,0,copy.source.len());}return;}
            let mut by_piece:BTreeMap<usize,Vec<CopyRange>>=BTreeMap::new();
            for (source,c) in copies.iter().enumerate(){
                let at=c.relative;
                by_piece.entry(Arc::as_ptr(&c.binding.piece) as usize).or_default().push(
                    CopyRange{at,end:at+c.source.len(),source,offset:0});
            }
            for ranges in by_piece.into_values(){
                for r in final_ranges(ranges).expect("validated piece copy ranges"){
                    unsafe{copies[r.source].record_range(list,r.offset,r.end-r.at);}
                }
            }
        }
        pub(crate) unsafe fn finished(self){unsafe{self.source.finished();}}
    }

    pub(crate) struct Pending(Binding);

    impl Pending {
        /// An ordered native producer writes into the final piece, not an
        /// intermediate replica. Retain the reservation until completion.
        pub(crate) fn destination(&self,list:&HostList)->(&ID3D12Resource,u64) {
            list.keep_piece(&self.0.piece,&self.0.buffer);
            let p=&self.0.piece;
            (&self.0.buffer,u64::from(p.first)*UNIT+PAD)
        }
    }

    #[derive(Clone)]
    pub(crate) struct DirectorySlot {
        pub(crate) index:u32,
        pub(crate) start:u64,
        pub(crate) bytes:u64,
        pub(crate) buffer:ID3D12Resource,
        // Clear its directory pages first; keep the descriptor unchanged
        // until all recorded readers of the old mapping retire.
        pub(crate) visible:bool,
        pub(crate) writable_pages:Vec<u64>,
    }

    struct NativeSlot {
        buffer:ID3D12Resource,
        gpu:u64,
        bytes:u64,
        // A mapped read-only slot cannot be a GPU producer destination.
        mapped:Option<usize>,
        retiring:Option<u64>,
    }

    pub(crate) struct NativeBook {
        book:Book,
        slots:BTreeMap<u32,NativeSlot>,
        directory_revision:u64,
        staging:Option<crate::host::send::EventStaging>,
        uploads:Vec<PieceUpload>,
        upload_bytes:usize,
    }

    impl NativeBook {
        pub(crate) fn new(base:u64,slots:u32)->Option<Self> {
            Some(Self{book:Book::new(base,slots)?,slots:BTreeMap::new(),directory_revision:1,staging:None,uploads:Vec::new(),upload_bytes:0})
        }

        // Larp/Mandy's large persistent buffers, allocated lazily in the
        // existing device-local allocator. No silent system-memory fallback.
        fn add_slot(&mut self,host:&Host,mapped:bool,used:usize)->Option<()> {
            let bytes=slot_bytes(used)?;
            // Evict fully retired slots of either class before adding VRAM.
            self.trim_empty(false);
            if !host.piece_budget_allows(bytes) {
                self.trim_empty(true);
                if !host.piece_budget_allows(bytes){return None;}
            }
            let slot=self.book.next_slot().or_else(||{
                self.trim_empty(true);
                self.book.next_slot()
            })?;
            let (buffer,data)=if mapped {
                let (buffer,data)=host.mapped_piece_buffer(bytes)?;
                (buffer,Some(data as usize))
            }else{(host.uav_buffer(bytes)?,None)};
            let gpu=unsafe{buffer.GetGPUVirtualAddress()};
            if gpu==0 || !gpu.is_multiple_of(UNIT) || gpu.checked_add(bytes).is_none() {return None;}
            if !self.book.add_buffer_sized(slot,bytes) {return None;}
            self.slots.insert(slot,NativeSlot{buffer,gpu,bytes,mapped:data,retiring:None});
            if !mapped{self.directory_changed();}
            Some(())
        }

        fn directory_changed(&mut self){self.directory_revision=self.directory_revision.checked_add(1).expect("piece directory revision exhausted");}
        pub(crate) fn directory_revision(&self)->u64{self.directory_revision}
        pub(crate) fn directory_reader(&mut self)->Arc<DirectoryReader>{self.book.directory_reader()}
        pub(crate) fn directory_slots(&self)->Vec<DirectorySlot>{
            // Shader memory views in VIctory are raw UAVs. GPU_UPLOAD
            // resources cannot legally be installed in this directory.
            self.slots.iter().filter(|(_,slot)|slot.mapped.is_none()).map(|(&index,slot)|{
                let start=self.book.base+u64::from(index)*LARGE;
                let writable_pages=self.book.directory_claims.range(start/DIRECTORY_PAGE..(start+slot.bytes)/DIRECTORY_PAGE)
                    .map(|(&page,_)|page).collect();
                DirectorySlot{index,start,bytes:slot.bytes,buffer:slot.buffer.clone(),visible:slot.retiring.is_none(),writable_pages}
            }).collect()
        }

        pub(crate) fn mark_directory_writer(&mut self,address:u64,len:usize)->Option<()> {
            self.book.mark_directory_writer(address,len)?;
            if std::mem::take(&mut self.book.directory_dirty){self.directory_changed();}
            Some(())
        }

        pub(crate) fn reserve(&mut self,host:&Host,registry:&Registry,version:Version)->Option<Pending> {
            if version.owner!=Ownership::Immutable || !registry.current(version) {return None;}
            units_for(version.span.len())?;
            self.settle(host);
            let slots=&self.slots;
            let piece=match self.book.reserve_where(registry,version,|s|slots[&s].mapped.is_none() && slots[&s].retiring.is_none()) {
                Some(p)=>p,
                None=>{
                    self.add_slot(host,false,version.span.len())?;
                    let slots=&self.slots;
                    self.book.reserve_where(registry,version,|s|slots[&s].mapped.is_none() && slots[&s].retiring.is_none())?
                }
            };
            let slot=self.slots.get(&piece.slot).expect("native slot reserved");
            Some(Pending(Binding{piece,buffer:slot.buffer.clone()}))
        }

        // Reference pieces::gpu_written: a shader write makes the
        // existing DEFAULT placement GPU-authoritative. The registry and
        // its placement index change together, without allocating again.
        pub(crate) fn writer_version(&self,registry:&Registry,address:u64,len:usize)->Option<Version>{
            let piece=self.book.lookup_ref(registry,address,len)?;
            if self.slots[&piece.slot].mapped.is_some(){return None;}
            let version=self.book.live.get(&piece.address)?.version;
            matches!(version.owner,Ownership::Immutable|Ownership::GpuMutable).then_some(version)
        }

        pub(crate) fn declare_writer(&mut self,old:Version,next:Version)->bool{
            if old.object!=next.object || old.span!=next.span || old.lifetime!=next.lifetime ||
                next.owner!=Ownership::GpuMutable{return false;}
            let Some(address)=self.existing_default(old)else{return false;};
            self.book.live.get_mut(&address).expect("live default").version=next;
            true
        }

        pub(crate) fn existing_default(&self,version:Version)->Option<u64>{
            self.book.objects.get(&version.lifetime)?.iter().find_map(|address|{
                let p=self.book.live.get(address)?;
                (p.published && p.version==version && self.slots[&p.piece.slot].mapped.is_none()).then_some(*address)
            })
        }

        pub(crate) fn has_published_lifetime(&self,lifetime:u64)->bool{
            self.book.objects.get(&lifetime).is_some_and(|addresses|addresses.iter().any(|a|
                self.book.live.get(a).is_some_and(|p|p.published)))
        }

        pub(crate) fn exact_cpu_fill_lifetime(&self,version:Version)->bool{
            let Some(addresses)=self.book.objects.get(&version.lifetime)else{return false;};
            let mut published=addresses.iter().filter_map(|a|self.book.live.get(a)).filter(|p|p.published);
            published.next().is_some_and(|p|p.version==version && self.slots[&p.piece.slot].mapped.is_none())
                && published.next().is_none()
        }

        pub(crate) fn prior_default(&self,current:Version)->Option<Version>{
            self.book.objects.get(&current.lifetime)?.iter().find_map(|address|{
                let p=self.book.live.get(address)?;
                (p.published && p.version.lifetime==current.lifetime && p.version.span==current.span
                    && self.slots[&p.piece.slot].mapped.is_none()).then_some(p.version)
            })
        }

        pub(crate) fn needs_staging(&self,len:usize)->bool{
            len>4<<20 || self.staging.as_ref().is_none_or(|s|!s.fits(len))
        }

        /// Publish only once the immutable initial bytes are captured and
        /// queued. Neither recording a consumer nor releasing the title
        /// object may lose that queued producer. The host drains the copy
        /// list before any consumer, retaining both sides through its fence.
        pub(crate) fn queue_piece(&mut self,host:&Host,registry:&Registry,version:Version,
            fresh:Option<crate::host::send::EventStaging>)->Option<u64>{
            if version.owner!=Ownership::Immutable || !registry.current(version){return None;}
            if let Some(address)=self.existing_default(version){return Some(address);}
            let len=version.span.len();
            let total=len.checked_next_multiple_of(256)?;
            let bytes=self.upload_bytes.checked_add(total)?;
            if bytes>crate::semantic_heap::MAX_PENDING{return None;}
            // The caller allocates the upload arena outside the registry.
            // Capture exact source bytes and initialize private CBV padding.
            let source=if total>4<<20{
                fresh?.capture_padded(version.span.start(),len,total).ok().flatten()?
            }else{
                if self.needs_staging(total){self.staging=Some(fresh?);}
                self.staging.as_mut()?.capture_padded(version.span.start(),len,total).ok().flatten()?
            };
            let pending=self.reserve(host,registry,version)?;
            let address=pending.0.piece.address;
            let binding=pending.0;
            if !self.book.publish(registry,&binding.piece){
                self.book.release(binding.piece);
                return None;
            }
            self.book.live.get_mut(&address).expect("new piece").padding_initialized=true;
            self.uploads.push(PieceUpload{binding,source,relative:0});
            self.upload_bytes=bytes;
            Some(address)
        }

        fn capture(&mut self,at:usize,len:usize,fresh:Option<crate::host::send::EventStaging>)->Option<crate::host::send::StagedCapture>{
            if len>4<<20{return fresh?.capture(at,len).ok().flatten();}
            if self.needs_staging(len){self.staging=Some(fresh?);}
            self.staging.as_mut()?.capture(at,len).ok().flatten()
        }

        fn valid_fill(&self,old:Version,next:Version,span:crate::semantic_memory::Span)->Option<u64>{
            let address=self.existing_default(old)?;
            (old.object==next.object && old.span==next.span && old.lifetime==next.lifetime &&
                next.owner==old.owner && matches!(old.owner,Ownership::Immutable|Ownership::GpuMutable) &&
                old.span.contains(span)).then_some(address)
        }

        pub(crate) fn reserve_fill_batch(&mut self,bytes:usize,count:usize)->bool{
            self.upload_bytes.checked_add(bytes).is_some_and(|n|n<=crate::semantic_heap::MAX_PENDING)
                && self.uploads.try_reserve(count).is_ok()
        }

        // Exact fill of a published DEFAULT piece. An old consumer keeps
        // the placement, while the queue preserves the title's event order.
        // Mapped GPU_UPLOAD placements are deliberately excluded.
        pub(crate) fn queue_fill(&mut self,old:Version,next:Version,span:crate::semantic_memory::Span,
            fresh:Option<crate::host::send::EventStaging>)->bool{
            if self.valid_fill(old,next,span).is_none() || !self.reserve_fill_batch(span.len(),1){return false;}
            let Some(source)=self.capture(span.start(),span.len(),fresh)else{return false;};
            self.queue_fill_captured(old,next,span,source)
        }

        // A GPU->CPU handoff already has immutable completed readback
        // bytes. Stage those before landing the CPU destination; do not
        // sample title memory again after releasing the mapping gate.
        pub(crate) fn queue_fill_captured(&mut self,old:Version,next:Version,span:crate::semantic_memory::Span,
            source:crate::host::send::StagedCapture)->bool{
            let Some(address)=self.valid_fill(old,next,span)else{return false;};
            if source.len()!=span.len(){return false;}
            let Some(bytes)=self.upload_bytes.checked_add(span.len()).filter(|&n|n<=crate::semantic_heap::MAX_PENDING)else{return false;};
            let placement=self.book.live.get_mut(&address).expect("live default piece");
            let slot=&self.slots[&placement.piece.slot];
            let binding=Binding::new(&placement.piece,&slot.buffer);
            placement.version=next;
            self.uploads.push(PieceUpload{binding,source,relative:span.start()-old.span.start()});
            self.upload_bytes=bytes;
            true
        }

        pub(crate) fn take_uploads(&mut self)->Vec<PieceUpload>{
            self.upload_bytes=0;
            std::mem::take(&mut self.uploads)
        }

        /// Capture CPU-produced immutable bytes directly in their final
        /// GPU-visible VRAM placement, not via a second staging buffer.
        /// No system-memory fallback here. Caller may retain legacy before
        /// publication. Only exact payload views are supported (no header
        /// or out-of-range padded reads without a separate proof).
        /// # Safety
        /// The title source stays stable through capture/publication; the
        /// fault handler is installed and the Registry version is live.
        pub(crate) unsafe fn make_mapped(&mut self,host:&Host,registry:&Registry,version:Version)->Option<Arc<Piece>> {
            if version.owner!=Ownership::Immutable || !registry.current(version){return None;}
            if let Some(addresses)=self.book.objects.get(&version.lifetime) {
                for address in addresses {
                    let placement=&self.book.live[address];
                    if placement.published && placement.version==version
                        && self.slots[&placement.piece.slot].mapped.is_some() {
                        return Some(placement.piece.clone());
                    }
                }
            }
            units_for(version.span.len())?;
            if !crate::safecopy::on(){return None;}
            self.settle(host);
            let slots=&self.slots;
            let piece=match self.book.reserve_where(registry,version,|s|slots[&s].mapped.is_some() && slots[&s].retiring.is_none()){
                Some(p)=>p,
                None=>{
                    self.add_slot(host,true,version.span.len())?;
                    let slots=&self.slots;
                    self.book.reserve_where(registry,version,|s|slots[&s].mapped.is_some() && slots[&s].retiring.is_none())?
                }
            };
            let data=self.slots[&piece.slot].mapped.expect("mapped slot");
            let offset=(u64::from(piece.first)*UNIT+PAD) as usize;
            let len=version.span.len();
            // The piece has not been published; fault-safe copy includes
            // sfence for WC visibility. No partial data can become visible.
            let copied=data.checked_add(offset).is_some_and(|dst|unsafe{
                crate::safecopy::copy_event(dst as *mut u8,version.span.start() as *const u8,len)
            });
            if !copied || !self.book.publish(registry,&piece) {
                assert!(self.book.release(piece));
                return None;
            }
            Some(piece)
        }

        /// # Safety
        /// The exact immutable range has been initialized by a native
        /// producer queued before all consumers on the host's ordered queue.
        /// The title generation must still be current. Failed publication
        /// must cancel the pending reservation, not expose partial bytes.
        pub(crate) unsafe fn publish(&mut self,registry:&Registry,pending:Pending)->Result<Arc<Piece>,Pending> {
            if !self.book.publish(registry,&pending.0.piece) {return Err(pending);}
            Ok(pending.0.piece)
        }

        pub(crate) fn cancel(&mut self,pending:Pending)->bool {self.book.release(pending.0.piece)}

        /// Direct native GPU address for an exact currently published view.
        /// No upload, refresh, memory scan or GPU readback in this path.
        pub(crate) fn bind(&self,registry:&Registry,list:&HostList,address:u64,len:usize)->Option<u64> {
            let piece=self.book.lookup_ref(registry,address,len)?;
            let offset=piece.offset(address,len)?;
            let slot=self.slots.get(&piece.slot)?;
            let gpu=slot.gpu.checked_add(offset)?;
            // No temporary COM AddRef/Release or Arc clone on a repeated
            // bind; the recording list already owns the exact lease.
            list.keep_piece(piece,&slot.buffer);
            Some(gpu)
        }

        pub(crate) fn release(&mut self,piece:Arc<Piece>)->bool {
            self.book.release(piece)
        }

        pub(crate) fn revoke_lifetime(&mut self,lifetime:u64)->usize {self.book.revoke_lifetime(lifetime)}
        pub(crate) fn holds(&self,address:u64,len:usize)->bool {self.book.holds(address,len)}
        pub(crate) fn overlaps(&self,address:u64,len:usize)->bool {self.book.overlaps(address,len)}
        pub(crate) fn tail(&self,registry:&Registry,address:u64)->Option<View>{
            let piece=self.book.lookup_ref(registry,address,1)?;
            let relative=usize::try_from(address.checked_sub(piece.address)?).ok()?;
            self.view(registry,address,piece.version.span.len().checked_sub(relative)?)
        }
        pub(crate) fn mapped_views(&self,registry:&Registry,wanted:Option<&std::collections::BTreeSet<usize>>)->Vec<View>{
            self.book.live.iter().filter_map(|(&address,p)|{
                if !p.published || self.slots[&p.piece.slot].mapped.is_some() ||
                    wanted.is_some_and(|ids|!ids.contains(&(Arc::as_ptr(&p.piece) as usize))) ||
                    p.piece.mapped.lock().unwrap_or_else(|e|e.into_inner()).is_empty(){return None;}
                self.view(registry,address,p.version.span.len())
            }).collect()
        }

        pub(crate) fn view(&self,registry:&Registry,address:u64,len:usize)->Option<View> {
            let piece=self.book.lookup_ref(registry,address,len)?;
            let offset=piece.offset(address,len)?;
            let slot=self.slots.get(&piece.slot)?;
            let relative=usize::try_from(address.checked_sub(piece.address)?).ok()?;
            Some(View{binding:Binding::new(piece,&slot.buffer),offset,
                gpu:slot.gpu.checked_add(offset)?,system:piece.version.span.start().checked_add(relative)?,
                len,read_only:slot.mapped.is_some(),gpu_owned:self.book.live.get(&piece.address)?.version.owner==Ownership::GpuMutable,
                cpu_current:registry.piece_cpu_readable(self.book.live.get(&piece.address)?.version),
                version:self.book.live.get(&piece.address)?.version,
                cbv_capacity:if self.book.live.get(&piece.address)?.padding_initialized{
                    (u64::from(piece.units)*UNIT-PAD) as usize-relative
                }else{piece.version.span.len()-relative}})
        }

        pub(crate) fn maintain(&mut self,host:&Host) {
            if host.piece_budget_allows(0) {self.settle(host);} else {self.trim(host);}
        }

        // Keep one warm empty slot per class only while there is budget.
        // Slot removal releases the actual COM resource, not just its units.
        fn trim_empty(&mut self,all:bool)->u64 {
            let mut kept=[false;2];
            let remove:Vec<_>=self.book.empty_slots().filter(|s|{
                let slot=&self.slots[s];
                if slot.retiring.is_some(){return true;}
                let class=usize::from(slot.mapped.is_some());
                if !all && !kept[class]{kept[class]=true;false}else{true}
            }).collect();
            let mut bytes=0;
            for slot in remove{
                let oldest=self.book.readers.keys().next().copied();
                if self.slots[&slot].mapped.is_none(){
                    if let Some(epoch)=self.slots[&slot].retiring{
                        if oldest.is_some_and(|r|r<=epoch){continue;}
                    }else if oldest.is_some(){
                        // No live pieces remain. Withdraw the pages now,
                        // but preserve their descriptor and virtual slot
                        // until every older indirect reader has completed.
                        let epoch=self.book.retire_epoch();
                        self.slots.get_mut(&slot).unwrap().retiring=Some(epoch);
                        self.directory_changed();
                        continue;
                    }
                }
                assert!(self.book.remove_empty(slot));
                let old=self.slots.remove(&slot).expect("retired native slot");
                if old.mapped.is_some(){unsafe{old.buffer.Unmap(0,None);}}else{self.directory_changed();}
                bytes+=old.bytes;
                drop(old);
            }
            bytes
        }

        pub(crate) fn settle(&mut self,host:&Host)->usize {
            let n=self.book.settle(host.completed_piece_fence());
            if std::mem::take(&mut self.book.directory_dirty){self.directory_changed();}
            if n!=0 || self.slots.values().any(|s|s.retiring.is_some()) {self.trim_empty(!host.piece_budget_allows(0));}
            n
        }

        // Called from maintenance even when there are no new placements.
        pub(crate) fn trim(&mut self,host:&Host)->u64 {
            self.book.settle(host.completed_piece_fence());
            if std::mem::take(&mut self.book.directory_dirty){self.directory_changed();}
            self.trim_empty(true)
        }
    }

    #[cfg(all(test,feature="diagnostics"))]
    #[test]
    #[ignore="requires explicit WARP adapter; separate process"]
    fn dr15_native_piece_binding_warp_exact() {
        use crate::semantic_memory::Span;
        assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
        let host=crate::host::host().expect("WARP device");
        const N:usize=4096;
        let mut registry=Registry::default();
        let version=registry.allocate(1,Span::new(0x10000,N).unwrap(),true,true).unwrap();
        let mut book=NativeBook::new(1<<36,1).unwrap();
        let pending=book.reserve(host,&registry,version).unwrap();
        let address=pending.0.piece.address;
        let (upload,data)=host.shared_buffer(N as u64).unwrap();
        let expected=(0..N).map(|i|(i%251) as u8).collect::<Vec<_>>();
        unsafe{std::ptr::copy_nonoverlapping(expected.as_ptr(),data,N);}
        let producer=host.new_list().unwrap();
        let (buffer,offset)=pending.destination(&producer);
        producer.keep(&upload);
        unsafe{producer.list.CopyBufferRegion(buffer,offset,&upload,0,N as u64);}
        producer.close();host.execute(&[&producer]);
        let published=unsafe{book.publish(&registry,pending)}.ok().expect("initialized piece");
        assert_eq!(published.address,address);
        let consumer=host.new_list().unwrap();
        let gpu=book.bind(&registry,&consumer,address,N).unwrap();
        assert_eq!(gpu%UNIT,0);
        let entry=book.book.live.get(&address).unwrap();
        let slot=book.slots.get(&entry.piece.slot).unwrap();
        let buffer=&slot.buffer;
        let offset=entry.piece.offset(address,N).unwrap();
        assert_eq!(gpu,slot.gpu+offset);
        let back=host.read_back_buffer(N as u64).unwrap();
        consumer.keep(&back);
        unsafe{consumer.list.CopyBufferRegion(&back,0,buffer,offset,N as u64);}
        // Release before the deferred consumer is submitted: its old
        // placement must not be re-used even after the producer completed.
        assert!(book.release(published.clone()));
        assert!(!book.release(published));
        assert_eq!(book.settle(host),0);
        assert!(book.bind(&registry,&consumer,address,N).is_none());
        consumer.close();host.execute(&[&consumer]);
        unsafe{
            let mut read=std::ptr::null_mut();
            back.Map(0,None,Some(&mut read)).unwrap();
            assert_eq!(std::slice::from_raw_parts(read.cast::<u8>(),N),expected.as_slice());
            back.Unmap(0,None);
        }
        assert_eq!(book.settle(host),0);
        drop(producer);drop(consumer);
        assert_eq!(book.settle(host),1);
        let next=book.reserve(host,&registry,version).unwrap();
        assert_eq!(next.0.piece.address,address);
        assert!(book.cancel(next));
        assert_eq!(book.settle(host),1);
        let remaining=book.slots.values().map(|s|s.bytes).sum::<u64>();
        assert_eq!(remaining,MIN_SLOT);
        assert_eq!(book.trim(host),remaining);
        assert!(book.slots.is_empty());
        assert!(book.book.free.is_empty());
        println!("DR15_NATIVE_PIECE_WARP_EXACT bytes={N}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::semantic_memory::Span;
    const BASE:u64=1<<36;

    fn version(r:&mut Registry,object:usize,at:usize,len:usize)->Version {
        r.allocate(object,Span::new(at,len).unwrap(),true,true).unwrap()
    }

    #[test]
    fn empty_slots_require_coalescing_and_actual_retirement() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,256);
        let mut b=Book::new(BASE,2).unwrap();
        assert!(b.add_buffer(0));assert!(b.add_buffer(1));
        let p=b.reserve(&r,v).unwrap();
        let q=b.reserve(&r,v).unwrap();
        assert!(b.publish(&r,&p));assert!(b.publish(&r,&q));
        assert_eq!(b.empty_slots().collect::<Vec<_>>(),vec![1]);
        assert!(!b.remove_empty(0));
        assert!(b.remove_empty(1));
        assert!(p.submitted(5));
        assert!(b.release(p));assert!(b.release(q));
        assert_eq!(b.settle(4),1);
        assert!(!b.remove_empty(0));
        let (free,largest)=b.fragmentation(0).unwrap();
        assert_eq!(free,largest);
        assert!(free<u64::from(UNITS)*UNIT);
        assert_eq!(b.settle(5),1);
        assert!(b.remove_empty(0));
        assert_eq!(b.next_slot(),Some(0));
    }

    #[test]
    fn small_slots_keep_virtual_stride_and_report_fragmentation() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,256);
        let mut b=Book::new(BASE,2).unwrap();
        assert_eq!(slot_bytes(4096),Some(MIN_SLOT));
        assert_eq!(slot_bytes(20<<20),Some(32<<20));
        assert_eq!(slot_bytes(usize::MAX),None);
        assert!(b.add_buffer_sized(0,MIN_SLOT));
        assert!(b.add_buffer_sized(1,32<<20));
        let p=b.reserve_where(&r,v,|s|s==0).unwrap();
        let q=b.reserve_where(&r,v,|s|s==0).unwrap();
        let z=b.reserve_where(&r,v,|s|s==1).unwrap();
        assert_eq!(z.address,BASE+LARGE+PAD);
        assert!(b.release(p));assert_eq!(b.settle(0),1);
        let (free,largest)=b.fragmentation(0).unwrap();
        assert!(largest<free);
        assert!(b.release(q));assert_eq!(b.settle(0),1);
        assert!(b.remove_empty(0));
        assert!(b.release(z));assert_eq!(b.settle(0),1);
        assert!(b.remove_empty(1));
    }

    #[test]
    fn distinct_placement_classes_never_share_a_slot() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,256);
        let mut b=Book::new(BASE,2).unwrap();
        assert!(b.add_buffer(0));assert!(b.add_buffer(1));
        let p=b.reserve_where(&r,v,|s|s==1).unwrap();
        let q=b.reserve_where(&r,v,|s|s==0).unwrap();
        assert_eq!((p.slot,q.slot),(1,0));
        assert!(b.reserve_where(&r,v,|_|false).is_none());
        assert!(b.release(p));assert!(b.release(q));
        assert_eq!(b.settle(0),2);
    }

    #[test]
    fn slot_addresses_need_cbv_alignment_not_large_buffer_alignment() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,256);
        let mut b=Book::new(BASE+65536,1).unwrap();
        assert!(b.add_buffer(0));
        assert_eq!(b.reserve(&r,v).unwrap().address,BASE+65536+PAD);
        assert!(Book::new(BASE+1,1).is_none());
    }

    #[test]
    fn reference_first_fit_and_join() {
        let mut free=BTreeMap::from([(0,100)]);
        assert_eq!(take_units(&mut free,10),Some(0));
        assert_eq!(take_units(&mut free,20),Some(10));
        assert_eq!(take_units(&mut free,71),None);
        give(&mut free,0,10);
        assert_eq!(take_units(&mut free,5),Some(0));
        give(&mut free,0,5);
        give(&mut free,10,20);
        assert_eq!(free,BTreeMap::from([(0,100)]));
        assert_eq!(units_for(256),Some(2));
        assert_eq!(units_for(257),Some(3));
        assert_eq!(units_for(usize::MAX),None);
    }

    #[test]
    fn no_reuse_under_deferred_recording_or_unfinished_fence() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,(UNITS as usize)*UNIT as usize-PAD as usize);
        let mut b=Book::new(BASE,1).unwrap();
        assert_eq!(b.next_slot(),Some(0));
        assert!(b.add_buffer(0));
        assert!(!b.add_buffer(0));
        let p=b.reserve(&r,v).unwrap();
        assert_eq!(p.address,BASE+PAD);
        assert!(b.lookup(&r,p.address,1).is_none());
        assert!(b.publish(&r,&p));
        let deferred=b.lookup(&r,p.address,1).unwrap();
        assert!(b.release(p));
        assert_eq!(b.settle(100),0);
        assert!(b.reserve(&r,v).is_none());
        assert!(deferred.submitted(101));
        drop(deferred);
        assert_eq!(b.settle(100),0);
        assert_eq!(b.settle(u64::MAX),0);
        assert_eq!(b.settle(101),1);
        assert_eq!(b.reserve(&r,v).unwrap().address,BASE+PAD);
    }

    #[test]
    fn foreign_released_and_unpublished_leases_are_not_bindable() {
        let mut r=Registry::default();
        let v=version(&mut r,1,0x10000,1024);
        let mut a=Book::new(BASE,1).unwrap();assert!(a.add_buffer(0));
        let mut b=Book::new(BASE,1).unwrap();assert!(b.add_buffer(0));
        let p=a.reserve(&r,v).unwrap();
        let q=b.reserve(&r,v).unwrap();
        assert_eq!(p.address,q.address);
        assert!(!b.publish(&r,&p));
        assert!(!b.release(p.clone()));
        assert!(b.publish(&r,&q));
        assert!(a.release(p.clone()));
        assert!(!a.publish(&r,&p));
        assert!(!a.release(p.clone()));
        assert_eq!(a.settle(0),0);
        drop(p);
        assert_eq!(a.settle(0),1);
        assert!(b.release(q));
        assert_eq!(b.settle(0),1);
    }

    #[test]
    fn object_revocation_is_exact_and_preserves_old_consumer_leases() {
        let mut r=Registry::default();
        let a=version(&mut r,1,0x10000,256);
        let z=version(&mut r,2,0x20000,256);
        let mut b=Book::new(BASE,1).unwrap();assert!(b.add_buffer(0));
        let p=b.reserve(&r,a).unwrap();let q=b.reserve(&r,a).unwrap();let other=b.reserve(&r,z).unwrap();
        assert!(b.publish(&r,&p));assert!(b.publish(&r,&q));assert!(b.publish(&r,&other));
        assert!(p.submitted(5));let address=p.address;
        assert_eq!(b.revoke_lifetime(a.lifetime),2);assert_eq!(b.revoke_lifetime(a.lifetime),0);
        assert!(b.lookup(&r,address,1).is_none());assert!(b.lookup(&r,other.address,1).is_some());
        assert!(b.holds(address,1));assert_eq!(b.settle(5),0);
        drop(p);drop(q);assert_eq!(b.settle(4),1);assert_eq!(b.settle(5),1);
        assert!(b.release(other));assert_eq!(b.settle(5),1);
    }

    #[test]
    fn stale_generation_and_alias_cannot_bind() {
        let mut r=Registry::default();
        let old=version(&mut r,1,0x10000,1024);
        let mut b=Book::new(BASE,1).unwrap();assert!(b.add_buffer(0));
        let p=b.reserve(&r,old).unwrap();
        assert!(b.publish(&r,&p));
        assert_eq!(p.offset(p.address+16,16),Some(PAD+16));
        assert!(p.offset(p.address-1,1).is_none());
        assert!(p.offset(p.address+1023,2).is_none());
        let _alias=version(&mut r,2,0x10200,512);
        assert!(!r.current(old));
        assert!(b.lookup(&r,p.address,1).is_none());
        assert!(b.reserve(&r,old).is_none());
        assert!(b.release(p));
        assert_eq!(b.settle(0),1);
    }
}

#[cfg(test)]
#[test]
fn indirect_reader_epochs_protect_reuse_through_the_actual_fence(){
    use crate::semantic_memory::Span;
    let mut registry=Registry::default();
    let version=registry.allocate(1,Span::new(0x10000,4096).unwrap(),true,true).unwrap();
    let mut book=Book::new(1<<36,1).unwrap();assert!(book.add_buffer(0));
    let a=book.reserve(&registry,version).unwrap();let address=a.address;
    assert!(book.publish(&registry,&a));
    let older=book.directory_reader();let same=book.directory_reader();
    assert!(Arc::ptr_eq(&older,&same));drop(same);
    assert!(older.submitted(9));
    assert!(book.release(a));
    let newer=book.directory_reader();
    assert!(!Arc::ptr_eq(&older,&newer));
    assert_eq!(book.settle(9),0,"an unreset recorded indirect list still owns its reader");
    drop(older);
    assert_eq!(book.settle(8),0,"dropping the list cannot bypass its fence");
    assert_eq!(book.settle(9),1,"a newer reader need not block an older retirement");
    let next=book.reserve(&registry,version).unwrap();assert_eq!(next.address,address);
    assert!(book.release(next));assert_eq!(book.settle(9),0);
    drop(newer);assert_eq!(book.settle(9),1);
    assert!(Book::new(1<<37,1).is_none());
}


// Packed pieces can share a page. Claims are reference counted, and an
// address cannot inherit write permissions after its final reader lands.
#[cfg(test)]
#[test]
fn dr15_directory_claims_follow_retirement(){
    use crate::semantic_memory::Span;
    let mut registry=Registry::default();
    let mut book=Book::new(1<<36,1).unwrap();
    assert!(book.add_buffer(0));
    let va=registry.allocate(1,Span::new(0x10000,4096).unwrap(),true,true).unwrap();
    let vb=registry.allocate(2,Span::new(0x20000,4096).unwrap(),true,true).unwrap();
    let a=book.reserve(&registry,va).unwrap();
    let b=book.reserve(&registry,vb).unwrap();
    assert!(book.publish(&registry,&a) && book.publish(&registry,&b));
    let page=a.address/DIRECTORY_PAGE;
    assert_eq!(b.address/DIRECTORY_PAGE,page);
    assert!(book.mark_directory_writer(a.address,4095).is_none());
    book.mark_directory_writer(a.address,4096).unwrap();
    assert!(std::mem::take(&mut book.directory_dirty));
    book.mark_directory_writer(a.address+128,4096-128).unwrap();
    assert!(!book.directory_dirty);
    assert_eq!(book.directory_claims.get(&page),Some(&1));
    book.mark_directory_writer(b.address,4096).unwrap();
    assert_eq!(book.directory_claims.get(&page),Some(&2));
    assert!(!book.directory_dirty);
    let reader=book.directory_reader();
    assert!(reader.submitted(10));
    let old=a.address;
    assert!(book.release(a));
    assert_eq!(book.settle(10),0);
    drop(reader);
    assert_eq!(book.settle(9),0);
    assert_eq!(book.settle(10),1);
    assert_eq!(book.directory_claims.get(&page),Some(&1));
    assert!(!book.directory_dirty);
    assert!(book.release(b));
    assert_eq!(book.settle(10),1);
    assert!(book.directory_claims.is_empty());
    assert!(std::mem::take(&mut book.directory_dirty));
    let replacement=book.reserve(&registry,va).unwrap();
    assert_eq!(replacement.address,old);
    assert!(book.publish(&registry,&replacement));
    assert!(book.directory_claims.is_empty());
}
