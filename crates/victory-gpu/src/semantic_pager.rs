// SPDX-License-Identifier: GPL-3.0-or-later
//! Streamed pager allocation core, ported from BoyfriendOfMandy/victory-linux-nvidia
//! #152 (merge 2daa3ef8fee038e7b8b0b33b8799591bdc3edff5, main 0ae1217e),
//! itself adapted from iceboerg00/larp-amd. Keep the existing buddy and indexed
//! slot mechanisms; the XMEM front end must supply title counters, memory
//! lifecycle and storage-read exclusion through the original interfaces.
//! Not wired to title hooks until pager/pieces lifetime and alias contracts
//! are qualified together. No second resource ownership registry is introduced.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
#[cfg(test)]
use std::sync::Mutex;

/// The pager's page and a small page's slot.
pub const PAGE: usize = 64 << 10;
const SLOT: usize = 4 << 10;
/// The smallest chunk that gets a block of its own (the title's
/// `xmem_pager_alloc_resource_map`: a chunk of 0 to 61441 bytes gets slots).
const BIG: u64 = 61442;
/// Orders of the buddy allocator: blocks of 1 to 2^MAX_ORDER pages.
const MAX_ORDER: usize = 20;

/// The title's counters, as the allocator reads and writes them under the
/// title's lock (a stand-in in the tests).
pub(crate) trait Counters {
    fn used(&self) -> u64;
    fn set_used(&self, v: u64);
    fn budget(&self) -> u64;
    /// `g_mem_stream_starved` set.
    fn starve(&self);
    /// The peak raised to the used count, if it is above.
    fn peak(&self);
}

/// The system under the arena (a stand-in in the tests).
pub(crate) trait System: Send {
    /// Commits `[at, at + len)` of the reservation; false if the host
    /// refused.
    fn commit(&mut self, at: usize, len: usize) -> bool;
    /// Gives the committed pages `[at, at + len)` back; false if the host
    /// refused.
    fn decommit(&mut self, at: usize, len: usize) -> bool;
    /// Whether a storage read not finished still writes `[at, at + len)`.
    fn written(&self, at: usize, len: usize) -> bool;
    /// The memory `[at, at + len)` was handed out and is given back now
    /// (what lies in it of the layer's ends: the pieces of buffers there).
    fn given_back(&mut self, at: usize, len: usize);
}

// Title ABI adapter from Mandy #152. The entire group must be
// preflighted before the title starts; lock order: title -> pager ->
// exact release callbacks. Never fall back after native maps escape.
#[cfg(windows)]
pub mod title {
    use super::*;
    use std::sync::Mutex;
pub struct Title {
    /// `g_xmem_pager_lock` and the title's functions that take and give it
    /// (`fn(&lock)`).
    pub lock: usize,
    pub lock_fn: usize,
    pub unlock_fn: usize,
    /// `g_mem_stream_pool_used`, `g_mem_stream_pool_budget` (eight bytes
    /// each), `g_mem_stream_starved` (a byte), the used count's peak (eight
    /// bytes).
    pub used: usize,
    pub budget: usize,
    pub starved: usize,
    pub peak: usize,
}


struct Locked<'a>(&'a Title);

impl<'a> Locked<'a> {
    fn take(t:&'a Title) -> Self {
        // SAFETY: the title's lock function on its lock, as its pager calls it.
        let lock: extern "system" fn(usize) = unsafe { std::mem::transmute(t.lock_fn) };
        lock(t.lock);
        Locked(t)
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        // SAFETY: as above.
        let unlock: extern "system" fn(usize) = unsafe { std::mem::transmute(self.0.unlock_fn) };
        unlock(self.0.lock);
    }
}

impl Counters for Locked<'_> {
    fn used(&self) -> u64 {
        // SAFETY: the title's counter, eight bytes in its image; written
        // under the lock this holds.
        unsafe { (self.0.used as *const u64).read_volatile() }
    }
    fn set_used(&self, v: u64) {
        // SAFETY: as above.
        unsafe { (self.0.used as *mut u64).write_volatile(v) }
    }
    fn budget(&self) -> u64 {
        // SAFETY: as above.
        unsafe { (self.0.budget as *const u64).read_volatile() }
    }
    fn starve(&self) {
        // SAFETY: the title's flag, a byte in its image.
        unsafe { (self.0.starved as *mut u8).write_volatile(1) }
    }
    fn peak(&self) {
        let used = self.used();
        // SAFETY: the title's peak, eight bytes in its image.
        unsafe {
            let peak = self.0.peak as *mut u64;
            if peak.read_volatile() < used {
                peak.write_volatile(used);
            }
        }
    }
}


    pub struct Pager {
        title:Title,
        base:usize,
        len:usize,
        state:Mutex<State>,
    }

    impl Pager {
        /// # Safety
        /// Title offsets/functions are validated against the pinned image.
        /// The range is exclusively reserved for the pager for its lifetime.
        /// Both callbacks obey title->pager lock order and cannot reenter.
        pub unsafe fn new(title:Title,base:usize,len:usize,
            in_flight:fn(usize,usize)->bool,release_pieces:fn(usize,usize))->Option<Self> {
            if base==0 || len==0 || !base.is_multiple_of(PAGE) || !len.is_multiple_of(PAGE)
                || base.checked_add(len).is_none() {return None;}
            let pages=u32::try_from(len/PAGE).ok()?;
            Some(Self{title,base,len,state:Mutex::new(State::new(base,pages,
                Box::new(NativeSystem{in_flight,release_pieces})))})
        }
        pub fn contains(&self,at:usize,len:usize)->bool {
            len!=0 && at>=self.base && at.checked_add(len).is_some_and(|end|end<=self.base+self.len)
        }
        /// A live allocator range, not just an address within its reservation.
        /// Hold the existing pager lock until the caller captured its bytes;
        /// a free/reuse cannot intervene in that interval.
        pub fn with_live<T>(&self,at:usize,len:usize,f:impl FnOnce()->T)->Option<T>{
            let state=self.state.lock().unwrap_or_else(|e|e.into_inner());
            state.live_range(at,len).then(f)
        }
        /// # Safety
        /// Exact live title map ABI, including every chunk in the header.
        pub unsafe fn alloc(&self,map:*mut u8)->bool {
            if map.is_null(){return false;}
            let t=Locked::take(&self.title);
            let mut state=self.state.lock().unwrap_or_else(|e|e.into_inner());
            unsafe{alloc_map_in(&mut state,&t,map)}
        }
        /// # Safety
        /// Map is a live hand-out from this pager; original title lock not held.
        pub unsafe fn free(&self,map:*mut u8) {
            assert!(!map.is_null(),"null pager release");
            let t=Locked::take(&self.title);
            let mut state=self.state.lock().unwrap_or_else(|e|e.into_inner());
            unsafe{free_map_in(&mut state,&t,map);}
        }
    }
}

// Native System adapter from Mandy #152, using the existing XMEM watch,
// texture-readback and generation lifecycle. The frontend supplies exact
// DirectStorage and Pieces callbacks; do not activate without both.
#[cfg(windows)]
pub(crate) struct NativeSystem {
    pub(crate) in_flight: fn(usize,usize)->bool,
    pub(crate) release_pieces: fn(usize,usize),
}

#[cfg(windows)]
impl System for NativeSystem {
    fn commit(&mut self,at:usize,len:usize)->bool {
        use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,PAGE_READWRITE};
        let started=std::time::Instant::now();
        // SAFETY: allocator owns this exact subrange of its reservation.
        let done=unsafe{VirtualAlloc(at as *const _,len,MEM_COMMIT,PAGE_READWRITE)};
        add(SYSTEM_NS,started.elapsed().as_nanos() as u64);
        if done as usize!=at {return false;}
        crate::watch::title_memory_allocated(at,len);
        true
    }

    fn decommit(&mut self,at:usize,len:usize)->bool {
        use windows_sys::Win32::System::Memory::{VirtualFree,MEM_DECOMMIT};
        // The core calls this only after checking in-flight storage writes.
        // Invalidate before unmapping; on failure the core quarantines pages.
        crate::texback::remapped(at,len);
        crate::watch::title_memory_freed(at,len);
        let started=std::time::Instant::now();
        let done=unsafe{VirtualFree(at as *mut _,len,MEM_DECOMMIT)}!=0;
        add(SYSTEM_NS,started.elapsed().as_nanos() as u64);
        done
    }

    fn written(&self,at:usize,len:usize)->bool {
        add(IN_FLIGHT_ASKS,1);
        (self.in_flight)(at,len)
    }

    fn given_back(&mut self,at:usize,len:usize) {
        // A sub-page release does not necessarily decommit its parent page.
        // Revoke old GPU placements and exact generation/readback identity
        // now, not only in decommit.
        (self.release_pieces)(at,len);
        crate::semantic_observer::invalidated(at,len);
        crate::texback::remapped(at,len);
    }
}

