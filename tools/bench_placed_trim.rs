// isolated reproduction of resource.rs placed-map traversal. no game workload.
use std::collections::BTreeMap;
use std::hint::black_box;
use std::ops::Bound::{Excluded, Unbounded};
use std::sync::RwLock;
use std::time::Instant;

type Key = (u64, [u32; 14]);
type Map = BTreeMap<Key, usize>;
const SHARDS: usize = 64;
const SCAN: usize = 64;

fn original(map: &Map, cursor: &mut Option<Key>) -> u64 {
	let mut hash = 0u64;
	for _ in 0..SCAN {
		let next = cursor
			.and_then(|k| map.range((Excluded(k), Unbounded)).next())
			.or_else(|| map.first_key_value());
		let Some((&key, &value)) = next else {
			*cursor = None;
			break;
		};
		*cursor = Some(key);
		hash = hash.wrapping_mul(31).wrapping_add(key.0 ^ value as u64);
	}
	hash
}

fn proposed(map: &Map, cursor: &mut Option<Key>) -> u64 {
	let mut range = if let Some(key) = *cursor {
		map.range((Excluded(key), Unbounded))
	} else {
		map.range(..)
	};
	let mut hash = 0u64;
	for _ in 0..SCAN {
		let next = if let Some(item) = range.next() {
			Some(item)
		} else {
			range = map.range(..);
			range.next()
		};
		let Some((&key, &value)) = next else {
			*cursor = None;
			break;
		};
		*cursor = Some(key);
		hash = hash.wrapping_mul(31).wrapping_add(key.0 ^ value as u64);
	}
	hash
}

fn key(i: usize) -> Key {
	let mut desc = [0; 14];
	desc[0] = (i % 3) as u32;
	desc[13] = (i % 11) as u32;
	(((i / 3 + 1) * 4096) as u64, desc)
}

fn assert_exact() {
	for count in [0, 1, 2, 7, 32, 63, 64, 65, 257, 513] {
		let mut map = Map::new();
		for i in 0..count {
			map.insert(key(i), i + 1);
		}
		for start in [None, Some(key(0)), Some(key(17)), Some(key(512)), Some((u64::MAX, [u32::MAX; 14]))] {
			let mut old = start;
			let mut new = start;
			for turn in 0..8 {
				assert_eq!(original(&map, &mut old), proposed(&map, &mut new), "count={count} start={start:?} turn={turn}");
				assert_eq!(old, new, "cursor count={count} start={start:?} turn={turn}");
				if turn == 3 && count > 3 {
					map.remove(&key(count / 2));
				}
			}
		}
	}
	println!("PLACED_TRIM_EXACT_PASS map_shapes=10 cursors=5 turns=8");
}

#[test]
fn old_and_bounded_scan_are_identical() {
	assert_exact();
}

fn build_maps(n: usize, shape: &str) -> Vec<RwLock<Map>> {
	let maps: Vec<_> = (0..SHARDS).map(|_| RwLock::new(Map::new())).collect();
	for i in 0..n {
		let shard = match shape {
			"balanced" | "dense" => i % SHARDS,
			"skewed" => if i % 10 == 0 { i % SHARDS } else { i % 2 },
			"sparse" => i % 8,
			"single" => 0,
			_ => unreachable!(),
		};
		maps[shard].write().unwrap().insert(key(i), i + 1);
	}
	maps
}

fn scan_rounds(maps: &[RwLock<Map>], mut cursors: Vec<Option<Key>>, loops: usize, fast: bool) -> (u64, u128) {
	let started = Instant::now();
	let mut checksum = 0u64;
	for _ in 0..loops {
		for shard in 0..32 {
			let map = maps[shard].read().unwrap();
			let count = if fast {
				proposed(&map, &mut cursors[shard])
			} else {
				original(&map, &mut cursors[shard])
			};
			checksum = checksum.wrapping_add(count);
		}
	}
	black_box(&cursors);
	black_box(checksum);
	(checksum, started.elapsed().as_nanos() / loops as u128)
}

#[cfg(not(test))]
fn main() {
	assert_exact();
	let scenarios = [
		("balanced", 65_537usize, 48usize),
		("skewed", 65_537, 48),
		("dense", 262_144, 32),
		("sparse", 65_537, 48),
		("single", 65_537, 24),
	];
	for (shape, n, loops) in scenarios {
		let maps = build_maps(n, shape);
		for seed in 0..2 {
			let cursors: Vec<_> = maps.iter().map(|m| {
				let map = m.read().unwrap();
				if seed == 0 {
					None
				} else {
					map.keys().nth(map.len() / 2).copied()
				}
			}).collect();
			for block in 0..16 {
				let family = if block < 10 { "ab" } else { "aa" };
				let mut expected = None;
				for leg in 0..4 {
					let candidate = family == "ab" && ((leg == 1 || leg == 2) != (block % 2 == 1));
					let (checksum, ns) = scan_rounds(&maps, cursors.clone(), loops, candidate);
					if let Some(prev) = expected {
						assert_eq!(checksum, prev, "shape={shape} seed={seed} block={block} leg={leg}");
					}
					expected = Some(checksum);
					println!("TRIM_PAIR shape={shape} seed={seed} block={block} family={family} leg={leg} candidate={candidate} ns={ns} exact=1");
				}
			}
		}
	}
}
