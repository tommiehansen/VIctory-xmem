//! Memory `allocate_upload` (`list.rs`) hands out: the title's CPU writes
//! it and its shaders read it at the same address (the structure builder's
//! instance descriptions lie there).
//!
//! The console's GPU addresses have 40 bits, and a translated shader that
//! reads by address has no more (`victory_shader`'s `Lower::memory`): memory
//! from the process heap lies above 2^40 and was read at another address, as
//! zeros. So this memory is taken in blocks of 64 KiB out of arenas in
//! [4 GiB, 2^37), as upstream VIctory 0f637570 and 6d021fe3 place it (there
//! an allocation of its own each). An arena is a title buffer to the host
//! copies ([`crate::shadow`]) and lives as long as the process: the directory
//! of memory by address ([`crate::memory`]) keeps the copy it found at an
//! address for good, so the same addresses must stay the same copy.

use std::sync::{Arc, Mutex, Weak};
use std::collections::BTreeMap;

pub(crate) fn semantic() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_SEMANTIC_UPLOAD_HEAP").as_deref() == Ok("1"))
}

/// What blocks are cut on: a page of the directory of memory by address.
const BLOCK: usize = 64 << 10;
/// An arena's size, if one request does not need more.
const ARENA: usize = 4 << 20;

struct Arena {
    at: usize,
    /// Per block whether it is handed out.
    taken: Vec<bool>,
    /// Per block whether a request's memory starts there.
    first: Vec<bool>,
    generations: BTreeMap<usize, Weak<Generation>>,
}

static ARENAS: Mutex<Vec<Arena>> = Mutex::new(Vec::new());

/// Upload memory of one request, zeroed, given back when dropped: its
/// address and bytes.
pub(crate) struct Upload(usize, usize, Option<Arc<Generation>>);

/// One allocation identity. A reader recorded in another list can keep it
/// alive after the allocating list has gone away.
pub(crate) struct Generation {
    at: usize,
    len: usize,
}
impl Drop for Generation {
    fn drop(&mut self) { release(self.at,self.len); }
}

/// Pin all live allocations touched by a recorded reader. The allocation
/// identity stays distinct even when the arena address is recycled later.
pub(crate) fn pin(address: usize, len: usize) -> Vec<Arc<Generation>> {
    if !semantic() || len == 0 { return Vec::new(); }
    let end = address.saturating_add(len);
    let arenas = ARENAS.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    for arena in arenas.iter().filter(|a| a.at < end && address < a.at + a.taken.len()*BLOCK) {
        // Allocations do not overlap. Only one predecessor can intersect.
        let prior = arena.generations.range(..address).next_back();
        for (_, generation) in prior.into_iter().chain(arena.generations.range(address..end)) {
            if let Some(g) = generation.upgrade() {
                // Drop outside the arena lock: it may be the last owner.
                out.push(g);
            }
        }
    }
    drop(arenas);
    out.retain(|g| address < g.at.saturating_add(g.len.max(1)) && g.at < end);
    out
}

/// The first place of `n` free blocks side by side.
fn gap(taken: &[bool], n: usize) -> Option<usize> {
    let mut free = 0;
    for (i, &t) in taken.iter().enumerate() {
        free = if t { 0 } else { free + 1 };
        if free == n {
            return Some(i + 1 - n);
        }
    }
    None
}

/// Fresh zeroed memory in [4 GiB, 2^37) (where the directory of memory by
/// address reaches, `MEMORY_PAGES`), write-watched as the title's own
/// pools are (copies then take only written pages).
pub(crate) fn reserve(len: usize) -> Option<usize> {
    use windows_sys::Win32::System::Memory::{
        MEM_ADDRESS_REQUIREMENTS, MEM_COMMIT, MEM_EXTENDED_PARAMETER, MEM_RESERVE,
        MemExtendedParameterAddressRequirements, PAGE_READWRITE, VirtualAlloc2,
    };
    const MEM_WRITE_WATCH: u32 = 0x20_0000;
    let mut requirements = MEM_ADDRESS_REQUIREMENTS {
        LowestStartingAddress: (1usize << 32) as *mut _,
        HighestEndingAddress: ((1usize << 37) - 1) as *mut _,
        Alignment: 0,
    };
    let mut parameter = MEM_EXTENDED_PARAMETER::default();
    parameter.Anonymous1._bitfield = MemExtendedParameterAddressRequirements as u64;
    parameter.Anonymous2.Pointer = (&raw mut requirements).cast();
    // SAFETY: a fresh allocation; the parameter points at `requirements`,
    // which outlives the call.
    let at = unsafe {
        VirtualAlloc2(
            std::ptr::null_mut(),
            std::ptr::null(),
            len,
            MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH,
            PAGE_READWRITE,
            &mut parameter,
            1,
        )
    } as usize;
    (at != 0).then_some(at)
}

