//! Streamed geometry copied once to the card (`VICTORY_GEOMETRY_ON_CARD=1`;
//! off without it, and then nothing here is placed or runs).
//!
//! **Why.** The title's streaming heap (`XMemAllocatePhysicalPages`, 6.2 GB
//! on Series X) stays in the PC's memory, because the title's own threads
//! read it all the time (the whole pool started on the card ran at 1-2 fps).
//! The card reads its vertex, index, meshlet and instance data in place over
//! the bus at every draw. Those buffers are final once placed: the loader
//! writes them, the title's CPU code never again. So each is copied once into
//! memory of ours on the card and the card is pointed at the copy, while the
//! title's CPU keeps its own bytes.
//!
//! **What the title does** (game_scarlett_master.exe 1.0.2.1, image
//! offsets, BLAKE3 b99f876b74d4a77f...; the title-side facts were first
//! found by the GPL-3.0 "larp" fork of VIctory, whose streamed "pieces" this
//! re-implements for unified memory). A buffer object
//! (`rage_gpu_buffer`): +0 its vtable, +8 the count (dword), +0xC the
//! stride (low 12 bits), +0xE the bind (1 vertex, 2 index, 4 constant, 0x80
//! unordered access), +0x18 the memory the CPU uses, +0x20 the resource
//! object, +0x38 the GPU address (for bind & 4 a constant-view record).
//! `gbuf_create_resource(buf, init)` (+0x6dc20) is the one writer of +0x18
//! and +0x38 for the buffers it makes and those placed in a streamed
//! resource: +0x38 is the memory moved from the pager's CPU window A
//! (+0x9e1dac0, size +0x9e1dac8) to its GPU window B (+0x9e1dad0). The GPU
//! reads +0x38 (views, the resource object's address); thirteen places
//! load +0x18 and give it to the root view setters, which move it from A to
//! B themselves.
//!
//! **What is done.** Detours (each prologue compared byte for byte, all or
//! none placed):
//! - after `gbuf_create_resource` returns true for memory it was given
//!   (`init+0x10`), lying in a pager window, for an object of the class of
//!   buffers placed in a streamed resource (vtable +0x61e0350) whose bind
//!   has no constant (4) or unordered-access (0x80) bit: `count x stride`
//!   bytes are copied from +0x18 into a copy here and +0x38 is the copy's
//!   address. +0x18 and the resource object stay as they were;
//! - the thirteen loads of +0x18 for the root view setters read +0x38
//!   instead (the same 4-5 bytes with 0x18 made 0x38: what the setters get
//!   is then the window-B address for every other buffer, which they leave
//!   as it is, and the copy for a copied one). `VICTORY_GEOMETRY_ON_CARD=views`
//!   leaves them alone (only views made from +0x38 read copies);
//! - `gbuf_uav_alias_slot_create_q` (+0x6eb570, an unordered-access buffer
//!   over another's memory): while it runs, a copied source's +0x18 names
//!   the copy, so what programs write through the alias is in the copy the
//!   draws read;
//! - the copy ends: `gbuf_release` (+0x4fafdb0, from every buffer class's
//!   destructor and for an object the title makes again) for its object;
//!   `xmem_stream_free_single_chunk_q` (+0x4f8eb60, a physical chunk) and
//!   `xmem_resource_map_release_q` (+0x4f8ea40, a map's physical chunks)
//!   for every copy whose bytes lie in what the pager takes back (objects
//!   whose headers are file data in a chunk are never released); a new
//!   creation of the same object. Its space is used again after
//!   [`REST_FRAMES`] frames and [`REST`]: lists recorded before may still
//!   read it. The space stays mapped whatever happens, so a late read gives
//!   other geometry, never a fault;
//! - `tex_lock` (+0x5121690) counts the locks of copied buffers (a write
//!   through one would not reach the copy: none is expected).
//!
//! **The copies** lie in memory of ours on the card (`crate::um::own_card`),
//! title addresses like any other: the card reads them where they are
//! (`crate::shadow` windows over them), the CPU writes them once through the
//! card's window. [`REGION`] bytes at a time, made as needed up to
//! `VICTORY_GEOMETRY_ON_CARD_MB` (default [`CAP_MB`]) and within the card's
//! room for title memory (`crate::um`: what the CPU reaches of the card's
//! memory less what is kept for the host), which they count against; never
//! given back. A copy is on [`UNIT`] bytes, placed first fit.
//!
//! The `stats: geometry on card` line, once a second: copies made and their
//! megabytes, copies alive and their megabytes, the regions' megabytes,
//! copies ended, buffers refused for want of room and for size, aliases
//! pointed at a copy, locks of copied buffers.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::{Relaxed,Acquire,Release}};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualProtect,
};

/// The copies' memory is made in regions of this size.
const REGION: usize = 128 << 20;
/// A copy's alignment and unit.
const UNIT: usize = 256;
/// The biggest buffer copied.
const BIGGEST: usize = 32 << 20;
/// The regions' megabytes at most, unless asked otherwise.
const CAP_MB: usize = 1024;
/// An ended copy's space is used again after so many frames begun and so
/// long, whichever is later.
const REST_FRAMES: u64 = 4;
const REST: Duration = Duration::from_millis(500);

/// The pager's windows and the placed buffers' vtable (image offsets).
const WINDOW_A: usize = 0x9e1_dac0;
const WINDOW_SIZE: usize = 0x9e1_dac8;
const WINDOW_B: usize = 0x9e1_dad0;
const PLACED_VTABLE: usize = 0x61e_0350;

/// A title function detoured: where, and its first whole instructions
/// (14 bytes or more, none RIP-relative or a branch), moved to its
/// trampoline.
struct Hook {
    name: &'static str,
    rva: usize,
    prologue: &'static [u8],
}

const CREATE: usize = 0;
const ALIAS: usize = 1;
const RELEASE: usize = 2;
const CHUNK: usize = 3;
const MAP: usize = 4;
const LOCK: usize = 5;

