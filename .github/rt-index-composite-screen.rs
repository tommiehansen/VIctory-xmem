//! Game-independent screen using the exact freed.rs at three pinned revisions.
#![allow(dead_code)]
#[path = "original.rs"]
mod original;
#[path = "address_hash.rs"]
mod address_hash;
#[path = "fold.rs"]
mod fold;

use std::hint::black_box;
use std::time::Instant;

fn address(n: u64) -> u64 {
    (n / 3) * 65536 + (n % 3) * 256
}

macro_rules! bench {
    ($name:ident, $module:ident) => {
        #[inline(never)]
        fn $name(indexed: bool, key_kind: u32, workload: u32, entries: u64, seed: u64) -> u128 {
            fn run<K: $module::AddressKey>(
                indexed: bool,
                key: impl Fn(u64) -> K,
                workload: u32,
                entries: u64,
                seed: u64,
            ) -> u128 {
                let mut map = $module::AddressMap::new(indexed);
                for n in 0..entries {
                    map.insert(key(n), n);
                }
                let offset = seed % (entries - 256);
                let mut iteration_sum = 0u64;
                let start = Instant::now();
                match workload {
                    0 => {
                        for n in offset..offset + 256 {
                            black_box(map.get(&black_box(key(n))));
                            black_box(map.insert(key(n), n + 1));
                        }
                        for n in entries..entries + 192 {
                            black_box(map.insert(key(n), n + 1));
                        }
                    }
                    1 => {
                        map.visit(|key, value| {
                            iteration_sum = iteration_sum.wrapping_add(
                                black_box(key.address() ^ *value)
                            );
                        });
                    }
                    2 => {
                        let lo = entries / 4;
                        let hi = entries * 3 / 4;
                        // All fixtures use sizes divisible by 12, so address
                        // endpoints select exactly the requested entries.
                        let spans = $module::Spans::One((address(lo), address(hi)));
                        let mut removed_sum = 0u64;
                        let count = map.invalidate(&spans, |_, value, _| {
                            removed_sum = removed_sum.wrapping_add(*value);
                        });
                        black_box(count);
                        black_box(removed_sum);
                        assert_eq!(count as u64, hi - lo);
                        assert_eq!(removed_sum, (lo..hi).sum::<u64>());
                        for n in lo..lo + 192 {
                            black_box(map.insert(key(n), n + 1));
                        }
                        for n in offset..offset + 256 {
                            black_box(map.get(&black_box(key(n))));
                        }
                    }
                    _ => unreachable!(),
                }
                let elapsed = start.elapsed().as_nanos();
                if workload == 1 {
                    assert_eq!(iteration_sum, (0..entries).fold(0u64, |sum, n| {
                        sum.wrapping_add(address(n) ^ n)
                    }));
                }
                let mut expected_len = 0;
                for n in 0..entries + if workload == 0 { 192 } else { 0 } {
                    let expected = if workload == 0 && (n >= entries || (offset..offset + 256).contains(&n)) {
                        Some(n + 1)
                    } else if workload == 2 && (entries / 4..entries * 3 / 4).contains(&n) {
                        (n < entries / 4 + 192).then_some(n + 1)
                    } else {
                        Some(n)
                    };
                    assert_eq!(map.get(&key(n)).copied(), expected);
                    expected_len += usize::from(expected.is_some());
                }
                assert_eq!(map.len(), expected_len);
                elapsed
            }
            match key_kind {
                0 => run(indexed, address, workload, entries, seed),
                1 => run(indexed, |n| (address(n), (n % 4096) as u32, n % 2 == 0), workload, entries, seed),
                2 => run(indexed, |n| (address(n), (n % 4096) as u32, (n as i32).wrapping_sub(8192)), workload, entries, seed),
                _ => unreachable!(),
            }
        }
    };
}

bench!(original_bench, original);
bench!(hash_bench, address_hash);
bench!(fold_bench, fold);

type Run = fn(bool, u32, u32, u64, u64) -> u128;

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    (values[(values.len() - 1) / 2] + values[values.len() / 2]) * 0.5
}

fn main() {
    let comparisons: [(&str, Run, bool, Run, bool); 4] = [
        ("original-flat_vs_hash", original_bench, false, hash_bench, true),
        ("original-flat_vs_fold", original_bench, false, fold_bench, true),
        ("hash_vs_fold", hash_bench, true, fold_bench, true),
        ("original-index_vs_fold", original_bench, true, fold_bench, true),
    ];
    for (name, base, base_indexed, candidate, candidate_indexed) in comparisons {
        for entries in [12288u64, 16380] {
            for kind in 0..3 {
                for workload in 0..3 {
                    let mut ratios = Vec::new();
                    let mut a = Vec::new();
                    let mut b = Vec::new();
                    for block in 0..10u64 {
                        let seed = 384 + block * 104729;
                        let mut totals = [0u128; 2];
                        let order = if block % 2 == 0 { [0, 1, 1, 0] } else { [1, 0, 0, 1] };
                        for arm in order {
                            let (run, indexed) = if arm == 0 {
                                (base, base_indexed)
                            } else {
                                (candidate, candidate_indexed)
                            };
                            // Multiple fresh maps per arm. Seeding and exact
                            // validation are excluded from the timed workload.
                            let mut total = 0;
                            for pass in 0..4 {
                                total += run(indexed, kind, workload, entries, seed + pass);
                            }
                            totals[arm] += total;
                        }
                        if block >= 2 {
                            ratios.push(totals[1] as f64 / totals[0] as f64);
                            a.push(totals[0] as f64 / 8.0);
                            b.push(totals[1] as f64 / 8.0);
                        }
                    }
                    let ratio = median(&mut ratios);
                    println!("RT_SCREEN pair={name} entries={entries} key={kind} workload={workload} base_ns={:.1} candidate_ns={:.1} paired_pct={:+.2} min_pct={:+.2} max_pct={:+.2} oracle=exact",
                        median(&mut a), median(&mut b), (ratio - 1.0) * 100.0,
                        (ratios[0] - 1.0) * 100.0, (ratios[ratios.len()-1] - 1.0) * 100.0);
                }
            }
        }
    }
}