/// What a block was handed out for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// A resource map's virtual chunk: the processor's.
    Cpu,
    /// A physical chunk: the card's.
    Gpu,
}

#[derive(Clone, Copy, Debug)]
struct Block {
    order: u8,
    kind: Kind,
    /// Its first pages that are committed: its chunk's.
    committed: u32,
}

/// A small page: whether it holds the card's chunks, and which of its 16
/// slots are handed out.
#[derive(Clone, Copy, Debug)]
struct Small {
    gpu: bool,
    used: u16,
    // One bit at the start of each live hand-out, even when two
    // allocations touch. A native Piece may not cross that boundary.
    starts: u16,
    // Released slots still written by an outstanding storage read.
    resting: u16,
}

/// The longest run of free slots in a small page's bitmap: its start and
/// length.
fn longest_free(used: u16) -> (u32, u32) {
    let (mut best, mut at, mut run) = ((0, 0), 0, 0);
    for slot in 0..16 {
        if used >> slot & 1 == 0 {
            if run == 0 {
                at = slot;
            }
            run += 1;
            if run > best.1 {
                best = (at, run);
            }
        } else {
            run = 0;
        }
    }
    best
}

/// The first run of `n` free slots (1 to 16) in a small page's bitmap.
fn first_fit(used: u16, n: u32) -> Option<u32> {
    let mask = ((1u32 << n) - 1) as u16;
    (0..=16 - n).find(|&slot| used & (mask << slot) == 0)
}

/// The buddy allocator over the arena's pages: free blocks by order, each
/// at a page aligned to its size.
struct Buddy {
    free: Vec<BTreeSet<u32>>,
}

impl Buddy {
    fn new(pages: u32) -> Buddy {
        let mut free = vec![BTreeSet::new(); MAX_ORDER + 1];
        let mut at = 0u32;
        while at < pages {
            let order = (0..=MAX_ORDER as u32)
                .rev()
                .find(|&k| at.is_multiple_of(1 << k) && at as u64 + (1u64 << k) <= pages as u64)
                .unwrap_or(0);
            free[order as usize].insert(at);
            at += 1 << order;
        }
        Buddy { free }
    }

    /// A block of 2^`order` pages: the lowest free one that fits.
    fn take(&mut self, order: usize) -> Option<u32> {
        let (mut k, at) =
            (order..=MAX_ORDER).filter_map(|k| Some((k, *self.free[k].first()?))).min_by_key(|&(_, at)| at)?;
        self.free[k].remove(&at);
        while k > order {
            k -= 1;
            self.free[k].insert(at + (1 << k));
        }
        Some(at)
    }

    fn give(&mut self, mut at: u32, mut order: usize) {
        while order < MAX_ORDER {
            let buddy = at ^ (1 << order);
            if !self.free[order].remove(&buddy) {
                break;
            }
            at = at.min(buddy);
            order += 1;
        }
        self.free[order].insert(at);
    }

    /// The free pages, by the blocks that hold them.
    #[cfg(test)]
    fn free_pages(&self) -> u64 {
        self.free.iter().enumerate().map(|(k, set)| set.len() as u64 * (1 << k)).sum()
    }
}

/// The order of the block for `bytes`: the power of two of pages that holds
/// them.
fn order_for(bytes: u64) -> usize {
    let pages = bytes.div_ceil(PAGE as u64).max(1);
    pages.next_power_of_two().trailing_zeros() as usize
}

fn round64k(bytes: u64) -> u64 {
    bytes.wrapping_add(0xFFFF) & !0xFFFF
}

/// The slots of a small chunk of `size` bytes; a chunk of no bytes takes
/// one, so that its address is its own.
fn slots_for(size: u64) -> u32 {
    (size.wrapping_add(4095) >> 12).clamp(1, 16) as u32
}

pub(crate) struct State {
    base: usize,
    pages: u32,
    buddy: Buddy,
    /// Live blocks by first page.
    blocks: BTreeMap<u32, Block>,
    /// Small pages by page, and per class (processor 0, card 1) and longest
    /// free run (1 to 16) the pages that have it.
    small: BTreeMap<u32, Small>,
    runs: [[BTreeSet<u32>; 17]; 2],
    /// Blocks given back while a storage read still wrote them (first
    /// page, order and committed pages): free again once it does not
    /// ([`State::settle`]).
    resting: Vec<(u32, usize, u32)>,
    resting_small: BTreeSet<u32>,
    /// What is handed out, by the allocator's own count: blocks of chunks
    /// (their chunks' bytes rounded to 64 KiB), small pages (64 KiB each).
    counted: u64,
    /// Bytes of the arena committed now.
    committed: u64,
    sys: Box<dyn System>,
}

impl State {
    pub(crate) fn new(base: usize, pages: u32, sys: Box<dyn System>) -> State {
        State {
            base,
            pages,
            buddy: Buddy::new(pages),
            blocks: BTreeMap::new(),
            small: BTreeMap::new(),
            runs: std::array::from_fn(|_| std::array::from_fn(|_| BTreeSet::new())),
            resting: Vec::new(),
            resting_small: BTreeSet::new(),
            counted: 0,
            committed: 0,
            sys,
        }
    }

    fn address(&self, page: u32) -> usize {
        self.base + page as usize * PAGE
    }

    /// The arena page of `address`, if it lies in the arena.
    fn page_of(&self, address: usize) -> Option<u32> {
        let off = address.checked_sub(self.base)?;
        let page = u32::try_from(off / PAGE).ok()?;
        (page < self.pages).then_some(page)
    }

    // Larp checks the arena; VIctory additionally requires a live committed
    // allocation and excludes resting storage destinations. The pager is
    // the authority here, so no duplicate live-range registry is needed.
    fn live_range(&self,at:usize,len:usize)->bool{
        let Some(end)=at.checked_add(len)else{return false;};
        let Some(page)=self.page_of(at)else{return false;};
        if len==0 || end>self.base+self.pages as usize*PAGE{return false;}
        if let Some((&first,block))=self.blocks.range(..=page).next_back(){
            let limit=self.address(first)+block.committed as usize*PAGE;
            if end<=limit{return true;}
        }
        let Some(small)=self.small.get(&page)else{return false;};
        let base=self.address(page);
        if end>base+PAGE{return false;}
        let from=(at-base)/SLOT;let to=(end-base).div_ceil(SLOT);
        let mask=(((1u32<<(to-from))-1)<<from) as u16;
        // A subview of one allocation is valid; a span crossing the
        // next allocation's first slot is not, even if both are live.
        let interior=mask & !(1u16<<from);
        small.used&mask==mask && small.resting&mask==0 && small.starts&interior==0
    }

    /// Whether a storage read still writes the block of 2^`order` pages at
    /// `page`.
    fn written(&self, page: u32, order: usize) -> bool {
        self.sys.written(self.address(page), PAGE << order)
    }

    /// A block nothing holds any more, its first `committed` pages
    /// committed, goes back to the free ones and its pages to the system,
    /// unless a storage read still writes it: then it rests as it is.
    fn give(&mut self, page: u32, order: usize, committed: u32) {
        if self.written(page, order) {
            self.resting.push((page, order, committed));
            add(RESTED, 1);
        } else if self.decommit(page, committed) {
            self.buddy.give(page, order);
        } else {
            self.resting.push((page, order, committed));
        }
    }