const HOOKS: [Hook; 6] = [
    Hook {
        name: "gbuf_create_resource",
        rva: 0x6_dc20,
        // push r15, r14, rsi, rdi, rbp, rbx; sub rsp, 0x98
        prologue: &[
            0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x98, 0x00, 0x00,
            0x00,
        ],
    },
    Hook {
        name: "gbuf_uav_alias_slot_create_q",
        rva: 0x6e_b570,
        // push r14, rsi, rdi, rbx; sub rsp, 0x78; vxorps xmm0, xmm0, xmm0;
        // mov rdi, rdx
        prologue: &[
            0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x78, 0xc5, 0xf8, 0x57, 0xc0, 0x48,
            0x89, 0xd7,
        ],
    },
    Hook {
        name: "gbuf_release",
        rva: 0x4fa_fdb0,
        // push rsi; sub rsp, 0x40; mov rax, [rcx+0x20]; mov rsi, rcx;
        // mov [rsp+0x20], rax
        prologue: &[
            0x56, 0x48, 0x83, 0xec, 0x40, 0x48, 0x8b, 0x41, 0x20, 0x48, 0x89, 0xce, 0x48, 0x89,
            0x44, 0x24, 0x20,
        ],
    },
    Hook {
        name: "xmem_stream_free_single_chunk_q",
        rva: 0x4f8_eb60,
        // sub rsp, 0x98; mov r9d, r8d; lea rax, [rsp+0x28]
        prologue: &[
            0x48, 0x81, 0xec, 0x98, 0x00, 0x00, 0x00, 0x45, 0x89, 0xc1, 0x48, 0x8d, 0x44, 0x24,
            0x28,
        ],
    },
    Hook {
        name: "xmem_resource_map_release_q",
        rva: 0x4f8_ea40,
        // push r15, r14, rsi, rdi, rbx; sub rsp, 0x20; mov rdi, rcx
        prologue: &[
            0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xcf,
        ],
    },
    Hook {
        name: "tex_lock",
        rva: 0x512_1690,
        // push r15, r14, r13, r12, rsi, rdi, rbp, rbx; sub rsp, 0x6f8
        prologue: &[
            0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81,
            0xec, 0xf8, 0x06, 0x00, 0x00,
        ],
    },
];

/// A load of +0x18 given to a root view setter, made a load of +0x38.
struct Load {
    rva: usize,
    old: &'static [u8],
}

const LOADS: [Load; 13] = [
    Load {
        rva: 0x3_3ef9,
        old: &[0x48, 0x8b, 0x50, 0x18],
    },
    Load {
        rva: 0x3_433e,
        old: &[0x49, 0x8b, 0x51, 0x18],
    },
    Load {
        rva: 0x9d_3995,
        old: &[0x48, 0x8b, 0x50, 0x18],
    },
    Load {
        rva: 0xef_5f6f,
        old: &[0x48, 0x8b, 0x50, 0x18],
    },
    Load {
        rva: 0x142_01c5,
        old: &[0x48, 0x8b, 0x56, 0x18],
    },
    Load {
        rva: 0x39d_b069,
        old: &[0x49, 0x8b, 0x57, 0x18],
    },
    Load {
        rva: 0x39d_b2f6,
        old: &[0x48, 0x8b, 0x57, 0x18],
    },
    Load {
        rva: 0x3a0_0efc,
        old: &[0x48, 0x8b, 0x50, 0x18],
    },
    Load {
        rva: 0x43c_5937,
        old: &[0x49, 0x8b, 0x54, 0x24, 0x18],
    },
    Load {
        rva: 0x4b9_5c27,
        old: &[0x48, 0x8b, 0x57, 0x18],
    },
    Load {
        rva: 0x4e9_6cbb,
        old: &[0x48, 0x8b, 0x50, 0x18],
    },
    Load {
        rva: 0x4f8_01c6,
        old: &[0x48, 0x8b, 0x50, 0x18],
    },
    Load {
        rva: 0x325_a33b,
        old: &[0x48, 0x8b, 0x50, 0x18],
    },
];

static BASE: AtomicUsize = AtomicUsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
static CAP: AtomicUsize = AtomicUsize::new(CAP_MB << 20);
static TRAMPOLINES: [AtomicUsize; 6] = [const { AtomicUsize::new(0) }; 6];
/// Copies alive: the release paths look no further while there are none.
static ALIVE: AtomicUsize = AtomicUsize::new(0);

/// Since the start: copies made, their bytes, copies ended, refused for
/// room, refused for size, aliases pointed at a copy, locks of copied
/// buffers, objects made again over a live copy.
static STATS: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];
/// The bytes of the buffers refused for room (what a bigger cap would hold).
const NO_ROOM_BYTES: usize = 8;
const MADE: usize = 0;
const MADE_BYTES: usize = 1;
const ENDED: usize = 2;
const NO_ROOM: usize = 3;
const TOO_BIG: usize = 4;
const ALIASED: usize = 5;
const LOCKED: usize = 6;
const MADE_AGAIN: usize = 7;

// Track all open/closed/replayable recordings, including those not yet
// submitted. HostList reset/recycle is after its last submission fence.
#[derive(Default)]
struct Recordings {
    next: u64,
    active: BTreeSet<u64>,
}
impl Recordings {
    fn open(&mut self) -> u64 {
        self.next = self.next.checked_add(1).expect("recording generation exhausted");
        self.active.insert(self.next);
        self.next
    }
    fn safe_through(&self)->u64 {
        self.active.first().map_or(self.next,|&old|old-1)
    }
    fn safe(&self, through: u64) -> bool {
        self.safe_through()>=through
    }
}
// Only completed contiguous recording epochs are published. Opening a
// new recording never moves the watermark backwards: it gets a new id.
static SAFE_THROUGH:AtomicU64=AtomicU64::new(0);
static RECORDINGS: Mutex<Recordings> = Mutex::new(Recordings { next:0,active:BTreeSet::new() });
fn recordings() -> std::sync::MutexGuard<'static,Recordings> {
    RECORDINGS.lock().unwrap_or_else(|e|e.into_inner())
}
fn fence_retire() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| asked().is_some()
        && std::env::var("VICTORY_GEOMETRY_FENCE_RETIRE").as_deref()==Ok("1"))
}
pub(crate) struct Recording(u64);
impl Recording {
    pub(crate) fn begin() -> Option<Self> {
        fence_retire().then(|| Self(recordings().open()))
    }
}
impl Drop for Recording {
    fn drop(&mut self) {
        let mut r=recordings();
        let was_oldest=r.active.first()==Some(&self.0);
        r.active.remove(&self.0);
        if was_oldest {SAFE_THROUGH.store(r.safe_through(),Release);}
    }
}

struct Resting {
    frame: u64,
    when: Instant,
    region: u32,
    first: u32,
    units: u32,
    through: Option<u64>,
}
impl Resting {
    fn ready(&self, frame:u64, now:Instant, oldest:Option<u64>) -> bool {
        if let Some(through)=self.through {
            oldest.is_none_or(|old|old>through)
        } else {
            frame.saturating_sub(self.frame)>=REST_FRAMES
                && now.saturating_duration_since(self.when)>=REST
        }
    }
}

struct Region {
    at: usize,
    /// Free units: first unit -> units, apart.
    free: BTreeMap<u32, u32>,
    /// No free run is longer than this (an upper bound: exact after a
    /// search that failed, raised by every give).
    largest: u32,
    // (minimum request, first address not previously ruled out)
    fit_hint: Option<(u32,u32)>,
}

