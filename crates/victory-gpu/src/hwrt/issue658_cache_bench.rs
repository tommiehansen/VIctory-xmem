#[path = "freed.rs"] mod freed;
#[path = "meshlet_cache.rs"] mod meshlet_cache;
use freed::{AddressMap, Spans};
use meshlet_cache::{MeshletCache, BUDGET};
use std::hint::black_box;
use std::time::Instant;

type Key = (u64, u32, bool);
const CHARGE: u64 = 64 << 10;
const HOT: u64 = 2048;

fn key(i: u64) -> Key { (0x100000 + i * 256, 12, false) }
fn value(i: u64) -> u64 { i.wrapping_mul(0x9e3779b97f4a7c15) }
enum Step { Read(u64, u64), Free(u64, u64), Sweep(u64) }

fn workload(stream: bool) -> Vec<Step> {
    let mut ops = Vec::new();
    if !stream {
        for i in 0..250_000u64 { ops.push(Step::Read(i % HOT, i / 100)); }
    } else {
        for lap in 0..3u64 {
            for i in 0..8192u64 {
                let t = lap * 120_000 + i * 10;
                ops.push(Step::Read(i % HOT, t));
                ops.push(Step::Read(HOT + lap * 8192 + i, t));
                if i % 512 == 0 { ops.push(Step::Sweep(t)); }
            }
            // Some streamed addresses are explicitly freed; others remain mapped.
            let lo = key(HOT + lap * 8192).0;
            ops.push(Step::Free(lo, lo + 1024 * 256));
            ops.push(Step::Sweep((lap + 1) * 120_000));
        }
    }
    ops
}

#[derive(Debug)]
struct ResultRow { ns: u128, digest: u64, peak: u64, bytes: u64, misses: u64 }

fn run(ops: &[Step], bounded: bool) -> ResultRow {
    let mut original = AddressMap::new(true);
    let mut cache = MeshletCache::new(true, BUDGET);
    let (mut digest, mut peak, mut misses) = (0u64, 0u64, 0u64);
    let started = Instant::now();
    for op in ops {
        match *op {
            Step::Read(i, now) => {
                let k = key(i);
                let v = if bounded {
                    match cache.get(&k, now).copied() {
                        Some(v) => v,
                        None => { let v = value(i); cache.insert(k, v, CHARGE, now); misses += 1; v }
                    }
                } else {
                    match original.get(&k).copied() {
                        Some(v) => v,
                        None => { let v = value(i); original.insert(k, v); misses += 1; v }
                    }
                };
                digest = digest.rotate_left(5) ^ black_box(v);
                if !bounded { peak = peak.max(original.len() as u64 * CHARGE); }
            }
            Step::Free(lo, hi) => {
                let spans = Spans::One((lo, hi));
                if bounded { cache.invalidate(&spans); }
                else { original.invalidate(&spans, |_, _, _| {}); }
            }
            Step::Sweep(now) => { if bounded { cache.trim_idle(now); } }
        }
    }
    let ns = started.elapsed().as_nanos();
    let (peak, bytes) = if bounded { let s = cache.stats(); (s.peak, s.bytes) }
        else { (peak, original.len() as u64 * CHARGE) };
    ResultRow { ns, digest, peak, bytes, misses }
}

fn main() {
    println!("scenario,block,variant,ns,digest,peak_bytes,final_bytes,misses");
    for stream in [false, true] {
        let ops = workload(stream);
        let scenario = if stream { "streaming" } else { "hot" };
        for block in 0..8 {
            let order = if block % 2 == 0 { [false,true] } else { [true,false] };
            let mut rows = Vec::new();
            for bounded in order {
                let row = run(&ops, bounded);
                println!("{},{},{},{},{},{},{},{}", scenario,block,if bounded {"bounded"} else {"original"},row.ns,row.digest,row.peak,row.bytes,row.misses);
                if bounded { assert!(row.peak <= BUDGET); }
                rows.push(row);
            }
            assert_eq!(rows[0].digest, rows[1].digest);
        }
    }
}
