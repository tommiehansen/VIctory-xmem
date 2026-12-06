// SPDX-License-Identifier: GPL-3.0-or-later
//! Title pager frontend ported from iceboerg00/larp-amd 52b27468.
//! The reference replaces the physical page pool with a single arena.
//! Do not install independently of Pieces and the readback destination hook.
use std::sync::{OnceLock,atomic::AtomicUsize};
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
}

/// # Safety
/// Full image hash and all table sites/calls validated, no title threads.
/// Called only as part of the complete hook transaction after preflight.
/// The Pieces opener must reserve its complete address space or fail.
pub unsafe fn prepare(base:usize,open_pieces:fn(usize)->bool,
    release_pieces:fn(usize,usize))->bool {
    CONFIG.set(Config{base,open_pieces,release_pieces}).is_ok()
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
    unsafe{prepare(base,reserve_piece_aperture,victory_gpu::semantic_observer::release_piece_memory)}
}

/// Start destination tracking before title execution, not after first read.
/// The caller has committed the complete 53-site transaction and shared handlers.
pub unsafe fn activate_storage_tracking(){crate::stream_dest::track();}

// Use the prereserved window size when the title already selected one.
// Reject invalid host extents before reserving either virtual aperture.
fn arena_size(window_size:u64,pre:u64,pre_size:u64)->Option<usize>{
    let size=usize::try_from(if pre!=0 && pre_size!=0{pre_size}else{window_size}).ok()?;
    (size!=0 && size.is_multiple_of(65536) && u32::try_from(size/65536).is_ok()).then_some(size)
}

pub extern "system" fn pager_init(window_size:u64,_pool_size:u64)->u64 {
    let c=CONFIG.get().expect("pager configured before title");
    let p=table::PAGER;
    let read=|rva:usize|unsafe{((c.base+rva) as *const u64).read_volatile()};
    if read(p.window_a)!=0{return 0;}
    let Some(size)=arena_size(window_size,read(p.prereserved),read(p.prereserved_size)) else{return 0;};
    // Unlike the historical reference, do not call the title's init:
    // it creates the physical page pool, dual views and redundant queue.
    let mut published=0;
    PAGER.get_or_init(||{
        let base=crate::modules::xmem::XMemVirtualAlloc(std::ptr::null_mut(),size,0x2000,0x21,4) as usize;
        if base==0{return None;}
        let t=Title{lock:c.base+p.lock,lock_fn:c.base+p.lock_fn,unlock_fn:c.base+p.unlock_fn,
            used:c.base+p.used,budget:c.base+p.budget,starved:c.base+p.starved,peak:c.base+p.peak};
        let pager=unsafe{Pager::new(t,base,size,crate::stream_dest::in_flight,c.release_pieces)};
        if pager.is_none() || !(c.open_pieces)(size) {
            // Neither window has been published; no title map can exist.
            crate::modules::xmem::title_virtual_free(base as *mut _,0,0x8000);
            return None;
        }
        published=base;
        pager
    });
    if published==0{return 0;}
    // Publish only after both reservations and the allocator are live.
    // The title reads these globals after init returns.
    unsafe{
        ((c.base+p.window_size) as *mut u64).write_volatile(size as u64);
        ((c.base+p.window_b) as *mut u64).write_volatile(published as u64);
        ((c.base+p.window_a) as *mut u64).write_volatile(published as u64);
    }
    1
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
// The replacement pager has no pool-page list. Storage must always use
// the request's virtual destination, as in the current reference.
pub extern "system" fn span_encode(_address:u64,_size:u64)->u64 {0}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn arena_size_matches_title_prereservation(){
        assert_eq!(arena_size(65536,0,131072),Some(65536));
        assert_eq!(arena_size(65536,0x10000,131072),Some(131072));
        assert_eq!(arena_size(65536,0x10000,0),Some(65536));
        assert_eq!(arena_size(0,0,0),None);
        assert_eq!(arena_size(65537,0,0),None);
    }
}