impl Region {
    /// `n` units first fit, or `None` (cheaply when `n` exceeds `largest`).
    fn take(&mut self, n: u32) -> Option<u32> {
        if n > self.largest {
            return None;
        }
        static HINT:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let hint=*HINT.get_or_init(||std::env::var("VICTORY_GEOMETRY_ALLOC_HINT").as_deref()==Ok("1"));
        self.take_with_hint(n,hint)
    }

    fn take_with_hint(&mut self,n:u32,hint:bool)->Option<u32>{
        if n>self.largest {return None;}
        let start=if hint {self.fit_hint.filter(|&(minimum,_)|n>=minimum).map_or(0,|(_,start)|start)} else {0};
        let got=take_from(&mut self.free,n,start);
        if let Some(first)=got {
            // Allocations only shrink free runs; earlier failed runs cannot
            // become eligible for this or a larger request until a give.
            self.fit_hint=hint.then_some((n,first));
        } else {
            self.fit_hint=None;
            self.largest=self.free.values().copied().max().unwrap_or(0);
        }
        got
    }

    fn give(&mut self, first: u32, n: u32) {
        self.fit_hint=None;
        let run = give(&mut self.free, first, n);
        self.largest = self.largest.max(run);
    }
}

struct Held {
    region: u32,
    first: u32,
    units: u32,
    /// Where the system bytes lie: the offset in the pager's windows, and
    /// their length.
    offset: usize,
    len: usize,
    aliased: bool,
}

impl Held {
    fn address(&self, regions: &[Region]) -> usize {
        regions[self.region as usize].at + self.first as usize * UNIT
    }
}

#[derive(Default)]
struct State {
    regions: Vec<Region>,
    /// By buffer object.
    by_object: HashMap<usize, Held>,
    /// (window offset, object) -> end offset.
    by_offset: BTreeMap<(usize, usize), usize>,
    /// The longest system range alive (bounds the search by range).
    longest: usize,
    /// Ended copies' space: (frame, when, region, first unit, units).
    resting: VecDeque<Resting>,
    alias_quarantine_bytes: u64,
    /// No more regions can be made (the cap, or the card's room).
    full: bool,
    // a known budget refusal is not permanent: other title pools may retire
    budget_retry_frame:u64,
    budget_deferrals:u64,
    live_bytes: u64,
    release_epoch_locks: u64,
    release_epoch_retired: u64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// # Safety
/// `at` is readable for `T`.
unsafe fn get<T: Copy>(at: usize) -> T {
    unsafe { (at as *const T).read_unaligned() }
}

/// # Safety
/// `at` is writable for `T`.
unsafe fn put<T>(at: usize, value: T) {
    unsafe { (at as *mut T).write_unaligned(value) }
}

/// The pager's windows now: A's base, their size, B's base.
fn windows() -> (usize, usize, usize) {
    let base = BASE.load(Relaxed);
    // SAFETY: globals of the title's image (checked inside it at apply).
    unsafe {
        (
            get(base + WINDOW_A),
            get(base + WINDOW_SIZE),
            get(base + WINDOW_B),
        )
    }
}

/// `at`'s offset in the pager's windows, if it lies in one.
fn window_offset(at: usize) -> Option<usize> {
    let (a, size, b) = windows();
    if size == 0 {
        return None;
    }
    if at.wrapping_sub(a) < size {
        Some(at - a)
    } else if at.wrapping_sub(b) < size {
        Some(at - b)
    } else {
        None
    }
}

/// Frees `n` units at `first`, joined with free neighbours; the run's length.
fn give(free: &mut BTreeMap<u32, u32>, first: u32, n: u32) -> u32 {
    let (mut first, mut n) = (first, n);
    if let Some((&before, &len)) = free.range(..first).next_back()
        && before + len == first
    {
        free.remove(&before);
        first = before;
        n += len;
    }
    if let Some(&after) = free.get(&(first + n)) {
        free.remove(&(first + n));
        n += after;
    }
    free.insert(first, n);
    n
}

fn take(free: &mut BTreeMap<u32, u32>, n: u32) -> Option<u32> {
    take_from(free,n,0)
}

fn take_from(free:&mut BTreeMap<u32,u32>,n:u32,start:u32)->Option<u32>{
    let (&first,&len)=free.range(start..).find(|(_,len)|**len>=n)?;
    free.remove(&first);
    if len > n {
        free.insert(first + n, len - n);
    }
    Some(first)
}

impl State {
    /// What rested long enough is free again.
    fn settle(&mut self) {
        let Some(front)=self.resting.front() else{return;};
        if fence_retire(){
            // The retirement epoch was captured under the recording mutex;
            // this acquire observes only a completed prefix, never a guess.
            let oldest=SAFE_THROUGH.load(Acquire).checked_add(1);
            self.settle_at::<true>(0,front.when,oldest);
        }else{
            self.settle_at::<false>(crate::frame::current(),Instant::now(),None);
        }
    }

    fn settle_at<const COALESCE:bool>(&mut self,frame:u64,now:Instant,oldest:Option<u64>){
        while let Some(entry)=self.resting.front() {
            if !entry.ready(frame,now,oldest) { break; }
            let mut entry=self.resting.pop_front().unwrap();
            // Coalesce adjacent retired allocations before touching the free tree.
            // Never consume an unready entry, even when its address is adjacent.
            while COALESCE && let Some(next)=self.resting.front() {
                if next.region!=entry.region || !next.ready(frame,now,oldest) {
                    break;
                }
                if entry.first.checked_add(entry.units)==Some(next.first) {
                    entry.units+=next.units;
                } else if next.first.checked_add(next.units)==Some(entry.first) {
                    entry.first=next.first;
                    entry.units+=next.units;
                } else {
                    break;
                }
                self.resting.pop_front();
            }
            if let Some(r)=self.regions.get_mut(entry.region as usize) {
                r.give(entry.first,entry.units);
            }
        }
    }

    // Only retry a pre-allocation budget refusal. A failed allocation may
    // have reserved unusable memory; it must still latch the original stop.
    fn region_budget_ready(&mut self,frame:u64,check:impl FnOnce()->Option<bool>)->bool {
        if frame<self.budget_retry_frame{return false;}
        match check(){
            Some(true)=>{self.budget_retry_frame=0;true},
            Some(false)=>{
                self.budget_deferrals+=1;
                self.budget_retry_frame=frame.saturating_add(4);
                false
            },
            None=>{self.full=true;false},
        }
    }