impl Upload {
    pub(crate) fn new(len: usize) -> Option<Upload> {
        let n = len.max(1).div_ceil(BLOCK);
        let mut arenas = ARENAS.lock().unwrap_or_else(|e| e.into_inner());
        let found = arenas
            .iter()
            .enumerate()
            .find_map(|(a, arena)| Some((a, gap(&arena.taken, n)?)));
        let (a, first) = match found {
            Some(place) => place,
            None => {
                let blocks = n.max(ARENA / BLOCK);
                let at = reserve(blocks * BLOCK)?;
                if semantic() {
                    crate::shadow::register_upload(at, at as u64, (blocks * BLOCK) as u64);
                } else {
                    crate::shadow::register(at, at as u64, (blocks * BLOCK) as u64);
                }
                tracing::info!(
                    at = format_args!("{at:#x}"),
                    bytes = blocks * BLOCK,
                    "memory for lists' uploads, where shaders reach it by address"
                );
                arenas.push(Arena {
                    at,
                    taken: vec![false; blocks],
                    first: vec![false; blocks],
                    generations: BTreeMap::new(),
                });
                (arenas.len() - 1, 0)
            }
        };
        let arena = &mut arenas[a];
        arena.taken[first..first + n].fill(true);
        arena.first[first..first + n].fill(false);
        arena.first[first] = true;
        let at = arena.at + first * BLOCK;
        // SAFETY: the blocks are the arena's and nobody else's now.
        unsafe { std::ptr::write_bytes(at as *mut u8, 0, len) };
        let generation = semantic().then(|| {
            let g = Arc::new(Generation {at, len});
            arena.generations.insert(at, Arc::downgrade(&g));
            g
        });
        Some(Upload(at, len, generation))
    }

    pub(crate) fn start(&mut self) -> *mut u8 {
        self.0 as *mut u8
    }
}

impl Drop for Upload {
    fn drop(&mut self) {
        if self.2.is_none() { release(self.0,self.1); }
    }
}
fn release(at: usize,len:usize) {
    let mut arenas = ARENAS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(arena) = arenas.iter_mut().find(|a| (a.at..a.at+a.taken.len()*BLOCK).contains(&at)) {
        let first = (at-arena.at)/BLOCK;
        arena.taken[first..first+len.max(1).div_ceil(BLOCK)].fill(false);
        arena.generations.remove(&at);
    }
}

/// Of the request's memory that holds `address`, what lies from its block
/// on: the block's start and the bytes to the end of that memory (whole
/// [`BLOCK`]s).
pub(crate) fn block(address: usize) -> Option<(usize, usize)> {
    let arenas = ARENAS.lock().unwrap_or_else(|e| e.into_inner());
    let arena = arenas
        .iter()
        .find(|a| (a.at..a.at + a.taken.len() * BLOCK).contains(&address))?;
    let first = (address - arena.at) / BLOCK;
    if !arena.taken[first] {
        return None;
    }
    let n = 1 + arena.taken[first + 1..]
        .iter()
        .zip(&arena.first[first + 1..])
        .take_while(|(taken, first)| **taken && !**first)
        .count();
    Some((arena.at + first * BLOCK, n * BLOCK))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_lie_below_40_bits_and_are_used_again_zeroed() {
        let mut a = Upload::new(100).unwrap();
        let mut b = Upload::new(BLOCK + 1).unwrap();
        let (pa, pb) = (a.start(), b.start());
        assert!((pa as usize) >= 1 << 32 && (pb as usize) + 2 * BLOCK <= 1 << 40);
        assert!((pa as usize).is_multiple_of(BLOCK) && pa != pb);
        // SAFETY: 100 bytes were handed out.
        unsafe { pa.write_bytes(0xab, 100) };
        drop(a);
        // The lowest free place (another test may have taken it meanwhile;
        // zeroed either way).
        let mut c = Upload::new(100).unwrap();
        // SAFETY: as above.
        assert!(
            unsafe { std::slice::from_raw_parts(c.start(), 100) }
                .iter()
                .all(|&x| x == 0)
        );
        // More than an arena.
        let mut d = Upload::new(ARENA + 1).unwrap();
        // SAFETY: the bytes were handed out.
        unsafe { d.start().add(ARENA).write(1) };
        drop(b);
    }

    #[test]
    fn a_gap_is_blocks_side_by_side() {
        assert_eq!(gap(&[true, false, true, false, false, true], 1), Some(1));
        assert_eq!(gap(&[true, false, true, false, false, true], 2), Some(3));
        assert_eq!(gap(&[true, false, true, false, false, true], 3), None);
    }
}

