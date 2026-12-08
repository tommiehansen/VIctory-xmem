#[path = "../../crates/victory-gpu/src/hwrt/lean_real.rs"]
mod lean_real;

use lean_real::LeanReal;
use std::collections::{BTreeSet, HashSet};
use std::hint::black_box;
use std::time::Instant;

#[cfg(memory_probe)]
mod allocation {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};
    pub static LIVE: AtomicUsize = AtomicUsize::new(0);
    pub struct Counter;
    unsafe impl GlobalAlloc for Counter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let p = unsafe { System.alloc(layout) };
            if !p.is_null() { LIVE.fetch_add(layout.size(), Ordering::Relaxed); }
            p
        }
        unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
            unsafe { System.dealloc(p, layout); }
        }
        unsafe fn realloc(&self, p: *mut u8, old: Layout, new: usize) -> *mut u8 {
            let q = unsafe { System.realloc(p, old, new) };
            if !q.is_null() {
                LIVE.fetch_sub(old.size(), Ordering::Relaxed);
                LIVE.fetch_add(new, Ordering::Relaxed);
            }
            q
        }
    }
}
#[cfg(memory_probe)]
#[global_allocator]
static ALLOC: allocation::Counter = allocation::Counter;

const N: u64 = 8192;
fn addr(n: u64, shape: &str) -> u64 {
    match shape {
        "clustered" => n * 256,
        "dispersed" => n * 65536,
        "mixed" => n * 65536 + if n % 7 == 0 { n % 255 + 1 } else { 0 },
        "wide_cluster" => (n / 64) * (1 << 24) + (n % 64) * 256,
        _ => unreachable!(),
    }
}

#[cfg(memory_probe)]
fn main() {
    use std::sync::atomic::Ordering;
    for shape in ["clustered", "dispersed", "mixed", "wide_cluster"] {
        let start = allocation::LIVE.load(Ordering::Relaxed);
        let mut flat = HashSet::new();
        for n in 0..N { flat.insert(addr(n, shape)); }
        let base = allocation::LIVE.load(Ordering::Relaxed) - start;
        assert_eq!(flat.len(), N as usize);
        black_box(&flat);
        drop(flat);
        assert_eq!(allocation::LIVE.load(Ordering::Relaxed), start);
        let mut set = LeanReal::default();
        for n in 0..N { set.insert(addr(n, shape)); }
        let candidate = allocation::LIVE.load(Ordering::Relaxed) - start;
        assert_eq!(set.len(), N as usize);
        black_box(&set);
        drop(set);
        assert_eq!(allocation::LIVE.load(Ordering::Relaxed), start);
        println!("MEMORY,{shape},{base},{candidate}");
    }
}

#[cfg(not(memory_probe))]
fn main() {
    for shape in ["dispersed", "mixed", "wide_cluster"] {
        let keys: Vec<_> = (0..N).map(|n| addr(n, shape)).collect();
        let added: Vec<_> = (N..N+2048).map(|n| addr(n, shape)).collect();
        let removed: Vec<_> = keys.iter().step_by(4).copied().collect();
        let ranges: Vec<_> = (0..64).map(|n| {
            let lo = addr(n*32, shape) & !255;
            (lo,lo+1024)
        }).collect();
        let dense = (addr(N/8,shape)&!255, (addr(7*N/8,shape)&!255));
        for work in ["lookup","insert","remove","sparse","dense"] {
            let mut expected = keys.iter().copied().collect::<BTreeSet<_>>();
            match work {
                "lookup" => {},
                "insert" => expected.extend(added.iter().copied()),
                "remove" => for k in &removed { expected.remove(k); },
                "sparse" => for &(lo,hi) in &ranges { expected.retain(|v| *v<lo||*v>=hi); },
                "dense" => expected.retain(|v| *v<dense.0||*v>=dense.1),
                _ => unreachable!(),
            }
            let run = |candidate: bool| -> u128 {
                let mut flat=HashSet::new();
                let mut set=LeanReal::default();
                for &k in &keys { if candidate { set.insert(k); } else { flat.insert(k); } }
                let mut hits=0;
                let now=Instant::now();
                if candidate {
                    match work {
                        "lookup" => for &k in &keys { hits+=usize::from(set.contains(black_box(&k))); hits+=usize::from(set.contains(black_box(&(k+(1<<48))))); },
                        "insert" => for &k in &added { black_box(set.insert(black_box(k))); },
                        "remove" => for k in &removed { black_box(set.remove(black_box(k))); },
                        "sparse" => for &(lo,hi) in &ranges { black_box(set.forget(black_box(lo),black_box(hi))); },
                        "dense" => { black_box(set.forget(black_box(dense.0),black_box(dense.1))); },
                        _ => unreachable!(),
                    }
                } else {
                    match work {
                        "lookup" => for &k in &keys { hits+=usize::from(flat.contains(black_box(&k))); hits+=usize::from(flat.contains(black_box(&(k+(1<<48))))); },
                        "insert" => for &k in &added { black_box(flat.insert(black_box(k))); },
                        "remove" => for k in &removed { black_box(flat.remove(black_box(k))); },
                        "sparse" => for &(lo,hi) in &ranges { let (lo,hi)=black_box((lo,hi)); flat.retain(|v| *v<lo||*v>=hi); },
                        "dense" => { let (lo,hi)=black_box(dense); flat.retain(|v| *v<lo||*v>=hi); },
                        _ => unreachable!(),
                    }
                }
                let ns=now.elapsed().as_nanos();
                if work=="lookup" { assert_eq!(hits,N as usize); }
                if candidate { assert_eq!(set.len(),expected.len()); assert!(expected.iter().all(|k|set.contains(k))); }
                else { assert_eq!(flat.len(),expected.len()); assert!(expected.iter().all(|k|flat.contains(k))); }
                ns
            };
            for arm in [false,true] { black_box(run(arm)); }
            for block in 0..12 {
                let arms=if block%2==0 {[false,true,true,false]} else {[true,false,false,true]};
                for arm in arms { println!("DISPERSED,{shape},{work},{block},{arm},{}",run(arm)); }
            }
        }
    }
}