    /// The resting blocks whose reads are done go back to the free ones.
    fn settle(&mut self) {
        if self.resting.is_empty() {
            return;
        }
        for (page, order, committed) in std::mem::take(&mut self.resting) {
            if self.written(page, order) || !self.decommit(page, committed) {
                self.resting.push((page, order, committed));
            } else {
                self.buddy.give(page, order);
            }
        }
    }

    /// Commits `pages` pages from `page`, which a hand-out takes from the
    /// free ones (none of them committed); false if the host refused.
    fn commit(&mut self, page: u32, pages: u32) -> bool {
        let (at, len) = (self.address(page), pages as usize * PAGE);
        if !self.sys.commit(at, len) {
            add(REFUSED_SYSTEM, 1);
            return false;
        }
        add(COMMITS, 1);
        add(COMMITTED_BYTES, len as u64);
        self.committed += len as u64;
        true
    }

    /// The `pages` committed pages from `page`, of a block that goes back to
    /// the free ones, go back to the system. Refused (said): they stay
    /// committed, and a later hand-out's commit finds them so.
    fn decommit(&mut self, page: u32, pages: u32) -> bool {
        let (at, len) = (self.address(page), pages as usize * PAGE);
        if self.sys.decommit(at, len) {
            add(DECOMMITS, 1);
            add(DECOMMITTED_BYTES, len as u64);
            self.committed = self.committed.saturating_sub(len as u64);
            true
        } else {
            false
        }
    }

    /// A block that holds `bytes`, handed out as `kind`: it counts `bytes`
    /// (a multiple of 64 KiB).
    fn block(&mut self, bytes: u64, kind: Kind) -> Option<usize> {
        let order = order_for(bytes);
        if order > MAX_ORDER {
            add(REFUSED_ROOM, 1);
            return None;
        }
        self.settle();
        let Some(page) = self.buddy.take(order) else {
            add(REFUSED_ROOM, 1);
            return None;
        };
        let committed = (round64k(bytes) / PAGE as u64) as u32;
        if !self.commit(page, committed) {
            self.buddy.give(page, order);
            return None;
        }
        self.blocks.insert(page, Block { order: order as u8, kind, committed });
        self.counted += round64k(bytes);
        Some(self.address(page))
    }

    /// Gives back the block at `address` that was handed out as `kind` for
    /// `bytes`: its record, or None (said) if no such block is live.
    fn unblock(&mut self, address: usize, bytes: u64, kind: Kind, what: &str) -> Option<Block> {
        let page = self.page_of(address).filter(|&p| self.address(p) == address);
        let Some((page, b)) = page.and_then(|p| Some((p, *self.blocks.get(&p)?))) else {
            breach(format_args!("{what}: {address:#x}+{bytes:#x} is no block handed out; nothing is given back"));
            return None;
        };
        if b.kind != kind || u64::from(b.committed) * PAGE as u64 != round64k(bytes) {
            breach(format_args!(
                "{what}: {address:#x}+{bytes:#x} does not match the block handed out there ({:?}, {:#x} bytes); \
                 nothing is given back",
                b.kind,
                PAGE << b.order
            ));
            return None;
        }
        self.blocks.remove(&page);
        // What the layer made of the memory ends before it is free again.
        self.sys.given_back(address, PAGE << b.order);
        self.give(page, b.order as usize, b.committed);
        self.counted = self.counted.saturating_sub(round64k(bytes));
        Some(b)
    }

    fn index(&mut self, page: u32, s: Small, on: bool) {
        let busy = s.used | s.resting;
        let run = if busy == u16::MAX { 0 } else { longest_free(busy).1 } as usize;
        if run == 0 {
            return;
        }
        let set = &mut self.runs[usize::from(s.gpu)][run];
        if on {
            set.insert(page);
        } else {
            set.remove(&page);
        }
    }

    fn set_small(&mut self, page: u32, s: Small) {
        debug_assert_eq!(s.starts & !s.used,0);
        debug_assert_eq!((s.used & !(s.used<<1)) & !s.starts,0);
        if let Some(old) = self.small.insert(page, s) {
            self.index(page, old, false);
        }
        self.index(page, s, true);
        if s.resting != 0 { self.resting_small.insert(page); }
        else { self.resting_small.remove(&page); }
    }

    // The existing per-page bitmap/index also tracks sub-page storage
    // writes. Check only pages with outstanding released slots.
    fn settle_small(&mut self) {
        if self.resting_small.is_empty() { return; }
        let pages = std::mem::take(&mut self.resting_small);
        for page in pages {
            let Some(mut s) = self.small.get(&page).copied() else { continue; };
            let mut left = s.resting;
            while left != 0 {
                let start = left.trailing_zeros();
                let n = (left >> start).trailing_ones();
                let mask = (((1u32 << n) - 1) as u16) << start;
                if !self.sys.written(self.address(page) + start as usize * SLOT, n as usize * SLOT) {
                    s.resting &= !mask;
                }
                left &= !mask;
            }
            self.set_small(page, s);
        }
    }

    /// `n` slots (1 to 16) in a small page of the class, from an existing
    /// page if one has them; a new page adds 64 KiB to the title's count,
    /// unless it stands at the budget.
    fn slots(&mut self, t: &dyn Counters, n: u32, gpu: bool) -> Option<usize> {
        if n <= 15 {
            self.settle_small();
            let found = (n as usize..=16).filter_map(|run| self.runs[usize::from(gpu)][run].first().copied()).min();
            if let Some(page) = found {
                let mut s = self.small[&page];
                let slot = first_fit(s.used | s.resting, n).expect("a page indexed by its longest free run has it");
                s.used |= (((1u32 << n) - 1) as u16) << slot;
                s.starts |= 1u16 << slot;
                self.set_small(page, s);
                return Some(self.address(page) + slot as usize * SLOT);
            }
        }
        if t.used().checked_add(PAGE as u64).is_none_or(|v| v > t.budget()) {
            add(REFUSED_BUDGET, 1);
            return None;
        }
        self.settle();
        let Some(page) = self.buddy.take(0) else {
            add(REFUSED_ROOM, 1);
            return None;
        };
        if !self.commit(page, 1) {
            self.buddy.give(page, 0);
            return None;
        }
        t.set_used(t.used() + PAGE as u64);
        self.counted += PAGE as u64;
        self.set_small(page, Small { gpu, used: ((1u32 << n) - 1) as u16, starts: 1, resting: 0 });
        add(SMALL_PAGES, 1);
        Some(self.address(page))
    }

    /// Gives back `n` slots from `address` (the title's
    /// `xmem_pager_free_small`): a page handed out as a one-page block
    /// becomes a small page first, all of its slots handed out; a small page
    /// emptied goes back, and takes 64 KiB from the title's count.
    fn unslot(&mut self, t: &dyn Counters, address: usize, n: u32, gpu: bool, trim_block: bool, what: &str) {
        let Some(page) = self.page_of(address) else {
            breach(format_args!("{what}: {address:#x} is outside the arena; nothing is given back"));
            return;
        };
        let slot = ((address - self.address(page)) / SLOT) as u32;
        if n == 0 || n > 16 || slot + n > 16 || !address.is_multiple_of(SLOT) {
            breach(format_args!("{what}: {n} slots from {address:#x} do not lie in one small page; nothing is given back"));
            return;
        }
        if !self.small.contains_key(&page) {
            match self.blocks.get(&page) {
                Some(b) if trim_block && b.order == 0 && b.committed == 1 && (b.kind == Kind::Gpu)==gpu => {
                    self.blocks.remove(&page);
                    // Its 64 KiB stay counted, as the small page's.
                    self.set_small(page, Small { gpu, used: u16::MAX, starts: 1, resting: 0 });
                    add(MADE_SMALL, 1);
                }
                _ => {
                    breach(format_args!(
                        "{what}: {n} slots from {address:#x}, a page that is no small page; nothing is given back"
                    ));
                    return;
                }
            }
        }
        let mut s = self.small[&page];
        let mask = (((1u32 << n) - 1) as u16) << slot;
        if s.gpu != gpu || s.used & mask != mask {
            breach(format_args!(
                "{what}: {n} slots from {address:#x}, of which some were not handed out (page {:#06x}); nothing is \
                 given back",
                s.used
            ));
            return;
        }
        s.used &= !mask;
        s.starts &= !mask;
        // A partial release may split one hand-out. The surviving tail
        // begins a new live range and cannot be merged with a later reuse.
        let end=slot+n;
        if end<16 && s.used & (1u16<<end)!=0 {
            s.starts |= 1u16<<end;
        }
        self.sys.given_back(address, (n as usize) << 12);
        if s.used != 0 {
            if self.sys.written(address, (n as usize) * SLOT) { s.resting |= mask; }
            self.set_small(page, s);
            return;
        }
        self.index(page, self.small[&page], false);
        self.small.remove(&page);
        self.resting_small.remove(&page);
        self.give(page, 0, 1);
        t.set_used(t.used().wrapping_sub(PAGE as u64));
        self.counted = self.counted.saturating_sub(PAGE as u64);
        add(SMALL_EMPTIED, 1);
    }
}

