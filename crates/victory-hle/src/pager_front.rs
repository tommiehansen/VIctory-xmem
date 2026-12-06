// SPDX-License-Identifier: GPL-3.0-or-later
//! Title pager frontend adapted from Mandy #152 / Larp AMD.
//! The complete Pager/Pieces hook transaction must supply the original
//! init/span trampolines and exact Pieces release before activating this.
//! Do not independently install these four hooks.
use std::sync::{OnceLock,atomic::{AtomicUsize,Ordering}};
use victory_gpu::semantic_pager::title::{Pager,Title};
use victory_loader::semantic_pager as table;

static CONFIG:OnceLock<Config>=OnceLock::new();
static PAGER:OnceLock<Option<Pager>>=OnceLock::new();
pub static INIT:AtomicUsize=AtomicUsize::new(0);
pub static SPAN:AtomicUsize=AtomicUsize::new(0);
struct Config {
    base:usize,
    open_pieces:fn(usize)->bool,
    release_pieces:fn(usize,usize),
    holds_piece:fn(u64,usize)->bool,
}

/// # Safety
/// Full image hash and all table sites/calls validated, no title threads.
/// Called only as part of the complete hook transaction after preflight.
/// The Pieces opener must reserve its complete address space or fail.
pub unsafe fn prepare(base:usize,open_pieces:fn(usize)->bool,
    release_pieces:fn(usize,usize),holds_piece:fn(u64,usize)->bool)->bool {
    CONFIG.set(Config{base,open_pieces,release_pieces,holds_piece}).is_ok()
}

// Reserve virtual addresses, not physical VRAM. Slots commit on demand.
fn reserve_piece_aperture(size:usize)->bool {
    const SLOT:usize=256<<20;
    let Some(rounded)=size.checked_add(SLOT-1).map(|n|n/SLOT*SLOT) else{return false;};
    let Ok(slots)=u32::try_from(rounded/SLOT) else{return false;};
    if slots==0{return false;}
    let base=crate::modules::xmem::XMemVirtualAlloc(std::ptr::null_mut(),rounded,0x2000,0x21,4) as usize;
    if base==0{return false;}
    if unsafe{victory_gpu::semantic_observer::open_pieces(base as u64,slots)}{return true;}
    crate::modules::xmem::title_virtual_free(base as *mut _,0,0x8000);
    false
}

/// # Safety
/// Same preflight and unified transaction requirements as prepare.
/// Does not install or activate any title hooks.
pub unsafe fn prepare_native(base:usize)->bool {
    unsafe{prepare(base,reserve_piece_aperture,victory_gpu::semantic_observer::release_piece_memory,
        victory_gpu::semantic_observer::holds_piece)}
}

/// Start destination tracking before title execution, not after first read.
/// The caller has committed all 26 rewrites and shared handlers.
pub unsafe fn activate_storage_tracking(){crate::stream_dest::track();}

pub extern "system" fn pager_init(window_size:u64,pool_size:u64)->u64 {
    let original:extern "system" fn(u64,u64)->u64=unsafe{std::mem::transmute(INIT.load(Ordering::Acquire))};
    let done=original(window_size,pool_size);
    if done==0{return done;}
    let c=CONFIG.get().expect("pager configured before title");
    PAGER.get_or_init(||{
        let p=table::PAGER;
        let size=unsafe{((c.base+p.window_size) as *const u64).read_volatile()};
        let size=usize::try_from(if size==0{window_size}else{size}).ok()?;
        if size==0 || !size.is_multiple_of(65536){return None;}
        let base=crate::modules::xmem::XMemVirtualAlloc(std::ptr::null_mut(),size,0x2000,0x21,4) as usize;
        if base==0{return None;}
        let t=Title{lock:c.base+p.lock,lock_fn:c.base+p.lock_fn,unlock_fn:c.base+p.unlock_fn,
            used:c.base+p.used,budget:c.base+p.budget,starved:c.base+p.starved,peak:c.base+p.peak};
        let pager=unsafe{Pager::new(t,base,size,crate::stream_dest::in_flight,c.release_pieces)};
        if pager.is_none() || !(c.open_pieces)(size) {
            // Nothing has been handed out. Refuse initialization rather
            // than switching between incompatible allocator layouts.
            crate::modules::xmem::title_virtual_free(base as *mut _,0,0x8000);
            return None;
        }
        pager
    });
    if PAGER.get().is_some_and(Option::is_some){done}else{0}
}
/// Exact current pager provenance and no outstanding storage writer.
/// Lock order is pager -> destination index -> semantic registry.
/// No separate ownership registry or CPU discovery pass.
pub(crate) fn with_streamed<T>(at:usize,len:usize,f:impl FnOnce()->T)->Option<T>{
    PAGER.get()?.as_ref()?.with_live(at,len,||crate::stream_dest::with_clear(at,len,f)).flatten()
}

pub extern "system" fn alloc_map(_commands:usize,map:*mut u8)->u64 {
    u64::from(PAGER.get().and_then(Option::as_ref).is_some_and(|p|unsafe{p.alloc(map)}))
}
pub extern "system" fn free_map(_commands:usize,map:*mut u8) {
    let p=PAGER.get().and_then(Option::as_ref).expect("no native map before pager initialization");
    unsafe{p.free(map);}
}
pub extern "system" fn span_encode(address:u64,size:u64)->u64 {
    let len=usize::try_from(size).unwrap_or(0);
    if PAGER.get().and_then(Option::as_ref).is_some_and(|p|p.contains(address as usize,len))
        || CONFIG.get().is_some_and(|c|(c.holds_piece)(address,len)) {return 0;}
    let original:extern "system" fn(u64,u64)->u64=unsafe{std::mem::transmute(SPAN.load(Ordering::Acquire))};
    original(address,size)
}