#[cfg(test)]
#[test]
#[ignore = "isolated D3D12 production allocation and GPU readback"]
fn semantic_upload_generation_readback() {
    assert!(semantic());
    let host=crate::host::host().expect("selected D3D12 host");
    let mut owner=Upload::new(BLOCK).expect("allocation");
    let ptr=owner.start();
    unsafe{ptr.write_bytes(0x43,BLOCK);}
    let shadow=crate::shadow::find(ptr as u64,BLOCK as u64).expect("arena replica");
    assert!(shadow.semantic_replica(), "actual GPU-local semantic replica required");
    let offset=shadow.offset(ptr as u64);
    let execute=|list:&crate::host::HostList, expected:&[u8]| {
        let (dst,out)=host.shared_buffer(BLOCK as u64).expect("readback");
        unsafe{list.list.CopyBufferRegion(&dst,0,&shadow.buffer,offset,BLOCK as u64);}
        list.close();
        host.execute(&[list]);
        assert_eq!(unsafe{std::slice::from_raw_parts(out.cast::<u8>(),BLOCK)},expected);
    };
    let list=host.new_list().expect("list");
    list.defer_refresh(&shadow,ptr as usize,BLOCK);
    execute(&list,&vec![0x43;BLOCK]);
    drop(list);
    let _=crate::shadow::card_stats();
    unsafe{ptr.add(17).write(0x99);ptr.add(4097).write(0x22);}
    let mut expected=vec![0x43;BLOCK];expected[17]=0x99;expected[4097]=0x22;
    let list=host.new_list().expect("second reader");
    list.defer_refresh(&shadow,ptr as usize,BLOCK);
    drop(owner);
    let mut other=Upload::new(BLOCK).expect("other allocation");
    assert_ne!(other.start(),ptr,"recorded reader owns generation");
    execute(&list,&expected);
    let [bytes,ranges,..]=crate::shadow::card_stats();
    assert_eq!(bytes,2,"only changed bytes should be uploaded");
    assert_eq!(ranges,2);
    drop(list);
    drop(other);
    let mut next=Upload::new(BLOCK).expect("recycled generation");
    assert_eq!(next.start(),ptr);
    assert_eq!(unsafe{std::slice::from_raw_parts(next.start(),BLOCK)},vec![0;BLOCK]);
    println!("SEMANTIC_UPLOAD_EXACT readback={} generation_reused=true delta_bytes={bytes} delta_ranges={ranges}",2*BLOCK);
}