/// A chunk of a resource map, 24 bytes from +16: `{source, destination,
/// size}`; the virtual chunks first.
///
/// # Safety
/// `map` is a live resource map with at least `i + 1` chunks.
unsafe fn chunk(map: *mut u8, i: usize) -> *mut u64 {
    // SAFETY: by the contract.
    unsafe { map.add(16 + 24 * i).cast::<u64>() }
}

/// [`alloc_map`] with the title's lock held.
///
/// # Safety
/// As [`alloc_map`].
pub(crate) unsafe fn alloc_map_in(st: &mut State, t: &dyn Counters, map: *mut u8) -> bool {
    // SAFETY: the map's header and chunks, by the contract.
    let (virtuals, physicals) = unsafe { (usize::from(map.read()), usize::from(map.add(1).read())) };
    let count = virtuals + physicals;
    if count == 0 { return true; }
    // SAFETY: as above.
    let size = |i: usize| unsafe { chunk(map, i).add(2).read_unaligned() };
    // LARP #2411 (GPL-3.0-or-later): reserve actual block bytes,
    // not hypothetical new pages for slots that may reuse existing space.
    // The title lock covers reservation, hand-outs and rollback.
    let mut blocks=0u64;
    for i in 0..count {
        let s=size(i);
        if s>(PAGE as u64)<<MAX_ORDER {t.starve();add(REFUSED_BUDGET,1);return false;}
        if s>=BIG {blocks+=round64k(s);}
    }
    let Some(reserved)=t.used().checked_add(blocks).filter(|&v|v<=t.budget())else{
        t.starve();add(REFUSED_BUDGET,1);return false;
    };
    t.set_used(reserved);
    let mut unhanded=blocks;
    let mut done=0;
    for i in 0..count {
        let s = size(i);
        let gpu = i >= virtuals;
        let at = if s < BIG {
            st.slots(t, slots_for(s), gpu)
        } else {
            let at=st.block(round64k(s),if gpu{Kind::Gpu}else{Kind::Cpu});
            if at.is_some(){unhanded-=round64k(s);}
            at
        };
        let Some(at) = at else { break };
        // SAFETY: as above.
        unsafe { chunk(map, i).add(1).write_unaligned(at as u64) };
        done += 1;
    }
    if done < count {
        // What was handed out goes back, the last first; the title's count
        // keeps only what its small pages did.
        for i in (0..done).rev() {
            let s = size(i);
            // SAFETY: as above.
            let at = unsafe { chunk(map, i).add(1).read_unaligned() } as usize;
            if s < BIG {
                st.unslot(t, at, slots_for(s), i>=virtuals, false, "a refused map's hand-out back");
            } else {
                let kind = if i >= virtuals { Kind::Gpu } else { Kind::Cpu };
                if st.unblock(at, round64k(s), kind, "a refused map's hand-out back").is_some() {
                    t.set_used(t.used() - round64k(s));
                }
            }
        }
        // Allocated blocks were refunded above; return the unused part
        // of the original reservation as well.
        t.set_used(t.used()-unhanded);
        t.starve();
        add(REFUSED_MAPS, 1);
        return false;
    }
    debug_assert_eq!(unhanded,0);
    for i in 0..count {
        let s = size(i);
        let gpu = i >= virtuals;
        if s >= BIG {
            add(if gpu { BLOCKS_GPU } else { BLOCKS_CPU }, 1);
        } else {
            add(if gpu { SLOTS_GPU } else { SLOTS_CPU }, 1);
        }
    }
    t.peak();
    // SAFETY: as above; the title's map takes its first chunk's address as
    // its base (whatever +24 holds when the map is empty).
    unsafe { map.add(8).cast::<u64>().write_unaligned(map.add(24).cast::<u64>().read_unaligned()) };
    true
}

/// [`free_map`] with the title's lock held.
///
/// # Safety
/// As [`alloc_map`].
pub(crate) unsafe fn free_map_in(st: &mut State, t: &dyn Counters, map: *mut u8) {
    // SAFETY: the map's header, by the contract.
    let (mut virtuals, physicals, kept) =
        unsafe { (usize::from(map.read()), usize::from(map.add(1).read()), map.add(2).cast::<u16>().read_unaligned()) };
    // SAFETY: the map's chunks.
    let field = |i: usize, f: usize| unsafe { chunk(map, i).add(f).read_unaligned() };
    // The reference trim ABI has only been established for a last virtual
    // chunk with no physical chunks. Reject unsupported shapes before
    // releasing anything, rather than misindexing the physical list.
    if kept!=0 && (virtuals==0 || physicals!=0 || kept>16) {
        breach(format_args!("unsupported resource map trim shape; nothing is given back"));
        return;
    }
    if (0..virtuals+physicals).any(|i|field(i,2)>(PAGE as u64)<<MAX_ORDER) {
        breach(format_args!("oversized resource map release; nothing is given back"));
        return;
    }
    // The first physical chunk, as the header says.
    let first_physical = virtuals;
    if kept != 0 && virtuals != 0 {
        let i = virtuals - 1;
        let (at, size) = (field(i, 1) as usize, field(i, 2));
        trim(st, t, at, size, kept);
        virtuals -= 1;
    }
    for i in 0..virtuals + physicals {
        let (at, size) = (field(i, 1) as usize, field(i, 2));
        let gpu = i >= first_physical;
        if size < BIG {
            st.unslot(t, at, slots_for(size), gpu, false, "a map's small chunk");
            add(if gpu { FREED_SLOTS_GPU } else { FREED_SLOTS_CPU }, 1);
            continue;
        }
        let bytes = round64k(size);
        if st.unblock(at, bytes, if gpu { Kind::Gpu } else { Kind::Cpu }, "a map's chunk").is_none() {
            continue;
        }
        t.set_used(t.used().wrapping_sub(bytes));
        add(if gpu { FREED_GPU } else { FREED_CPU }, 1);
    }
}

/// The trim of the chunk at `at`, `size` bytes, to its first `kept` slots
/// (the title's release of a map with a page count): the 64 KiB pages past
/// the kept slots' go back (and leave the title's count), and the kept
/// slots' last page becomes a small page whose slots past them go back.
fn trim(st: &mut State, t: &dyn Counters, at: usize, size: u64, kept: u16) {
    add(TRIMS, 1);
    let keep = (u64::from(kept) << 12).wrapping_add(0xFFFF) & 0x1FFF_0000;
    let gone = (size.wrapping_add(4095) & !0xFFFF).wrapping_sub(keep);
    if size >= BIG {
        let Some(b) = st.page_of(at).filter(|&p| st.address(p) == at).and_then(|p| st.blocks.get(&p).copied()) else {
            breach(format_args!("a trim of {at:#x}+{size:#x}, which is no block; nothing is given back"));
            return;
        };
        if b.order != 0 || gone != 0 {
            // The title's trim writer trims chunks of at most 64 KiB, which
            // are one page.
            breach(format_args!(
                "a trim of {at:#x}+{size:#x} to {kept} slots, a block of {} pages: not a shape the title makes; the \
                 chunk is kept whole",
                1u32 << b.order
            ));
            return;
        }
        if kept & 0xF != 0 {
            st.unslot(t, at + (usize::from(kept) << 12), 16 - u32::from(kept & 0xF), false, true, "a trim");
        }
        return;
    }
    // A chunk of slots: the slots past the kept ones go back. Under 61441
    // bytes the title's own arithmetic would also give back a range of
    // pages that is not there (its 64 KiB rounding of the size is 0 and of
    // the kept slots is not).
    if gone != 0 {
        breach(format_args!(
            "a trim of the small chunk {at:#x}+{size:#x} to {kept} slots, which the title's release would mishandle; \
             its slots past those go back"
        ));
    }
    let n = slots_for(size);
    if u32::from(kept) < n {
        st.unslot(t, at + (usize::from(kept) << 12), n - u32::from(kept), false, false, "a trim of a small chunk");
    }
}