    /// Space for `units`: (region, first unit), making a region if need be.
    fn room(&mut self, units: u32) -> Option<(u32, u32)> {
        for (i, r) in self.regions.iter_mut().enumerate() {
            if let Some(first) = r.take(units) {
                return Some((i as u32, first));
            }
        }
        if self.full {
            return None;
        }
        if (self.regions.len() + 1) * REGION > CAP.load(Relaxed) {
            self.full = true;
            tracing::info!(
                mb = self.regions.len() * REGION >> 20,
                "geometry on card: the copies' regions reached VICTORY_GEOMETRY_ON_CARD_MB; buffers that find no room stay read in place"
            );
            return None;
        }
        if fence_retire()&&!self.region_budget_ready(crate::frame::current(),||crate::um::geometry_card_budget(REGION)){
            return None;
        }
        let Some(at) = crate::um::own_card(REGION) else {
            self.full = true;
            tracing::info!(
                mb = self.regions.len() * REGION >> 20,
                "geometry on card: the card's room for title memory is taken; buffers that find no room stay read in place"
            );
            return None;
        };
        // (Not `units`: that is what was asked. Shadowing it here made every
        // new region's first copy take the whole region.)
        let whole = (REGION / UNIT) as u32;
        let mut free = BTreeMap::new();
        free.insert(0, whole);
        self.regions.push(Region {
            at,
            free,
            largest: whole,
            fit_hint:None,
        });
        tracing::info!(
            at = format_args!("{at:#x}"),
            regions = self.regions.len(),
            "geometry on card: a region of {} MB for copies",
            REGION >> 20
        );
        let i = self.regions.len() as u32 - 1;
        self.regions[i as usize].take(units).map(|first| (i, first))
    }

    /// `object`'s copy ends; its space rests.
    fn end(&mut self, object: usize) -> bool {
        self.end_at(object, None)
    }

    fn end_at(&mut self, object: usize, batch_epoch: Option<u64>) -> bool {
        let Some(copy) = self.by_object.remove(&object) else {
            return false;
        };
        self.by_offset.remove(&(copy.offset, object));
        if fence_retire() && copy.aliased {
            // Alias destruction is not tracked by the title hook. Never
            // recycle this generation on a guessed date; the cap still holds.
            self.alias_quarantine_bytes += u64::from(copy.units)*UNIT as u64;
        } else {
            if batch_epoch.is_some() { self.release_epoch_retired+=1; }
            self.resting.push_back(Resting {
                frame:crate::frame::current(),when:Instant::now(),
                region:copy.region,first:copy.first,units:copy.units,
                through:batch_epoch.or_else(|| fence_retire().then(|| recordings().next)),
            });
        }
        self.live_bytes -= copy.len as u64;
        ALIVE.fetch_sub(1, Relaxed);
        STATS[ENDED].fetch_add(1, Relaxed);
        true
    }

    /// The copies whose system bytes meet window offsets `[a, b)` end.
    fn end_meeting(&mut self, a: usize, b: usize) {
        self.end_meeting_at(a,b,None);
    }

    fn end_meeting_at(&mut self, a:usize,b:usize,epoch:Option<u64>){
        let from = a.saturating_sub(self.longest);
        let hit: Vec<usize> = self
            .by_offset
            .range((from, 0)..(b, 0))
            .filter(|(_, end)| **end > a)
            .map(|(&(_, object), _)| object)
            .collect();
        // A single chunk may invalidate several copies. Share the same
        // recording epoch just as for a multi-chunk map release.
        if epoch.is_none() && hit.len()>1 && fence_retire() {
            let active=recordings();
            self.release_epoch_locks+=1;
            let epoch=active.next;
            for object in hit { self.end_at(object,Some(epoch)); }
            drop(active);
        } else {
            for object in hit { self.end_at(object,epoch); }
        }
    }

