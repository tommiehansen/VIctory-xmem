//! Candidate direct index publication protocol. Test-only until live GPU
//! visibility and descriptor retirement are validated against production.
//! A single aligned dword avoids a torn generation/slot pair. Full
//! generations above 4095 and inline placed keys use the existing fallback.

use std::sync::atomic::{AtomicU32, Ordering::{Acquire, AcqRel}};

const SLOT_BITS: u32 = 20;
const SLOT_MASK: u32 = (1 << SLOT_BITS) - 1;
const GENERATION_MAX: u32 = u32::MAX >> SLOT_BITS;

pub(crate) fn pack(id: u32, generation: u32, slot: u32) -> Option<u32> {
    (id < (1 << SLOT_BITS) && generation != 0 && generation <= GENERATION_MAX
        && slot != 0 && slot <= SLOT_MASK)
        .then(|| (generation << SLOT_BITS) | slot)
}

pub(crate) fn decode(word: u32, generation: u32) -> Option<u32> {
    (generation != 0 && generation <= GENERATION_MAX
        && word >> SLOT_BITS == generation && word & SLOT_MASK != 0)
        .then(|| word & SLOT_MASK)
}

pub(crate) fn publish(row: &AtomicU32, id: u32, generation: u32, slot: u32) -> bool {
    let Some(word) = pack(id, generation, slot) else { return false; };
    match row.compare_exchange(0, word, AcqRel, Acquire) {
        Ok(_) => true,
        Err(current) => current == word,
    }
}

// Call only after the existing canonical reference and aging gate permits
// retirement. A stale retirement cannot erase a newly published row.
pub(crate) fn retire(row: &AtomicU32, id: u32, generation: u32, slot: u32) -> bool {
    pack(id,generation,slot).is_some_and(|word| row.compare_exchange(word,0,AcqRel,Acquire).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_generation_and_slot_bounds() {
        for generation in [1, 2, GENERATION_MAX] {
            for slot in [1, 17, SLOT_MASK] {
                let w = pack(42,generation,slot).unwrap();
                assert_eq!(decode(w,generation),Some(slot));
                assert_eq!(decode(w,generation + 1),None);
            }
        }
        for (id,generation,slot) in [(1<<20,1,1),(0,0,1),(0,4096,1),(0,0x80000000,1),(0,1,0),(0,1,1<<20)] {
            assert_eq!(pack(id,generation,slot),None);
        }
        assert_eq!(decode(0,0),None);
        assert_eq!(decode(0,1),None);
    }
    #[test]
    fn live_generations_do_not_displace_one_another() {
        let row = AtomicU32::new(0);
        assert!(publish(&row,4,1,17));
        assert!(publish(&row,4,1,17));
        assert!(!publish(&row,4,2,18));
        assert!(!publish(&row,4,1,18));
        assert_eq!(decode(row.load(Acquire),1),Some(17));
        assert_eq!(decode(row.load(Acquire),2),None);
        assert!(!retire(&row,4,2,18));
        assert!(retire(&row,4,1,17));
        assert!(publish(&row,4,2,18));
        assert!(!retire(&row,4,1,17));
        assert_eq!(decode(row.load(Acquire),2),Some(18));
    }
    #[test]
    fn readers_never_observe_a_torn_generation_slot_pair() {
        let row = AtomicU32::new(0);
        std::thread::scope(|scope| {
            let r = &row;
            scope.spawn(move || {
                for n in 0..100_000 {
                    let g = 1+n%4095;
                    assert!(publish(r,5,g,g+1));
                    assert!(retire(r,5,g,g+1));
                }
            });
            for _ in 0..4 {
                scope.spawn(move || {
                    for _ in 0..100_000 {
                        let word = r.load(Acquire);
                        if word != 0 {
                            let g = word >> SLOT_BITS;
                            assert_eq!(decode(word,g),Some(g+1));
                        }
                    }
                });
            }
        });
    }
}


#[cfg(feature = "diagnostics")]
mod census {
    use super::*;
    use std::sync::{OnceLock,atomic::{AtomicU64,Ordering::Relaxed}};

    struct Census {
        rows: Box<[AtomicU32]>,
        stats: [AtomicU64; 10],
    }
    fn enabled() -> Option<&'static Census> {
        static CENSUS: OnceLock<Option<Census>> = OnceLock::new();
        CENSUS.get_or_init(|| {
            std::env::var_os("VICTORY_RECORD_DIRECT_CENSUS")
                .is_some_and(|v| v == "1").then(|| Census {
                    rows: (0..1<<20).map(|_|AtomicU32::new(0)).collect(),
                    stats: std::array::from_fn(|_|AtomicU64::new(0)),
                })
        }).as_ref()
    }
    pub(super) fn insert(key: u64, slot: u32) {
        let Some(c) = enabled() else { return; };
        let (id, generation) = (key as u32, (key>>32) as u32);
        let class = if pack(id,generation,slot).is_none() {
            0 // fallback key class
        } else if publish(&c.rows[id as usize],id,generation,slot) {
            1 // direct mapping admitted
        } else {
            2 // live generation collision
        };
        c.stats[class].fetch_add(1,Relaxed);
    }
    pub(super) fn remove(key: u64, slot: u32) {
        let Some(c) = enabled() else { return; };
        let (id,generation) = (key as u32,(key>>32) as u32);
        if let Some(row) = c.rows.get(id as usize) {
            if retire(row,id,generation,slot) { c.stats[3].fetch_add(1,Relaxed); }
        }
    }
    pub(super) fn resolve(canon: &super::super::Canon,key: u64,named: u32,hint_valid: bool) {
        let Some(c) = enabled() else { return; };
        // Count the actual CPU resolver's hint decision, not a second
        // racy read of the canonical table and not a GPU hit-rate claim.
        let hint_class = if hint_valid { 7 } else if named == 0 { 8 } else { 9 };
        c.stats[hint_class].fetch_add(1,Relaxed);
        let (id,generation) = (key as u32,(key>>32) as u32);
        let found = c.rows.get(id as usize).and_then(|row|decode(row.load(Acquire),generation));
        let class = match found {
            Some(slot) if canon.holds(slot,key) => 4,
            Some(_) => 5, // stale during a concurrent retirement; not a GPU result
            None => 6,
        };
        c.stats[class].fetch_add(1,Relaxed);
    }
    pub(super) fn line() {
        let Some(c) = enabled() else { return; };
        let [fallback_keys,direct_admitted,generation_collisions,retired,cpu_hits,cpu_stale,cpu_misses,hint_hits,hint_zero,hint_stale] =
            c.stats.each_ref().map(|n|n.swap(0,Relaxed));
        tracing::info!(fallback_keys,direct_admitted,generation_collisions,retired,cpu_hits,cpu_stale,cpu_misses,hint_hits,hint_zero,hint_stale,
            "records direct-index census (CPU events, not GPU wave-weighted)");
    }
}
#[cfg(feature = "diagnostics")]
pub(super) fn census_insert(key: u64,slot: u32) { census::insert(key,slot); }
#[cfg(feature = "diagnostics")]
pub(super) fn census_remove(key: u64,slot: u32) { census::remove(key,slot); }
#[cfg(feature = "diagnostics")]
pub(super) fn census_resolve(canon: &super::Canon,key: u64,named: u32,hint_valid: bool) { census::resolve(canon,key,named,hint_valid); }
#[cfg(feature = "diagnostics")]
pub(super) fn census_line() { census::line(); }