/// Something the allocator was asked that does not match what it holds:
/// said loudly (the first [`SAID`] of them), counted for the line.
fn breach(what: std::fmt::Arguments) {
    const SAID: u64 = 64;
    let n = BREACHES.fetch_add(1, Relaxed);
    if n < SAID {
        tracing::error!("streamed memory (VICTORY_PAGER): {what} (an invariant of the allocator broken; {} so far)", n + 1);
    } else if n == SAID {
        tracing::error!("streamed memory (VICTORY_PAGER): further broken invariants are counted in the line only");
    }
}

// Counts since the last line.
const BLOCKS_CPU: usize = 0;
const BLOCKS_GPU: usize = 1;
const SLOTS_CPU: usize = 2;
const SLOTS_GPU: usize = 3;
const FREED_CPU: usize = 4;
const FREED_GPU: usize = 5;
const FREED_SLOTS_CPU: usize = 6;
const FREED_SLOTS_GPU: usize = 7;
const SMALL_PAGES: usize = 8;
const SMALL_EMPTIED: usize = 9;
const MADE_SMALL: usize = 10;
const TRIMS: usize = 11;
const REFUSED_BUDGET: usize = 12;
const REFUSED_MAPS: usize = 13;
const REFUSED_ROOM: usize = 14;
const REFUSED_SYSTEM: usize = 15;
const RESTED: usize = 16;
const COMMITS: usize = 17;
const DECOMMITS: usize = 18;
const COMMITTED_BYTES: usize = 19;
const DECOMMITTED_BYTES: usize = 20;
/// Nanoseconds in the system's commits and decommits.
const SYSTEM_NS: usize = 21;
/// Asks whether a storage read writes a block.
const IN_FLIGHT_ASKS: usize = 22;
const COUNTS: usize = 23;

static FRAME: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];
static BREACHES: AtomicU64 = AtomicU64::new(0);
/// Presents between lines.
const LINE_PRESENTS: u64 = 300;

fn add(i: usize, n: u64) {
    FRAME[i].fetch_add(n, Relaxed);
}

/// What the allocator holds now, for the line: bytes handed out by its
/// own count, bytes committed, blocks resting, small pages.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Now {
    counted: u64,
    committed: u64,
    resting: usize,
    small: usize,
    blocks: usize,
}