    // State is held by the caller; prevent new recordings while all ranges
    // of this one map release are removed. A single completed-prefix epoch
    // then protects every non-aliased generation, even overlapping chunks.
    fn end_meeting_batch(&mut self,ranges:&[(usize,usize)]){
        debug_assert!(fence_retire());
        let active=recordings();
        let epoch=active.next;
        self.release_epoch_locks+=1;
        for &(a,b) in ranges {
            self.end_meeting_at(a,b,Some(epoch));
        }
        drop(active);
    }
}

/// After `gbuf_create_resource` made `buf` over memory it was given.
///
/// # Safety
/// `buf` is the live buffer object the title passed.
unsafe fn created(buf: usize) {
    // SAFETY: by the contract, throughout.
    let (vtable, bind, len, memory, gpu) = unsafe {
        (
            get::<usize>(buf),
            get::<u16>(buf + 0xe),
            get::<u32>(buf + 8) as usize * (get::<u16>(buf + 0xc) & 0xfff) as usize,
            get::<usize>(buf + 0x18),
            get::<usize>(buf + 0x38),
        )
    };
    if vtable != BASE.load(Relaxed) + PLACED_VTABLE || bind & 0x84 != 0 || len == 0 {
        return;
    }
    let Some(offset) = window_offset(memory) else {
        return;
    };
    // The title gave the card the memory's window-B address.
    let (_, _, b) = windows();
    if gpu != b + offset {
        return;
    }
    if len > BIGGEST {
        STATS[TOO_BIG].fetch_add(1, Relaxed);
        return;
    }
    let units = len.div_ceil(UNIT) as u32;
    // Keep an epoch alive across the initial CPU write and GPU address
    // publication so retirement cannot recycle the bytes during the copy.
    let _publication=Recording::begin();
    let copy = {
        let mut guard = state();
        let s = guard.get_or_insert_with(State::default);
        s.settle();
        if s.end(buf) {
            STATS[MADE_AGAIN].fetch_add(1, Relaxed);
        }
        let Some((region, first)) = s.room(units) else {
            STATS[NO_ROOM].fetch_add(1, Relaxed);
            STATS[NO_ROOM_BYTES].fetch_add(len as u64, Relaxed);
            return;
        };
        let held = Held {
            region,
            first,
            units,
            offset,
            len,
            aliased:false,
        };
        let at = held.address(&s.regions);
        s.by_offset.insert((offset, buf), offset + len);
        s.longest = s.longest.max(len);
        s.live_bytes += len as u64;
        s.by_object.insert(buf, held);
        ALIVE.fetch_add(1, Relaxed);
        at
    };
    // SAFETY: the title's bytes at +0x18 (its CPU reads them there), `len`
    // long; the copy's space is ours and as long.
    unsafe {
        std::ptr::copy_nonoverlapping(memory as *const u8, copy as *mut u8, len);
        put::<usize>(buf + 0x38, copy);
    }
    STATS[MADE].fetch_add(1, Relaxed);
    STATS[MADE_BYTES].fetch_add(len as u64, Relaxed);
}

/// `object`'s copy, if it has one.
fn copy_of(object: usize) -> Option<usize> {
    if ALIVE.load(Relaxed) == 0 {
        return None;
    }
    let guard = state();
    let s = guard.as_ref()?;
    s.by_object.get(&object).map(|c| c.address(&s.regions))
}

fn trampoline(i: usize) -> usize {
    TRAMPOLINES[i].load(Relaxed)
}

extern "system" fn create(buf: usize, init: usize) -> u64 {
    // SAFETY: the original function's first instructions and the rest of it.
    let original: extern "system" fn(usize, usize) -> u64 =
        unsafe { std::mem::transmute(trampoline(CREATE)) };
    // SAFETY: the initial data the title passed, if any.
    let given = init != 0 && unsafe { get::<u64>(init + 0x10) } != 0;
    let ok = original(buf, init);
    if ok & 0xff != 0 && given {
        // SAFETY: the object the title passed, made.
        unsafe { created(buf) };
    }
    ok
}

extern "system" fn alias(slot: usize, key: u64, source: usize) -> u64 {
    // SAFETY: as above.
    let original: extern "system" fn(usize, u64, usize) -> u64 =
        unsafe { std::mem::transmute(trampoline(ALIAS)) };
    // SAFETY: the source the title passed: +0x10 its buffer object or null.
    let buffer = unsafe { get::<usize>(source + 0x10) };
    let copy = if buffer!=0 && fence_retire() {
        let mut guard=state();
        guard.as_mut().and_then(|s|{
            let c=s.by_object.get_mut(&buffer)?;
            c.aliased=true;
            Some(c.address(&s.regions))
        })
    } else { (buffer != 0).then(|| copy_of(buffer)).flatten() };
    let Some(copy) = copy else {
        return original(slot, key, source);
    };
    STATS[ALIASED].fetch_add(1, Relaxed);
    // SAFETY: the live buffer object; its memory names the copy for the call.
    unsafe {
        let memory = get::<usize>(buffer + 0x18);
        put::<usize>(buffer + 0x18, copy);
        let made = original(slot, key, source);
        put::<usize>(buffer + 0x18, memory);
        made
    }
}

extern "system" fn release(buf: usize) -> u64 {
    // SAFETY: as above.
    let original: extern "system" fn(usize) -> u64 =
        unsafe { std::mem::transmute(trampoline(RELEASE)) };
    if ALIVE.load(Relaxed) != 0
        && let Some(s) = state().as_mut()
    {
        s.end(buf);
    }
    original(buf)
}

/// Copies whose bytes meet `[at, at + len)` end (the pager takes it back).
fn taken_back(at: usize, len: usize) {
    if ALIVE.load(Relaxed) == 0 || len == 0 {
        return;
    }
    let Some(offset) = window_offset(at) else {
        return;
    };
    if let Some(s) = state().as_mut() {
        s.end_meeting(offset, offset + len);
    }
}

extern "system" fn chunk_freed(address: usize, size: usize, physical: u64) -> u64 {
    // SAFETY: as above.
    let original: extern "system" fn(usize, usize, u64) -> u64 =
        unsafe { std::mem::transmute(trampoline(CHUNK)) };
    if physical & 0xff != 0 {
        taken_back(address, size);
    }
    original(address, size, physical)
}

extern "system" fn map_released(manager: usize, map: usize) -> u64 {
    // SAFETY: as above.
    let original: extern "system" fn(usize, usize) -> u64 =
        unsafe { std::mem::transmute(trampoline(MAP)) };
    if ALIVE.load(Relaxed) != 0 && map != 0 {
        // SAFETY: the map the title passed: byte +0 its virtual chunks,
        // +1 its physical ones, chunks of 24 bytes {source, destination,
        // size} from +16, the physical after the virtual.
        unsafe {
            let (virtual_, physical) = (get::<u8>(map) as usize, get::<u8>(map + 1) as usize);
            if fence_retire() && (2..=32).contains(&physical) {
                let mut ranges=[(0usize,0usize);32];
                let mut count=0;
                for i in virtual_..virtual_+physical {
                    let chunk=map+16+24*i;
                    let len=get::<usize>(chunk+16);
                    if len!=0 && let Some(a)=window_offset(get::<usize>(chunk+8))
                        && let Some(b)=a.checked_add(len) {
                        ranges[count]=(a,b);
                        count+=1;
                    }
                }
                if count!=0 && let Some(s)=state().as_mut(){
                    s.end_meeting_batch(&ranges[..count]);
                }
            } else {
                for i in virtual_..virtual_ + physical {
                    let chunk = map + 16 + 24 * i;
                    taken_back(get::<usize>(chunk + 8), get::<usize>(chunk + 16));
                }
            }
        }
    }
    original(manager, map)
}

extern "system" fn lock(lock: usize) -> u64 {
    // SAFETY: as above.
    let original: extern "system" fn(usize) -> u64 =
        unsafe { std::mem::transmute(trampoline(LOCK)) };
    if ALIVE.load(Relaxed) != 0 {
        // SAFETY: the lock the title passed: +0x30 its resource.
        let resource = unsafe { get::<usize>(lock + 0x30) };
        if copy_of(resource).is_some() {
            STATS[LOCKED].fetch_add(1, Relaxed);
        }
    }
    original(lock)
}

fn jump(to: usize) -> [u8; 14] {
    let mut j = [0xff, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    j[6..].copy_from_slice(&(to as u64).to_le_bytes());
    j
}

/// Writes `bytes` over title code at `at`.
///
/// # Safety
/// `at` is code of the image, `bytes.len()` long, which no thread runs.
unsafe fn write_code(at: usize, bytes: &[u8]) -> bool {
    let mut old = 0;
    // SAFETY: by the contract.
    unsafe {
        if VirtualProtect(
            at as *const _,
            bytes.len(),
            PAGE_EXECUTE_READWRITE,
            &mut old,
        ) == 0
        {
            return false;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len());
        VirtualProtect(at as *const _, bytes.len(), old, &mut old);
    }
    true
}

/// `VICTORY_GEOMETRY_ON_CARD`: `1` (copies, root views read them too) or
/// `views` (copies, root view loads left alone); anything else is off.
fn asked() -> Option<bool> {
    match std::env::var("VICTORY_GEOMETRY_ON_CARD").ok()?.trim() {
        "1" | "on" => Some(true),
        "views" => Some(false),
        _ => None,
    }
}

/// Places the detours and load changes when `VICTORY_GEOMETRY_ON_CARD` asks,
/// all or none (said which).
///
/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its
/// code yet.
pub unsafe fn apply_asked(base: usize, size: usize) {
    let Some(loads) = asked() else {
        return;
    };
    if let Some(mb) = std::env::var("VICTORY_GEOMETRY_ON_CARD_MB")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
    {
        CAP.store(mb.max(REGION >> 20) << 20, Relaxed);
    }
    // SAFETY: inside the image (checked by each caller of `bytes`).
    let bytes =
        |rva: usize, n: usize| unsafe { std::slice::from_raw_parts((base + rva) as *const u8, n) };
    let fits = |rva: usize, n: usize| rva.checked_add(n).is_some_and(|end| end <= size);
    if ![WINDOW_A, WINDOW_SIZE, WINDOW_B, PLACED_VTABLE]
        .iter()
        .all(|&rva| fits(rva, 8))
    {
        tracing::warn!("geometry on card: the image is too small for this build's offsets; off");
        return;
    }
    if let Some(h) = HOOKS.iter().find(|h| {
        h.prologue.len() < 14
            || !fits(h.rva, h.prologue.len())
            || bytes(h.rva, h.prologue.len()) != h.prologue
    }) {
        tracing::warn!(
            site = format_args!("{:#x}", h.rva),
            name = h.name,
            "geometry on card: not the code expected (another build?); off"
        );
        return;
    }
    if loads
        && let Some(l) = LOADS
            .iter()
            .find(|l| !fits(l.rva, l.old.len()) || bytes(l.rva, l.old.len()) != l.old)
    {
        tracing::warn!(
            site = format_args!("{:#x}", l.rva),
            "geometry on card: a root view load is not the code expected (another build?); off"
        );
        return;
    }
    // Trampolines: each hook's prologue, then a jump back after it.
    // SAFETY: fresh memory of ours.
    let page = unsafe {
        VirtualAlloc(
            std::ptr::null(),
            4096,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        )
    } as usize;
    if page == 0 {
        tracing::warn!("geometry on card: no memory for trampolines; off");
        return;
    }
    for (i, h) in HOOKS.iter().enumerate() {
        let t = page + i * 64;
        // SAFETY: 64 bytes of our page each; a prologue is at most 19 bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(h.prologue.as_ptr(), t as *mut u8, h.prologue.len());
            let back = jump(base + h.rva + h.prologue.len());
            std::ptr::copy_nonoverlapping(
                back.as_ptr(),
                (t + h.prologue.len()) as *mut u8,
                back.len(),
            );
        }
        TRAMPOLINES[i].store(t, Relaxed);
    }
    BASE.store(base, Relaxed);
    ON.store(true, Relaxed);
    let targets: [usize; 6] = [
        create as extern "system" fn(usize, usize) -> u64 as usize,
        alias as extern "system" fn(usize, u64, usize) -> u64 as usize,
        release as extern "system" fn(usize) -> u64 as usize,
        chunk_freed as extern "system" fn(usize, usize, u64) -> u64 as usize,
        map_released as extern "system" fn(usize, usize) -> u64 as usize,
        lock as extern "system" fn(usize) -> u64 as usize,
    ];
    for (h, &to) in HOOKS.iter().zip(&targets) {
        let mut patch = h.prologue.to_vec();
        patch.fill(0x90);
        patch[..14].copy_from_slice(&jump(to));
        // SAFETY: compared above; nothing runs yet.
        if !unsafe { write_code(base + h.rva, &patch) } {
            // A half-placed set would end copies nobody tracks: stop here.
            panic!(
                "geometry on card: {} at {:#x} could not be written after it was compared",
                h.name, h.rva
            );
        }
    }
    if loads {
        for l in &LOADS {
            let mut new = l.old.to_vec();
            if let Some(last) = new.last_mut() {
                *last = 0x38;
            }
            // SAFETY: as above.
            if !unsafe { write_code(base + l.rva, &new) } {
                panic!(
                    "geometry on card: the load at {:#x} could not be written after it was compared",
                    l.rva
                );
            }
        }
    }
    tracing::info!(
        root_view_loads = loads,
        cap_mb = CAP.load(Relaxed) >> 20,
        "geometry on card (VICTORY_GEOMETRY_ON_CARD): streamed buffers placed from now on are read from copies on the card"
    );
}

/// The `stats: geometry on card` line (since the start; alive now).
pub(crate) fn line() {
    if !ON.load(Relaxed) {
        return;
    }
    let (regions, live_bytes, resting, free_units, largest_units) =
        state().as_ref().map_or((0, 0, 0, 0u64, 0u32), |s| {
            let free = s
                .regions
                .iter()
                .flat_map(|r| r.free.values())
                .map(|&n| u64::from(n))
                .sum();
            let largest = s
                .regions
                .iter()
                .flat_map(|r| r.free.values())
                .copied()
                .max()
                .unwrap_or(0);
            (
                s.regions.len(),
                s.live_bytes,
                s.resting.len(),
                free,
                largest,
            )
        });
    let active_recordings=recordings().active.len();
    let (alias_quarantine_mb,retired_bytes,budget_deferrals,budget_retry_frame,release_epoch_locks,release_epoch_retired)=state().as_ref()
        .map_or((0,0,0,0,0,0),|s|(
            s.alias_quarantine_bytes>>20,
            s.resting.iter().map(|r|u64::from(r.units)*UNIT as u64).sum::<u64>(),
            s.budget_deferrals,s.budget_retry_frame,s.release_epoch_locks,s.release_epoch_retired
        ));
    let s = |i: usize| STATS[i].load(Relaxed);
    tracing::info!(
        target: "stats",
        copied = s(MADE),
        copied_mb = s(MADE_BYTES) >> 20,
        alive = ALIVE.load(Relaxed),
        alive_mb = live_bytes >> 20,
        regions_mb = regions * REGION >> 20,
        ended = s(ENDED),
        resting,
        fence_retire = fence_retire(),
        active_recordings,
        alias_quarantine_mb,
        retired_bytes,
        budget_deferrals,
        budget_retry_frame,
        release_epoch_locks,
        release_epoch_retired,
        free_mb = free_units * UNIT as u64 >> 20,
        largest_free_kb = u64::from(largest_units) * UNIT as u64 >> 10,
        refused_room = s(NO_ROOM),
        refused_room_mb = s(NO_ROOM_BYTES) >> 20,
        refused_size = s(TOO_BIG),
        made_again = s(MADE_AGAIN),
        aliased = s(ALIASED),
        locked = s(LOCKED),
        "geometry on card"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_card_budget_recovers_without_retrying_allocation_failure(){
        let mut s=State::default();
        assert!(!s.region_budget_ready(10,||Some(false)));
        assert!(!s.full);
        assert!(!s.region_budget_ready(11,||panic!("backoff must not query")));
        assert!(!s.region_budget_ready(13,||panic!("backoff must not query")));
        assert!(s.region_budget_ready(14,||Some(true)));
        assert_eq!(s.budget_deferrals,1);
        assert_eq!(s.budget_retry_frame,0);
        assert!(!s.region_budget_ready(15,||None));
        assert!(s.full);
    }

    #[test]
    fn retirement_requires_every_older_recording_not_just_elapsed_time() {
        let mut active=Recordings::default();
        let a=active.open();
        let b=active.open();
        let now=Instant::now();
        let retired=Resting {frame:1,when:now,region:0,first:0,units:4,through:Some(active.next)};
        let c=active.open();
        assert!(!retired.ready(100000,now+Duration::from_secs(60),active.active.first().copied()));
        active.active.remove(&b);
        assert!(!retired.ready(100000,now+Duration::from_secs(60),active.active.first().copied()));
        active.active.remove(&a);
        assert!(active.safe(b));
        assert!(retired.ready(1,now,active.active.first().copied()));
        assert!(active.active.contains(&c));
        let old=Resting {through:None,..retired};
        assert!(!old.ready(5,now,Some(c)));
        assert!(old.ready(5,now+REST,Some(c)));
    }

    // The test uses a real recorded GPU reader and the production arena
    // free-list. The modelled address belongs to the test's shared backing,
    // not the game's placement hooks or a physical BAR allocation.
    #[test]
    #[ignore="requires WARP and recording retirement enabled"]
    fn geometry_recording_replay_retains_released_generation(){
        assert!(fence_retire());
        let host=crate::host::host().expect("WARP host");
        let (source,src)=host.shared_buffer(4096).unwrap();
        let (back,dst)=host.shared_buffer(4096).unwrap();
        unsafe{std::ptr::write_bytes(src,0x39,4096);}
        let list=host.new_list().unwrap();
        unsafe{list.list.CopyBufferRegion(&back,0,&source,0,4096);}
        list.close();
        let now=Instant::now();
        let through=recordings().next;
        let mut state=State::default();
        state.regions.push(Region{at:src as usize,free:BTreeMap::new(),largest:0,fit_hint:None});
        state.full=true;
        // Two real reader-backed generations, and one quarantined alias.
        for (object,first,units,aliased) in [(1usize,0u32,8u32,false),(2,8,8,false),(3,16,1,true)] {
            let offset=first as usize*UNIT;
            let len=units as usize*UNIT;
            state.by_offset.insert((offset,object),offset+len);
            state.by_object.insert(object,Held{region:0,first,units,offset,len,aliased});
            state.longest=state.longest.max(len);
            state.live_bytes+=len as u64;
            ALIVE.fetch_add(1,Relaxed);
        }
        state.end_meeting_batch(&[(0,2048),(1024,4096),(4096,4352)]);
        assert_eq!(state.release_epoch_locks,1);
        assert_eq!(state.release_epoch_retired,2);
        assert!(state.by_object.is_empty() && state.by_offset.is_empty());
        assert_eq!(state.live_bytes,0);
        assert_eq!(state.alias_quarantine_bytes,UNIT as u64);
        assert_eq!(state.resting.len(),2,"overlap must not retire twice");
        assert!(state.resting.iter().all(|r|r.through.is_some_and(|e|e>=through)));
        println!("GEOMETRY_OWNER_MAP_BATCH_EXACT ranges=3 retired=2 aliases=1");
        let settle=|s:&mut State|{
            s.settle_at::<true>(100,now+Duration::from_secs(60),SAFE_THROUGH.load(Acquire).checked_add(1));
        };
        settle(&mut state);
        assert!(state.room(16).is_none(),"unsubmitted recording retains its generation");
        for _ in 0..2{
            host.execute(&[&list]);
            assert!(unsafe{std::slice::from_raw_parts(dst,4096)}.iter().all(|&b|b==0x39));
            settle(&mut state);
            assert!(state.room(16).is_none(),"completed but replayable recording retains generation");
        }
        list.reset();
        settle(&mut state);
        assert_eq!(state.room(16),Some((0,0)),"actual reset after fence permits reuse");
        println!("GEOMETRY_OWNER_REPLAY_EXACT replays=2 bytes=4096");
        // Re-record a real reader over the same reclaimed allocations.
        unsafe{list.list.CopyBufferRegion(&back,0,&source,0,4096);}
        list.close();
        for (object,first) in [(4usize,0u32),(5,8)] {
            let offset=first as usize*UNIT;
            let len=8*UNIT;
            state.by_offset.insert((offset,object),offset+len);
            state.by_object.insert(object,Held{region:0,first,units:8,offset,len,aliased:false});
            state.live_bytes+=len as u64;
            ALIVE.fetch_add(1,Relaxed);
        }
        state.end_meeting(0,3072);
        assert_eq!(state.release_epoch_locks,2);
        assert_eq!(state.release_epoch_retired,4);
        assert_eq!(state.resting.len(),2);
        settle(&mut state);
        assert!(state.room(16).is_none());
        host.execute(&[&list]);
        assert!(unsafe{std::slice::from_raw_parts(dst,4096)}.iter().all(|&b|b==0x39));
        settle(&mut state);
        assert!(state.room(16).is_none());
        list.reset();
        settle(&mut state);
        assert_eq!(state.room(16),Some((0,0)));
        println!("GEOMETRY_OWNER_CHUNK_EPOCH_EXACT locks=1 retired=2 replays=1 bytes=4096");
    }

    #[test]
    fn geometry_owner_incremental_arena_pressure(){
        // Same free-list and release queue, controlled frame/fence ages.
        // Throughput here is allocator model CPU cost, not PCIe/GPU time.
        for cap_mb in [128u64,512,1024] {
            for block in 0..8 {
                let order=if block%2==0{[false,true,true,false]}else{[true,false,false,true]};
                for (pos,fence) in order.into_iter().enumerate(){
                    let now=Instant::now();
                    let mut state=State::default();
                    let whole=(REGION/UNIT) as u32;
                    for i in 0..cap_mb/128{
                        state.regions.push(Region{at:i as usize*REGION,free:BTreeMap::from([(0,whole)]),largest:whole,fit_hint:None});
                    }
                    state.full=true;
                    let units=((8<<20)/UNIT) as u32;
                    let mut refused=0;
                    let mut admitted=0;
                    let started=Instant::now();
                    // 8MiB placements released after recording, two frames
                    // of outstanding readers. Legacy rest is 500ms/4 frames.
                    for frame in 0..60u64{
                        let oldest=Some(frame.saturating_sub(2)+1);
                        if fence {state.settle_at::<true>(frame,now+Duration::from_millis(frame*16),oldest);}
                        else {state.settle_at::<false>(frame,now+Duration::from_millis(frame*16),oldest);}
                        for _ in 0..8{
                            if let Some((region,first))=state.room(units){
                                admitted+=1;
                                state.resting.push_back(Resting{frame,when:now+Duration::from_millis(frame*16),
                                    region,first,units,through:fence.then_some(frame+1)});
                            }else{refused+=1;}
                        }
                    }
                    assert_eq!(admitted+refused,480);
                    println!("GEOMETRY_OWNER_ARENA cap_mb={cap_mb} block={block} pos={pos} fence={} admitted={admitted} refused={refused} ns={}",u32::from(fence),started.elapsed().as_nanos());
                }
            }
        }
    }

    #[test]
    fn recording_watermark_never_advances_past_earlier_live_reader(){
        let mut r=Recordings::default();
        let a=r.open();
        let b=r.open();
        let c=r.open();
        assert_eq!(r.safe_through(),0);
        r.active.remove(&b);
        assert_eq!(r.safe_through(),0);
        r.active.remove(&a);
        assert_eq!(r.safe_through(),c-1);
        r.active.remove(&c);
        assert_eq!(r.safe_through(),c);
        let d=r.open();
        assert_eq!(r.safe_through(),d-1);
    }

    #[test]
    fn geometry_owner_equal_admission_cost(){
        // Identical requests, admitted placements and bytes across all
        // arms. Four cohorts spaced beyond the legacy retirement delay.
        // 0 = original #611; 1 = epoch, old per-range give; 2 = epoch/coalesced.
        for cap_mb in [128u64,512,1024] {
            let per_frame=(cap_mb/8/8) as usize;
            for block in 0..8 {
                let order=if block%2==0{[0,1,2,2,1,0]}else{[2,1,0,0,1,2]};
                for (pos,mode) in order.into_iter().enumerate(){
                    let now=Instant::now();
                    let mut state=State::default();
                    let whole=(REGION/UNIT) as u32;
                    for i in 0..cap_mb/128{
                        state.regions.push(Region{at:i as usize*REGION,free:BTreeMap::from([(0,whole)]),largest:whole,fit_hint:None});
                    }
                    state.full=true;
                    let units=((8<<20)/UNIT) as u32;
                    let mut admitted=0;
                    let mut requested=0;
                    let began=Instant::now();
                    for frame in 0..160u64 {
                        let time=now+Duration::from_millis(frame*16);
                        let oldest=Some(frame.saturating_sub(2)+1);
                        if mode==2{state.settle_at::<true>(frame,time,oldest);}
                        else{state.settle_at::<false>(frame,time,oldest);}
                        if frame%40>=8{continue;}
                        for _ in 0..per_frame{
                            requested+=1;
                            let (region,first)=state.room(units).expect("equal admission");
                            admitted+=1;
                            state.resting.push_back(Resting{frame,when:time,region,first,units,through:(mode!=0).then_some(frame+1)});
                        }
                    }
                    assert_eq!(admitted,requested);
                    assert_eq!(admitted,per_frame*32);
                    println!("GEOMETRY_OWNER_EQUAL cap_mb={cap_mb} block={block} pos={pos} mode={mode} admitted={admitted} requested={requested} bytes={} ns={}",admitted as u64*(8<<20),began.elapsed().as_nanos());
                }
            }
        }
    }

    #[test]
    fn retired_adjacent_ranges_coalesce_without_consuming_live_reader() {
        let now=Instant::now();
        let mut s=State::default();
        s.regions.push(Region{at:0,free:BTreeMap::new(),largest:0,fit_hint:None});
        s.full=true;
        for (first,through) in [(0,1),(4,1),(8,2),(12,2)] {
            s.resting.push_back(Resting{frame:0,when:now,region:0,first,units:4,through:Some(through)});
        }
        s.settle_at::<true>(0,now,Some(2));
        assert_eq!(s.resting.len(),2);
        assert_eq!(s.room(8),Some((0,0)));
        assert_eq!(s.room(1),None);
        s.settle_at::<true>(0,now,Some(3));
        assert_eq!(s.room(8),Some((0,8)));
        assert_eq!(s.room(1),None);
    }

    #[test]
    fn free_units_join_and_split() {
        let mut free = BTreeMap::new();
        free.insert(0, 100);
        assert_eq!(take(&mut free, 10), Some(0));
        assert_eq!(take(&mut free, 20), Some(10));
        give(&mut free, 0, 10);
        assert_eq!(take(&mut free, 15), Some(30));
        give(&mut free, 10, 20);
        // 0..30 joined again, 45.. free.
        assert_eq!(free.get(&0), Some(&30));
        give(&mut free, 30, 15);
        assert_eq!(free.len(), 1);
        assert_eq!(free.get(&0), Some(&100));
    }

    /// A new region's first copy takes what it asks, not the region (the
    /// bug of a10f27c: 8 copies filled 8 regions), and later ones fit beside.
    #[test]
    fn a_region_holds_many_copies() {
        let whole = (REGION / UNIT) as u32;
        let mut free = BTreeMap::new();
        free.insert(0, whole);
        let mut r = Region {
            at: 0,
            free,
            largest: whole,
            fit_hint:None,
        };
        assert_eq!(r.take(4), Some(0));
        assert_eq!(r.take(4), Some(4));
        assert_eq!(r.take(whole), None);
        assert_eq!(r.largest, whole - 8);
        r.give(0, 4);
        assert_eq!(r.take(whole - 8), Some(8));
        assert_eq!(r.take(5), None);
        assert_eq!(r.largest, 4);
        assert_eq!(r.take(4), Some(0));
    }

    #[test]
    fn allocation_hint_preserves_first_fit_after_smaller_requests_and_gives(){
        let free=BTreeMap::from([(0,2),(4,3),(10,32),(48,16)]);
        let mut baseline=Region{at:0,free:free.clone(),largest:32,fit_hint:None};
        let mut candidate=Region{at:0,free,largest:32,fit_hint:None};
        for n in [8,8,4,12,2,1,16,6] {
            assert_eq!(baseline.take_with_hint(n,false),candidate.take_with_hint(n,true));
            assert_eq!(baseline.free,candidate.free);
        }
        // Freeing an earlier run must invalidate the cursor.
        baseline.give(10,8);
        candidate.give(10,8);
        for n in [4,4,2,8] {
            assert_eq!(baseline.take_with_hint(n,false),candidate.take_with_hint(n,true));
            assert_eq!(baseline.free,candidate.free);
        }
    }

    #[test]
    fn prologues_are_long_enough() {
        assert!(
            HOOKS
                .iter()
                .all(|h| h.prologue.len() >= 14 && h.prologue.len() <= 50)
        );
        assert!(LOADS.iter().all(|l| l.old.last() == Some(&0x18)));
    }
}