#[cfg(test)]
#[test]
#[ignore = "isolated D3D12 lifetime validation"]
fn semantic_upload_generation_order() {
    assert!(semantic());
    let host = crate::host::host().expect("selected D3D12 host");
    let mut a = Upload::new(BLOCK).unwrap();
    let mut b = Upload::new(BLOCK).unwrap();
    let pa = a.start();
    let pb = b.start();
    assert_eq!(pb as usize, pa as usize + BLOCK);
    assert_eq!(pin(pa as usize + BLOCK - 1, 2).len(), 2);
    assert_eq!(pin(pb as usize, 1).len(), 1);
    unsafe {
        pa.write_bytes(0x35, BLOCK);
        pb.write_bytes(0x74, BLOCK);
    }
    let shadow = crate::shadow::find(pa as u64, 2 * BLOCK as u64).unwrap();
    assert!(shadow.semantic_replica());
    let (da, oa) = host.shared_buffer(BLOCK as u64).unwrap();
    let (db, ob) = host.shared_buffer(BLOCK as u64).unwrap();
    let la = host.new_list().unwrap();
    let lb = host.new_list().unwrap();
    la.defer_refresh(&shadow, pa as usize, BLOCK);
    lb.defer_refresh(&shadow, pb as usize, BLOCK);
    unsafe {
        la.list.CopyBufferRegion(&da, 0, &shadow.buffer, shadow.offset(pa as u64), BLOCK as u64);
        lb.list.CopyBufferRegion(&db, 0, &shadow.buffer, shadow.offset(pb as u64), BLOCK as u64);
    }
    la.close();
    lb.close();
    drop(a);
    drop(b);
    let mut other = Upload::new(BLOCK).unwrap();
    assert_ne!(other.start(), pa);
    assert_ne!(other.start(), pb);
    host.execute(&[&lb]);
    host.execute(&[&la]);
    assert!(unsafe { std::slice::from_raw_parts(oa.cast::<u8>(), BLOCK) }.iter().all(|&x| x == 0x35));
    assert!(unsafe { std::slice::from_raw_parts(ob.cast::<u8>(), BLOCK) }.iter().all(|&x| x == 0x74));
    drop(la);
    drop(lb);
    let mut abandoned = Upload::new(BLOCK).unwrap();
    assert_eq!(abandoned.start(), pa);
    let abandoned_list = host.new_list().unwrap();
    abandoned_list.defer_refresh(&shadow, pa as usize, BLOCK);
    drop(abandoned);
    let mut held = Upload::new(BLOCK).unwrap();
    assert_ne!(held.start(), pa);
    drop(abandoned_list);
    let mut reused = Upload::new(BLOCK).unwrap();
    assert_eq!(reused.start(), pa);
    println!("SEMANTIC_UPLOAD_ORDER_EXACT bytes={} reversed=true abandoned=true", 2 * BLOCK);
}

#[cfg(test)]
#[test]
#[ignore = "isolated paired D3D12 production upload benchmark"]
fn semantic_upload_paired_benchmark() {
    use std::time::Instant;
    let host = crate::host::host().expect("selected D3D12 host");
    for (name, stride) in [("clean", 0), ("sparse", 4096), ("dense", 64), ("full", 1)] {
        let mut owner = Upload::new(4 * BLOCK).unwrap();
        let ptr = owner.start();
        let len = 4 * BLOCK;
        unsafe { ptr.write_bytes(0x43, len); }
        let shadow = crate::shadow::find(ptr as u64, len as u64).unwrap();
        assert_eq!(shadow.semantic_replica(), semantic(), "candidate must activate");
        let (dst, out) = host.shared_buffer(len as u64).unwrap();
        let mut expected = vec![0x43u8; len];
        for iter in 0..5 {
            if iter != 0 && stride != 0 {
                for i in (0..len).step_by(stride) {
                    expected[i] ^= 0x11;
                    unsafe { ptr.add(i).write(expected[i]); }
                }
            }
            let _ = crate::shadow::card_stats();
            let start = Instant::now();
            let list = host.new_list().unwrap();
            list.defer_refresh(&shadow, ptr as usize, len);
            unsafe { list.list.CopyBufferRegion(&dst, 0, &shadow.buffer, shadow.offset(ptr as u64), len as u64); }
            list.close();
            let record_ns = start.elapsed().as_nanos();
            let submit = Instant::now();
            host.execute(&[&list]);
            let submit_ns = submit.elapsed().as_nanos();
            drop(list);
            let total_ns = start.elapsed().as_nanos();
            assert_eq!(unsafe { std::slice::from_raw_parts(out.cast::<u8>(), len) }, expected);
            let [bytes, ranges, _, carded_bytes] = crate::shadow::card_stats();
            if iter != 0 {
                println!("SEMANTIC_UPLOAD_BENCH mode={} workload={name} iter={iter} record_ns={record_ns} submit_ns={submit_ns} total_ns={total_ns} bytes={bytes} ranges={ranges} carded_bytes={carded_bytes} exact=true", u8::from(semantic()));
            }
        }
    }
}