/// The allocator's line, from the counts `c` over [`LINE_PRESENTS`]
/// presents and what it holds now.
fn line(c: &[u64; COUNTS], now: Now, used: u64, budget: u64, breaches: u64) -> String {
    let mb = |b: u64| b as f64 / (1 << 20) as f64;
    format!(
        "streamed memory (VICTORY_PAGER), last {LINE_PRESENTS} presents: arena committed now {:.1} MB ({:.1} MB \
         committed, {:.1} MB decommitted; {} commits, {} decommits, {:.2} ms in them); handed out {} processor \
         blocks, {} card blocks, {} processor slot runs, {} card slot runs ({} new small pages); given back {} \
         processor blocks, {} card blocks, {} processor slot runs, {} card slot runs ({} small pages emptied, {} \
         trims, {} blocks made small pages); refused {} for the budget, {} maps undone, {} for room in the arena, {} \
         by the host; {} blocks rested under a read ({} resting now, {} asks); now {} blocks and {} small pages, \
         {:.1} MB by its count, {:.1} MB by the title's (budget {:.1} MB); broken invariants since the start {}",
        mb(now.committed),
        mb(c[COMMITTED_BYTES]),
        mb(c[DECOMMITTED_BYTES]),
        c[COMMITS],
        c[DECOMMITS],
        c[SYSTEM_NS] as f64 / 1e6,
        c[BLOCKS_CPU],
        c[BLOCKS_GPU],
        c[SLOTS_CPU],
        c[SLOTS_GPU],
        c[SMALL_PAGES],
        c[FREED_CPU],
        c[FREED_GPU],
        c[FREED_SLOTS_CPU],
        c[FREED_SLOTS_GPU],
        c[SMALL_EMPTIED],
        c[TRIMS],
        c[MADE_SMALL],
        c[REFUSED_BUDGET],
        c[REFUSED_MAPS],
        c[REFUSED_ROOM],
        c[REFUSED_SYSTEM],
        c[RESTED],
        now.resting,
        c[IN_FLIGHT_ASKS],
        now.blocks,
        now.small,
        mb(now.counted),
        mb(used),
        mb(budget),
        breaches,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::Arc;

    /// The title's counters, as a test holds them.
    struct Title {
        used: Cell<u64>,
        budget: Cell<u64>,
        starved: Cell<bool>,
        peak: Cell<u64>,
    }

    impl Title {
        fn with_budget(budget: u64) -> Title {
            Title { used: Cell::new(0), budget: Cell::new(budget), starved: Cell::new(false), peak: Cell::new(0) }
        }
    }

    impl Counters for Title {
        fn used(&self) -> u64 {
            self.used.get()
        }
        fn set_used(&self, v: u64) {
            self.used.set(v)
        }
        fn budget(&self) -> u64 {
            self.budget.get()
        }
        fn starve(&self) {
            self.starved.set(true)
        }
        fn peak(&self) {
            self.peak.set(self.peak.get().max(self.used.get()))
        }
    }

    /// What the system was asked, and what it answers.
    #[derive(Default)]
    struct Log {
        committed: BTreeSet<usize>,
        commits: Vec<(usize, usize)>,
        decommits: Vec<(usize, usize)>,
        given_back: Vec<(usize, usize)>,
        /// Ranges a storage read still writes.
        in_flight: Vec<(usize, usize)>,
        /// Commits refused from this many on (none by default).
        refuse_after: Option<usize>,
        refuse_decommit: bool,
    }

    struct Fake(Arc<Mutex<Log>>);

    impl System for Fake {
        fn commit(&mut self, at: usize, len: usize) -> bool {
            let mut log = self.0.lock().unwrap();
            if log.refuse_after.is_some_and(|n| log.commits.len() >= n) {
                return false;
            }
            for page in (at..at + len).step_by(PAGE) {
                assert!(log.committed.insert(page), "{page:#x} committed twice");
            }
            log.commits.push((at, len));
            true
        }
        fn decommit(&mut self, at: usize, len: usize) -> bool {
            let mut log = self.0.lock().unwrap();
            if log.refuse_decommit { return false; }
            for page in (at..at + len).step_by(PAGE) {
                assert!(log.committed.remove(&page), "{page:#x} decommitted but not committed");
            }
            log.decommits.push((at, len));
            true
        }
        fn written(&self, at: usize, len: usize) -> bool {
            self.0.lock().unwrap().in_flight.iter().any(|&(a, n)| a < at + len && at < a + n)
        }
        fn given_back(&mut self, at: usize, len: usize) {
            self.0.lock().unwrap().given_back.push((at, len));
        }
    }

    const BASE: usize = 0x10_0000_0000;

    fn arena(pages: u32) -> (State, Arc<Mutex<Log>>) {
        let log = Arc::new(Mutex::new(Log::default()));
        (State::new(BASE, pages, Box::new(Fake(log.clone()))), log)
    }

    /// A resource map: the counts, the page count, the chunks' sizes (the
    /// virtual ones first).
    fn map(virtuals: &[u64], physicals: &[u64], kept: u16) -> Vec<u8> {
        let mut m = vec![0u8; 16 + 24 * (virtuals.len() + physicals.len())];
        m[0] = virtuals.len() as u8;
        m[1] = physicals.len() as u8;
        m[2..4].copy_from_slice(&kept.to_le_bytes());
        for (i, &size) in virtuals.iter().chain(physicals).enumerate() {
            m[16 + 24 * i + 16..16 + 24 * i + 24].copy_from_slice(&size.to_le_bytes());
        }
        m
    }

    fn destinations(m: &[u8]) -> Vec<usize> {
        let n = usize::from(m[0]) + usize::from(m[1]);
        (0..n).map(|i| u64::from_le_bytes(m[16 + 24 * i + 8..16 + 24 * i + 16].try_into().unwrap()) as usize).collect()
    }

    fn alloc(st: &mut State, t: &Title, m: &mut [u8]) -> bool {
        // SAFETY: a map of ours, laid out as the title's.
        unsafe { alloc_map_in(st, t, m.as_mut_ptr()) }
    }

    fn free(st: &mut State, t: &Title, m: &mut [u8]) {
        // SAFETY: as above.
        unsafe { free_map_in(st, t, m.as_mut_ptr()) }
    }

    #[test]
    fn the_buddy_takes_the_lowest_block_that_fits_and_joins_buddies_again() {
        let mut b = Buddy::new(16);
        assert_eq!(b.free_pages(), 16);
        assert_eq!(b.take(0), Some(0));
        assert_eq!(b.take(1), Some(2), "page 1 is free but a block of two lies on 2");
        assert_eq!(b.take(0), Some(1));
        assert_eq!(b.take(3), Some(8));
        assert_eq!(b.take(3), None, "8 pages left are not one aligned block of 8");
        b.give(1, 0);
        b.give(0, 0);
        b.give(2, 1);
        // Pages 0..4 joined into one block of 4 with 4..8 back to 8.
        assert_eq!(b.take(3), Some(0));
        b.give(0, 3);
        b.give(8, 3);
        assert_eq!(b.take(4), Some(0), "all joined into one block of 16");
        // Negative control: a block whose buddy is taken stays as it is.
        let mut b = Buddy::new(4);
        let (x, y) = (b.take(0).unwrap(), b.take(0).unwrap());
        b.give(x, 0);
        assert_eq!(b.take(1), Some(2), "page 0 cannot join page 1, which is held");
        let _ = y;
    }

    #[test]
    fn an_arena_not_a_power_of_two_is_cut_into_aligned_blocks() {
        let b = Buddy::new(13);
        assert_eq!(b.free_pages(), 13);
        assert!(b.free[3].contains(&0) && b.free[2].contains(&8) && b.free[0].contains(&12));
    }

    #[test]
    fn slot_runs_are_found_first_fit_and_the_longest_counted() {
        assert_eq!(longest_free(0), (0, 16));
        assert_eq!(longest_free(u16::MAX), (0, 0));
        assert_eq!(longest_free(0b0000_0000_1111_0011), (8, 8));
        assert_eq!(first_fit(0b0000_0000_1111_0011, 2), Some(2));
        assert_eq!(first_fit(0b0000_0000_1111_0011, 3), Some(8));
        assert_eq!(first_fit(u16::MAX, 1), None);
        assert_eq!(first_fit(0, 16), Some(0));
    }

    #[test]
    fn sizes_become_orders_slots_and_64k() {
        assert_eq!(order_for(1), 0);
        assert_eq!(order_for(PAGE as u64), 0);
        assert_eq!(order_for(PAGE as u64 + 1), 1);
        assert_eq!(order_for(5 * PAGE as u64), 3);
        assert_eq!(round64k(1), 0x10000);
        assert_eq!(round64k(0x10000), 0x10000);
        assert_eq!(slots_for(0), 1, "a chunk of no bytes has an address of its own");
        assert_eq!(slots_for(4096), 1);
        assert_eq!(slots_for(4097), 2);
        assert_eq!(slots_for(61441), 16);
    }

    /// A map of a big processor chunk and a small card chunk: both handed
    /// out in the arena, apart, committed; the title's count holds the block
    /// and the small page; its release gives all of it back.
    #[test]
    fn a_map_is_handed_out_and_given_back_whole() {
        let (mut st, log) = arena(64);
        let t = Title::with_budget(64 * PAGE as u64);
        let mut m = map(&[200_000], &[5_000], 0);
        assert!(alloc(&mut st, &t, &mut m));
        let at = destinations(&m);
        assert_eq!(at[0], BASE, "the block: four pages, the lowest that fits");
        assert_eq!(at[1], BASE + 4 * PAGE, "the small page after it");
        assert_eq!(u64::from_le_bytes(m[8..16].try_into().unwrap()), at[0] as u64, "the map's base");
        assert_eq!(t.used(), round64k(200_000) + PAGE as u64);
        assert_eq!(t.peak.get(), t.used());
        assert_eq!(log.lock().unwrap().commits, vec![(BASE, 4 * PAGE), (BASE + 4 * PAGE, PAGE)]);
        free(&mut st, &t, &mut m);
        assert_eq!(t.used(), 0);
        let log = log.lock().unwrap();
        assert!(log.committed.is_empty(), "every page decommitted");
        assert_eq!(log.given_back, vec![(BASE, 4 * PAGE), (BASE + 4 * PAGE, 2 * SLOT)]);
        assert_eq!(st.buddy.free_pages(), 64);
        assert!(st.blocks.is_empty() && st.small.is_empty());
    }

    #[test]
    fn small_chunks_of_one_side_share_a_page_and_the_two_sides_never_do() {
        let (mut st, _log) = arena(16);
        let t = Title::with_budget(16 * PAGE as u64);
        let mut a = map(&[4_000], &[], 0);
        let mut b = map(&[9_000], &[], 0);
        let mut c = map(&[], &[100], 0);
        assert!(alloc(&mut st, &t, &mut a) && alloc(&mut st, &t, &mut b) && alloc(&mut st, &t, &mut c));
        let (a0, b0, c0) = (destinations(&a)[0], destinations(&b)[0], destinations(&c)[0]);
        assert_eq!(b0, a0 + SLOT, "the next free slots of the same page");
        assert_ne!(c0 / PAGE, a0 / PAGE, "the card's chunk in a page of its own");
        assert_eq!(t.used(), 2 * PAGE as u64, "two small pages");
        free(&mut st, &t, &mut a);
        assert_eq!(t.used(), 2 * PAGE as u64, "the page still holds b");
        free(&mut st, &t, &mut b);
        free(&mut st, &t, &mut c);
        assert_eq!(t.used(), 0);
    }

    #[test]
    fn native_admission_never_crosses_adjacent_small_handouts() {
        let (mut st, _log)=arena(2);
        let t=Title::with_budget((2*PAGE) as u64);
        let a=st.slots(&t,4,false).unwrap();
        let b=st.slots(&t,2,false).unwrap();
        assert_eq!(b,a+4*SLOT);
        assert!(st.live_range(a,4*SLOT));
        assert!(st.live_range(a+SLOT+17,3*SLOT-17));
        assert!(st.live_range(b,2*SLOT));
        assert!(!st.live_range(b-1,2));
        assert!(!st.live_range(a,6*SLOT));
        // Release the middle of a hand-out, then reuse the hole.
        st.unslot(&t,a+SLOT,2,false,false,"test split");
        assert!(st.live_range(a,SLOT));
        assert!(st.live_range(a+3*SLOT,SLOT));
        assert!(!st.live_range(a,4*SLOT));
        let c=st.slots(&t,2,false).unwrap();
        assert_eq!(c,a+SLOT);
        assert!(st.live_range(c,2*SLOT));
        assert!(!st.live_range(c-1,2));
        assert!(!st.live_range(c+2*SLOT-1,2));
        assert!(!st.live_range(a,6*SLOT));
        st.unslot(&t,a,1,false,false,"test prefix");
        st.unslot(&t,c,2,false,false,"test reused");
        st.unslot(&t,a+3*SLOT,1,false,false,"test tail");
        st.unslot(&t,b,2,false,false,"test adjacent");
        assert_eq!(t.used(),0);
    }

    #[test]
    fn a_map_over_the_budget_is_refused_and_the_title_told() {
        let (mut st, log) = arena(64);
        let t = Title::with_budget(4 * PAGE as u64);
        let mut m = map(&[300_000], &[], 0);
        assert!(!alloc(&mut st, &t, &mut m));
        assert!(t.starved.get());
        assert_eq!(t.used(), 0);
        assert!(log.lock().unwrap().commits.is_empty(), "nothing committed");
        // A new small page where the count stands at the budget: refused.
        let t = Title::with_budget(PAGE as u64);
        t.set_used(PAGE as u64);
        let mut m = map(&[0], &[], 0);
        assert!(!alloc(&mut st, &t, &mut m));
    }

    /// A map whose second chunk finds no room gives its first back: the
    /// title's count and the arena are as before.
    #[test]
    fn a_map_that_cannot_be_handed_out_whole_is_undone() {
        let (mut st, log) = arena(8);
        let t = Title::with_budget(64 * PAGE as u64);
        let mut m = map(&[4 * PAGE as u64, 8 * PAGE as u64], &[], 0);
        assert!(!alloc(&mut st, &t, &mut m), "8 pages after 4 do not fit in 8");
        assert_eq!(t.used(), 0);
        assert!(log.lock().unwrap().committed.is_empty());
        assert_eq!(st.buddy.free_pages(), 8);
        // The host refusing a commit is the same.
        let (mut st, log) = arena(64);
        log.lock().unwrap().refuse_after = Some(1);
        let mut m = map(&[PAGE as u64 * 2, PAGE as u64 * 2], &[], 0);
        assert!(!alloc(&mut st, &t, &mut m));
        assert!(log.lock().unwrap().committed.is_empty());
        assert_eq!(st.buddy.free_pages(), 64);
    }

    /// A block a storage read still writes rests: it is not handed out again
    /// nor decommitted until the read is done.
    #[test]
    fn a_block_under_a_read_rests_until_the_read_is_done() {
        let (mut st, log) = arena(4);
        let t = Title::with_budget(64 * PAGE as u64);
        let mut m = map(&[4 * PAGE as u64], &[], 0);
        assert!(alloc(&mut st, &t, &mut m));
        log.lock().unwrap().in_flight.push((BASE + PAGE, 100));
        free(&mut st, &t, &mut m);
        assert_eq!(t.used(), 0, "the title's count leaves at the release");
        assert_eq!(st.resting.len(), 1);
        assert!(log.lock().unwrap().decommits.is_empty(), "still committed: the read writes it");
        let mut again = map(&[4 * PAGE as u64], &[], 0);
        assert!(!alloc(&mut st, &t, &mut again), "not handed out under the read");
        log.lock().unwrap().in_flight.clear();
        assert!(alloc(&mut st, &t, &mut again), "free once the read is done");
        assert_eq!(destinations(&again)[0], BASE);
        assert_eq!(log.lock().unwrap().decommits, vec![(BASE, 4 * PAGE)]);
    }

    /// A map with a page count keeps the first slots of its last virtual
    /// chunk as a small page, and the rest goes back.
    #[test]
    fn a_trimmed_map_keeps_the_first_slots_of_its_last_chunk() {
        let (mut st, log) = arena(16);
        let t = Title::with_budget(64 * PAGE as u64);
        let mut m = map(&[2 * PAGE as u64, PAGE as u64], &[], 3);
        assert!(alloc(&mut st, &t, &mut m));
        let at = destinations(&m);
        assert_eq!(t.used(), 3 * PAGE as u64);
        free(&mut st, &t, &mut m);
        // The two-page block went back; the one-page block is a small page
        // with its first three slots handed out, still counted.
        assert_eq!(t.used(), PAGE as u64);
        let page = st.page_of(at[1]).unwrap();
        assert_eq!(st.small.get(&page).map(|s| (s.used,s.starts)), Some((0b111,1)));
        assert!(st.live_range(at[1],3*SLOT));
        assert!(!st.live_range(at[1],3*SLOT+1));
        assert!(log.lock().unwrap().committed.contains(&at[1]));
        // The kept slots given back empty the page.
        st.unslot(&t, at[1], 3, false, false, "test");
        assert_eq!(t.used(), 0);
        assert!(log.lock().unwrap().committed.is_empty());
    }

    /// A release that matches nothing handed out is refused and counted;
    /// the arena is as it was.
    #[test]
    fn a_release_of_what_was_never_handed_out_changes_nothing() {
        let (mut st, log) = arena(16);
        let t = Title::with_budget(64 * PAGE as u64);
        let mut m = map(&[2 * PAGE as u64], &[], 0);
        assert!(alloc(&mut st, &t, &mut m));
        let before = BREACHES.load(Relaxed);
        // Another address, another kind, slots of a page that is a block.
        let mut wrong = map(&[2 * PAGE as u64], &[], 0);
        wrong[16 + 8..16 + 16].copy_from_slice(&((BASE + 8 * PAGE) as u64).to_le_bytes());
        free(&mut st, &t, &mut wrong);
        let mut kind = map(&[], &[2 * PAGE as u64], 0);
        kind[16 + 8..16 + 16].copy_from_slice(&(BASE as u64).to_le_bytes());
        free(&mut st, &t, &mut kind);
        st.unslot(&t, BASE + SLOT, 1, false, false, "test");
        assert!(BREACHES.load(Relaxed) >= before + 3);
        assert_eq!(t.used(), 2 * PAGE as u64);
        assert_eq!(log.lock().unwrap().committed.len(), 2, "the block is still there");
        free(&mut st, &t, &mut m);
        assert_eq!(t.used(), 0);
    }

    /// No two live hand-outs meet, over many maps made and released in a
    /// scrambled order (the allocator's one invariant that matters most).
    #[test]
    fn live_hand_outs_never_meet() {
        let (mut st, log) = arena(256);
        let t = Title::with_budget(256 * PAGE as u64);
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut live: Vec<Vec<u8>> = Vec::new();
        for _ in 0..2000 {
            if live.len() > 40 || (next() % 3 == 0 && !live.is_empty()) {
                let i = next() as usize % live.len();
                let mut m = live.swap_remove(i);
                free(&mut st, &t, &mut m);
                continue;
            }
            let sizes = [1 + next() % 200_000, next() % 9_000];
            let mut m = if next() % 2 == 0 { map(&sizes, &[], 0) } else { map(&sizes[..1], &sizes[1..], 0) };
            if alloc(&mut st, &t, &mut m) {
                live.push(m);
            }
            let mut spans: Vec<(usize, usize)> = live
                .iter()
                .flat_map(|m| {
                    let n = usize::from(m[0]) + usize::from(m[1]);
                    (0..n)
                        .map(|i| {
                            let at = u64::from_le_bytes(m[16 + 24 * i + 8..16 + 24 * i + 16].try_into().unwrap()) as usize;
                            let size = u64::from_le_bytes(m[16 + 24 * i + 16..16 + 24 * i + 24].try_into().unwrap());
                            (at, if size < BIG { slots_for(size) as usize * SLOT } else { round64k(size) as usize })
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            spans.sort_unstable();
            for pair in spans.windows(2) {
                assert!(pair[0].0 + pair[0].1 <= pair[1].0, "{pair:x?}");
            }
            assert!(spans.iter().all(|&(at, n)| at >= BASE && at + n <= BASE + 256 * PAGE));
        }
        for mut m in live {
            free(&mut st, &t, &mut m);
        }
        assert_eq!(t.used(), 0);
        assert!(log.lock().unwrap().committed.is_empty());
        assert_eq!(st.buddy.free_pages(), 256);
    }

    #[test]
    fn released_small_slots_remain_unavailable_during_storage_reads() {
        let (mut st, log) = arena(1);
        let t = Title::with_budget(PAGE as u64);
        let mut a = map(&[4096], &[], 0);
        let mut b = map(&[61440], &[], 0);
        assert!(alloc(&mut st, &t, &mut a));
        // The real map path can reuse slots at the full native budget.
        assert!(alloc(&mut st,&t,&mut b));
        log.lock().unwrap().in_flight.push((BASE, SLOT));
        free(&mut st, &t, &mut a);
        assert_eq!(st.small[&0].resting, 1);
        assert!(st.slots(&t, 1, false).is_none());
        log.lock().unwrap().in_flight.clear();
        assert_eq!(st.slots(&t, 1, false), Some(BASE));
        free(&mut st, &t, &mut a);
        free(&mut st, &t, &mut b);
        assert_eq!(t.used(), 0);
        assert_eq!(st.buddy.free_pages(), 1);
    }

    #[test]
    fn wrong_class_small_release_and_partial_block_release_are_refused() {
        let (mut st, log)=arena(4);
        let t=Title::with_budget((4*PAGE) as u64);
        let mut a=map(&[],&[4096],0);
        let mut b=map(&[PAGE as u64],&[],0);
        assert!(alloc(&mut st,&t,&mut a));
        assert!(alloc(&mut st,&t,&mut b));
        let a_at=destinations(&a)[0];
        let b_at=destinations(&b)[0];
        st.unslot(&t,a_at,1,false,false,"wrong class");
        st.unslot(&t,b_at,1,false,false,"wrong shape");
        assert_eq!(t.used(),(2*PAGE) as u64);
        assert!(log.lock().unwrap().given_back.is_empty());
        free(&mut st,&t,&mut a);
        free(&mut st,&t,&mut b);
        assert_eq!(t.used(),0);
        assert_eq!(st.buddy.free_pages(),4);
    }

    #[test]
    fn unsupported_mixed_trim_does_not_release_either_chunk() {
        let (mut st,log)=arena(4);
        let t=Title::with_budget((4*PAGE) as u64);
        let mut m=map(&[PAGE as u64],&[4096],0);
        assert!(alloc(&mut st,&t,&mut m));
        m[2..4].copy_from_slice(&3u16.to_le_bytes());
        free(&mut st,&t,&mut m);
        assert_eq!(t.used(),(2*PAGE) as u64);
        assert!(log.lock().unwrap().given_back.is_empty());
        m[2..4].fill(0);
        free(&mut st,&t,&mut m);
        assert_eq!(t.used(),0);
        assert_eq!(st.buddy.free_pages(),4);
    }

    #[test]
    fn reused_slots_at_full_budget_and_reserved_blocks_are_exact(){
        let (mut st,log)=arena(4);
        let t=Title::with_budget((2*PAGE) as u64);
        let mut a=map(&[4096],&[],0);
        assert!(alloc(&mut st,&t,&mut a));
        let mut b=map(&[4096,PAGE as u64],&[],0);
        assert!(alloc(&mut st,&t,&mut b));
        assert_eq!(t.used(),(2*PAGE) as u64);
        assert_eq!(st.counted,t.used());
        let mut c=map(&[4096],&[],0);
        assert!(alloc(&mut st,&t,&mut c));
        let mut refused=map(&[],&[4096],0);
        assert!(!alloc(&mut st,&t,&mut refused));
        assert_eq!(st.counted,t.used());
        free(&mut st,&t,&mut c);
        free(&mut st,&t,&mut b);
        free(&mut st,&t,&mut a);
        assert_eq!(t.used(),0);
        assert_eq!(st.counted,0);
        assert_eq!(st.buddy.free_pages(),4);
        assert!(log.lock().unwrap().committed.is_empty());
    }

    #[test]
    fn actual_mixed_class_pages_cannot_exceed_budget() {
        let (mut st, log) = arena(4);
        let t = Title::with_budget(PAGE as u64);
        let mut m = map(&[1], &[1], 0);
        assert!(!alloc(&mut st, &t, &mut m));
        assert_eq!(t.used(), 0);
        assert_eq!(st.buddy.free_pages(), 4);
        assert!(log.lock().unwrap().committed.is_empty());
    }

    #[test]
    fn failed_decommit_never_reuses_live_pages() {
        let (mut st, log) = arena(4);
        let t = Title::with_budget(4 * PAGE as u64);
        let mut m = map(&[4 * PAGE as u64], &[], 0);
        assert!(alloc(&mut st, &t, &mut m));
        log.lock().unwrap().refuse_decommit = true;
        free(&mut st, &t, &mut m);
        assert_eq!(st.buddy.free_pages(), 0);
        assert_eq!(st.resting.len(), 1);
        assert!(!alloc(&mut st, &t, &mut m));
        log.lock().unwrap().refuse_decommit = false;
        assert!(alloc(&mut st, &t, &mut m));
        free(&mut st, &t, &mut m);
        assert_eq!(st.buddy.free_pages(), 4);
    }

    #[test]
    fn empty_and_oversized_maps_never_access_out_of_bounds() {
        let (mut st, _) = arena(4);
        let t = Title::with_budget(u64::MAX);
        assert!(alloc(&mut st, &t, &mut map(&[], &[], 0)));
        assert!(!alloc(&mut st, &t, &mut map(&[u64::MAX], &[], 0)));
        assert_eq!(t.used(), 0);
        assert_eq!(st.buddy.free_pages(), 4);
    }

    #[cfg(windows)]
    #[test]
    fn native_pages_remain_committed_until_storage_finishes() {
        use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,VirtualQuery,
            MEMORY_BASIC_INFORMATION,MEM_RESERVE,MEM_COMMIT,MEM_RELEASE,PAGE_READWRITE};
        use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
        static WRITING:AtomicBool=AtomicBool::new(false);
        static RELEASED:AtomicUsize=AtomicUsize::new(0);
        fn writing(_:usize,_:usize)->bool {WRITING.load(Ordering::Acquire)}
        fn released(_:usize,len:usize) {RELEASED.fetch_add(len,Ordering::Relaxed);}
        fn committed(at:usize)->bool {
            let mut info:MEMORY_BASIC_INFORMATION=unsafe{std::mem::zeroed()};
            assert_ne!(unsafe{VirtualQuery(at as *const _,&mut info,std::mem::size_of_val(&info))},0);
            info.State==MEM_COMMIT
        }
        let base=unsafe{VirtualAlloc(std::ptr::null(),4*PAGE,MEM_RESERVE,PAGE_READWRITE)} as usize;
        assert_ne!(base,0);
        let mut st=State::new(base,4,Box::new(NativeSystem{in_flight:writing,release_pieces:released}));
        let t=Title::with_budget((4*PAGE) as u64);
        let mut m=map(&[(4*PAGE) as u64],&[],0);
        assert!(alloc(&mut st,&t,&mut m));
        assert_eq!(destinations(&m),vec![base]);
        assert!(committed(base));
        unsafe{std::ptr::write_bytes(base as *mut u8,0x71,4*PAGE);}
        WRITING.store(true,Ordering::Release);
        free(&mut st,&t,&mut m);
        assert_eq!(RELEASED.load(Ordering::Relaxed),4*PAGE);
        assert_eq!(t.used(),0);
        assert!(committed(base));
        assert!(!alloc(&mut st,&t,&mut m));
        WRITING.store(false,Ordering::Release);
        st.settle();
        assert!(!committed(base));
        assert!(alloc(&mut st,&t,&mut m));
        assert!(unsafe{std::slice::from_raw_parts(base as *const u8,4*PAGE)}.iter().all(|&b|b==0));
        free(&mut st,&t,&mut m);
        assert!(!committed(base));
        drop(st);
        assert_ne!(unsafe{VirtualFree(base as *mut _,0,MEM_RELEASE)},0);
    }

    #[test]
    fn the_line_says_what_was_committed_and_refused() {
        let mut c = [0u64; COUNTS];
        c[COMMITTED_BYTES] = 3 << 20;
        c[DECOMMITTED_BYTES] = 1 << 20;
        c[REFUSED_BUDGET] = 2;
        c[BLOCKS_CPU] = 7;
        let text = line(&c, Now { committed: 5 << 20, ..Now::default() }, 1 << 20, 2 << 20, 0);
        assert!(text.contains("arena committed now 5.0 MB (3.0 MB committed, 1.0 MB decommitted"), "{text}");
        assert!(text.contains("handed out 7 processor blocks"), "{text}");
        assert!(text.contains("refused 2 for the budget"), "{text}");
        assert!(text.contains("1.0 MB by the title's (budget 2.0 MB)"), "{text}");
    }
}
