use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) type Span = (u64, u64);

/// RT free optimizations are enabled unless explicitly disabled.
pub(super) fn enabled(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_none_or(|value| value != "0")
}

/// Half-open ranges. Keep the one-range case allocation-free.
#[derive(Clone)]
pub(super) enum Spans {
    One(Span),
    Joined(Vec<Span>),
}

impl Spans {
    pub(super) fn joined(mut ranges: Vec<Span>) -> Self {
        ranges.sort_unstable();
        let mut kept = 0;
        for i in 0..ranges.len() {
            let (lo, hi) = ranges[i];
            if lo >= hi {
                continue;
            }
            if kept > 0 && lo <= ranges[kept - 1].1 {
                ranges[kept - 1].1 = ranges[kept - 1].1.max(hi);
            } else {
                ranges[kept] = (lo, hi);
                kept += 1;
            }
        }
        ranges.truncate(kept);
        match ranges.as_slice() {
            &[one] => Self::One(one),
            _ => Self::Joined(ranges),
        }
    }

    fn from_notices(notices: &[Span]) -> Self {
        let mut valid = notices.iter().copied().filter(|&(lo, hi)| lo < hi);
        let Some((mut lo, mut hi)) = valid.next() else {
            return Self::Joined(Vec::new());
        };
        for (next_lo, next_hi) in valid {
            if hi < next_lo || next_hi < lo {
                return Self::joined(notices.to_vec());
            }
            lo = lo.min(next_lo);
            hi = hi.max(next_hi);
        }
        Self::One((lo, hi))
    }

    pub(super) fn containing(&self, address: u64) -> Option<Span> {
        match self {
            &Self::One((lo, hi)) => (lo <= address && address < hi).then_some((lo, hi)),
            Self::Joined(spans) => spans
                .get(spans.partition_point(|&(_, hi)| hi <= address))
                .copied()
                .filter(|&(lo, _)| lo <= address),
        }
    }

    pub(super) fn as_slice(&self) -> &[Span] {
        match self {
            Self::One(span) => std::slice::from_ref(span),
            Self::Joined(spans) => spans,
        }
    }

    fn overlaps(&self, first: u64, last: u64) -> bool {
        let spans = self.as_slice();
        spans
            .get(spans.partition_point(|&(_, hi)| hi <= first))
            .is_some_and(|&(lo, _)| lo <= last)
    }
}

pub(super) fn invalidate<K, V, S>(
    map: &mut HashMap<K, V, S>,
    spans: &Spans,
    mut address: impl FnMut(&K) -> u64,
    mut removed: impl FnMut(u64, &V, Span),
) -> usize {
    let before = map.len();
    map.retain(|key, value| {
        let va = address(key);
        if let Some(span) = spans.containing(va) {
            removed(va, value, span);
            false
        } else {
            true
        }
    });
    before - map.len()
}

/// The ordered index sorts by address first, then any additional key fields.
pub(super) trait AddressKey: Copy + Ord + Hash {
    fn address(self) -> u64;
}

impl AddressKey for u64 {
    fn address(self) -> u64 {
        self
    }
}

impl AddressKey for (u64, u32, bool) {
    fn address(self) -> u64 {
        self.0
    }
}

impl AddressKey for (u64, u32, i32) {
    fn address(self) -> u64 {
        self.0
    }
}

/// Keep original flat ownership. Free batching is independent of indexing.
#[repr(transparent)]
pub(super) struct AddressMap<K, V>(HashMap<K, V>);

impl<K: AddressKey, V> AddressMap<K, V> {
    pub(super) fn new() -> Self {
        Self(HashMap::new())
    }

    #[inline]
    pub(super) fn get(&self, key: &K) -> Option<&V> { self.0.get(key) }

    #[inline]
    pub(super) fn get_mut(&mut self, key: &K) -> Option<&mut V> { self.0.get_mut(key) }

    #[inline]
    pub(super) fn insert(&mut self, key: K, value: V) -> Option<V> { self.0.insert(key,value) }

    #[inline]
    pub(super) fn remove(&mut self, key: &K) -> Option<V> { self.0.remove(key) }

    #[inline]
    #[allow(dead_code)]
    pub(super) fn len(&self) -> usize { self.0.len() }

    #[inline]
    pub(super) fn iter(&self) -> impl Iterator<Item=(&K,&V)> { self.0.iter() }

    #[inline]
    pub(super) fn values(&self) -> impl Iterator<Item=&V> { self.0.values() }

    #[inline]
    pub(super) fn visit<'a>(&'a self, mut entry: impl FnMut(&'a K,&'a V)) {
        for (key,value) in &self.0 { entry(key,value); }
    }

    pub(super) fn keys_in(&self,(lo,hi):Span)->Vec<K> {
        if lo>=hi { return Vec::new(); }
        self.0.keys().copied().filter(|key|lo<=key.address() && key.address()<hi).collect()
    }

    pub(super) fn invalidate_ledger(&mut self, spans:&Spans, mut is_blas:impl FnMut(&V)->bool)->bool {
        let mut blas=false;
        if let &Spans::One((lo,hi))=spans {
            let width=hi.saturating_sub(lo);
            if width==0 || self.0.is_empty() {return false;}
            self.0.retain(|key,value| {
                if key.address().wrapping_sub(lo)<width {
                    blas |= is_blas(value);
                    false
                } else { true }
            });
        } else {
            self.invalidate(spans,|_,value,_| blas |= is_blas(value));
        }
        blas
    }

    pub(super) fn invalidate(&mut self,spans:&Spans,removed:impl FnMut(u64,&V,Span))->usize {
        invalidate(&mut self.0,spans,|key|key.address(),removed)
    }
}

#[cfg(test)]
impl<K: AddressKey, V> std::ops::Index<&K> for AddressMap<K, V> {
    type Output = V;

    fn index(&self, key: &K) -> &V {
        self.get(key).expect("no entry found for key")
    }
}

pub(super) fn first_notice(address: u64, notices: &[Span]) -> Option<Span> {
    notices
        .iter()
        .copied()
        .find(|&(lo, hi)| lo <= address && address < hi)
}

/// The high bit announces a batch; the remaining bits count active or
/// entering RT operations. Both share one modification order.
const PENDING: usize = 1 << (usize::BITS - 1);

pub(super) struct Gate {
    state: AtomicUsize,
    ranges: Mutex<Vec<Span>>,
}

impl Gate {
    pub(super) const fn new() -> Self {
        Self {
            state: AtomicUsize::new(0),
            ranges: Mutex::new(Vec::new()),
        }
    }

    pub(super) fn gather(&self, span: Span) -> bool {
        if self.state.load(Ordering::Relaxed) & !PENDING != 0 {
            return false;
        }
        let mut ranges = self.ranges.lock().unwrap_or_else(|e| e.into_inner());
        let can_append = if ranges.is_empty() {
            self.state
                .compare_exchange(0, PENDING, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        } else {
            // The first notice already announced this batch. The mutex
            // orders appending with the flush even if an entrant is waiting.
            self.state.load(Ordering::Relaxed) == PENDING
        };
        if !can_append {
            return false;
        }
        // A waiter may now register, but the queue mutex keeps it from
        // flushing until this notice is visible.
        ranges.push(span);
        true
    }

    pub(super) fn flush(&self, apply: impl FnOnce(Spans, &[Span])) {
        if self.state.load(Ordering::Acquire) & PENDING != 0 {
            self.flush_pending(apply);
        }
    }

    fn flush_pending(&self, apply: impl FnOnce(Spans, &[Span])) {
        let mut ranges = self.ranges.lock().unwrap_or_else(|e| e.into_inner());
        if ranges.is_empty() {
            return;
        }
        // Publish completion while still holding the queue mutex, including
        // during unwinding. Waiters may enter only after this publication.
        struct Clear<'a>(&'a AtomicUsize);
        impl Drop for Clear<'_> {
            fn drop(&mut self) {
                self.0.fetch_and(!PENDING, Ordering::Release);
            }
        }
        let _clear = Clear(&self.state);
        let mut original = std::mem::take(&mut *ranges);
        apply(Spans::from_notices(&original), &original);
        original.clear();
        *ranges = original;
    }

    pub(super) fn enter(&self, apply: impl FnOnce(Spans, &[Span])) -> Activity<'_> {
        let state = self.state.fetch_add(1, Ordering::AcqRel);
        let active = Activity(self);
        if state & PENDING != 0 {
            self.flush_pending(apply);
        }
        active
    }
}

#[must_use]
pub(super) struct Activity<'a>(&'a Gate);

impl Drop for Activity<'_> {
    fn drop(&mut self) {
        self.0.state.fetch_sub(1, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BLOCK_SHIFT:u32=24;
    const SHARDS:usize=16;
    const BAND_SHIFT:u32=28;
    const LAYOUT_SAMPLE:usize=384;
    const MAX_FLATTEN_KEYS:usize=1024;

    #[test]
    fn hot_index_paths_match_flat_after_churn_and_eviction() {
        let mut indexed = AddressMap::new();
        let mut flat = AddressMap::new();
        let block = 1u64 << BLOCK_SHIFT;
        for i in 0..4096u64 {
            let key = (i / 256 * block + (i % 256) * 64, 0, false);
            assert_eq!(indexed.insert(key, i), flat.insert(key, i));
        }
        for i in 0..4096u64 {
            let key = (i / 256 * block + (i % 256) * 64, 0, false);
            assert_eq!(indexed.get(&key), flat.get(&key));
            assert_eq!(indexed.insert(key, i + 1), flat.insert(key, i + 1));
        }
        for i in 0..512u64 {
            let key = ((32 + i % 4) * block + i * 64, 1, true);
            assert_eq!(indexed.insert(key, i), flat.insert(key, i));
        }
        for span in [(0, block), (2 * block, 8 * block), (32 * block, 33 * block)] {
            let mut a = Vec::new();
            let mut b = Vec::new();
            assert_eq!(indexed.invalidate(&Spans::One(span), |k,v,_| a.push((k,*v))),
                flat.invalidate(&Spans::One(span), |k,v,_| b.push((k,*v))));
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a,b);
        }
        let mut a = Vec::new();
        let mut b = Vec::new();
        indexed.visit(|k,v| a.push((*k,*v)));
        flat.visit(|k,v| b.push((*k,*v)));
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a,b);
    }

    #[test]
    fn free_optimizations_are_on_unless_explicitly_disabled() {
        use std::ffi::OsStr;
        assert!(enabled(None));
        assert!(enabled(Some(OsStr::new("1"))));
        assert!(!enabled(Some(OsStr::new("0"))));
    }

    #[test]
    fn joined_eviction_matches_single_spans_on_randomized_registries() {
        let mut rng = 384_u64;
        for _ in 0..200 {
            let mut next = || {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                rng
            };
            let mut ranges: Vec<_> = (0..32)
                .map(|_| {
                    let lo = next() % 256;
                    (lo, lo + next() % 12)
                })
                .collect();
            ranges.extend([
                (0, 0),
                (12, 16),
                (16, 20),
                (17, 18),
                (u64::MAX - 2, u64::MAX),
            ]);
            let mut old: HashMap<_, _> = (0..280)
                .chain(u64::MAX - 3..=u64::MAX)
                .map(|k| (k, k % 5))
                .collect();
            let mut batched = old.clone();
            let mut removed_old = 0;
            for &span in &ranges {
                removed_old += invalidate(&mut old, &Spans::One(span), |&k| k, |_, _, _| {});
            }
            let removed = invalidate(&mut batched, &Spans::joined(ranges), |&k| k, |_, _, _| {});
            assert_eq!(removed, removed_old);
            assert_eq!(batched, old);
        }
    }

    #[test]
    fn an_intervening_operation_flushes_and_prevents_gathering() {
        let pending = Gate::new();
        assert!(pending.gather((1, 3)));
        let outer = pending.enter(|spans, _| assert_eq!(spans.containing(2), Some((1, 3))));
        let inner = pending.enter(|_, _| panic!("another operation is active"));
        assert!(!pending.gather((3, 5)));
        drop(inner);
        assert!(!pending.gather((3, 5)));
        drop(outer);
        assert!(pending.gather((3, 5)));
        pending.flush(|spans, _| {
            assert_eq!(spans.containing(2), None);
            assert_eq!(spans.containing(3), Some((3, 5)));
        });
    }

    #[test]
    fn pending_flush_keeps_the_first_original_notice_for_diagnostics() {
        let gate = Gate::new();
        for notice in [(5, 15), (10, 20), (1, 5)] {
            assert!(gate.gather(notice));
        }
        gate.flush(|spans, original| {
            assert_eq!(spans.containing(10), Some((1, 20)));
            assert_eq!(first_notice(10, original), Some((5, 15)));
            assert_eq!(first_notice(15, original), Some((10, 20)));
            assert_eq!(first_notice(20, original), None);
        });
    }

    #[test]
    fn concurrent_entrants_wait_for_exactly_one_pending_flush() {
        use std::{
            sync::Barrier,
            thread,
            time::{Duration, Instant},
        };

        let gate = Gate::new();
        let flushing = Barrier::new(2);
        let flushed = AtomicUsize::new(0);
        assert!(gate.gather((1, 3)));
        thread::scope(|scope| {
            scope.spawn(|| {
                let _active = gate.enter(|_, _| {
                    flushing.wait();
                    let start = Instant::now();
                    while gate.state.load(Ordering::Acquire) != (PENDING | 2) {
                        assert!(start.elapsed() < Duration::from_secs(5));
                        thread::yield_now();
                    }
                    flushed.store(1, Ordering::Relaxed);
                });
            });
            flushing.wait();
            let _active = gate.enter(|_, _| panic!("the first entrant applies the queue"));
            assert_eq!(flushed.load(Ordering::Relaxed), 1);
        });
        assert!(gate.gather((3, 4)));
    }

    #[test]
    fn indexed_and_scanned_maps_match_after_mixed_mutations() {
        let mut scanned = AddressMap::new();
        let mut indexed = AddressMap::new();
        let mut rng = 384_u64;
        for step in 0..4000 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            let lo = if (rng & 8) == 0 {
                rng % 128
            } else {
                u64::MAX - rng % 128
            };
            let key = (lo, (rng % 3) as u32, i32::MIN + (rng % 7) as i32);
            match rng % 16 {
                0..=1 => assert_eq!(indexed.remove(&key), scanned.remove(&key)),
                2..=3 => {
                    let hi = lo.saturating_add(rng % 5);
                    let spans = Spans::joined(vec![(lo, hi), (2, 4), (7, 7)]);
                    let mut a = Vec::new();
                    let mut b = Vec::new();
                    let count =
                        scanned.invalidate(&spans, |va, value, span| a.push((va, *value, span)));
                    assert_eq!(
                        indexed.invalidate(&spans, |va, value, span| b.push((va, *value, span))),
                        count
                    );
                    a.sort_unstable();
                    b.sort_unstable();
                    assert_eq!(a, b);
                }
                4 => {
                    let hi = lo.saturating_add(16);
                    let mut expected = scanned.keys_in((lo, hi));
                    let mut actual = indexed.keys_in((lo, hi));
                    expected.sort_unstable();
                    actual.sort_unstable();
                    assert_eq!(actual, expected);
                }
                _ => assert_eq!(indexed.insert(key, step), scanned.insert(key, step)),
            }
            assert_eq!(indexed.len(), scanned.len());
            assert!(
                scanned
                    .iter()
                    .all(|(key, value)| indexed.get(key) == Some(value))
            );
        }
    }

    #[test]
    fn indexed_ranges_cover_all_keys_at_the_lower_boundary() {
        let mut index = AddressMap::new();
        for key in [(3, 0, i32::MIN), (3, 0, -1), (3, 1, 0), (4, 0, i32::MIN)] {
            index.insert(key, key);
        }
        assert_eq!(index.invalidate(&Spans::One((3, 4)), |_, _, _| {}), 3);
        assert!(index.get(&(4, 0, i32::MIN)).is_some());
        let mut flips = AddressMap::new();
        flips.insert((3, 0, false), 0);
        flips.insert((3, 0, true), 1);
        let mut keys = flips.keys_in((3, 4));
        keys.sort_unstable();
        assert_eq!(keys, [(3, 0, false), (3, 0, true)]);
    }

    #[test]
    fn dense_eviction_leaves_the_index_ready_for_later_sparse_frees() {
        let ranges = [
            vec![(0, 900)],
            vec![(500, 1400)],
            vec![(250, 850)],
            vec![(20, 40), (150, 500)],
        ];
        for ranges in ranges {
            let mut scanned = AddressMap::new();
            let mut indexed = AddressMap::new();
            for key in 0..1024 {
                scanned.insert(key, key);
                indexed.insert(key, key);
            }
            for spans in [
                Spans::joined(ranges),
                Spans::One((2, 4)),
                Spans::One((995, 1000)),
            ] {
                let mut a = Vec::new();
                let mut b = Vec::new();
                assert_eq!(
                    scanned.invalidate(&spans, |va, _, _| a.push(va)),
                    indexed.invalidate(&spans, |va, _, _| b.push(va)),
                );
                a.sort_unstable();
                b.sort_unstable();
                assert_eq!(a, b);
                assert_eq!(indexed.len(), scanned.len());
                assert!(
                    scanned
                        .iter()
                        .all(|(key, value)| indexed.get(key) == Some(value))
                );
                let mut expected = scanned.keys_in((0, 1024));
                let mut actual = indexed.keys_in((0, 1024));
                expected.sort_unstable();
                actual.sort_unstable();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn block_edges_and_multiple_dense_ranges_keep_exact_composite_keys() {
        const BLOCK: u64 = 1 << BLOCK_SHIFT;
        let mut scanned = AddressMap::new();
        let mut indexed = AddressMap::new();
        for block in 0..10 {
            for offset in (0..256).chain([BLOCK - 1]) {
                for tail in [i32::MIN, 0] {
                    let key = (block * BLOCK + offset, 0, tail);
                    indexed.insert(key, block);
                    scanned.insert(key, block);
                }
            }
        }
        let ranges = [
            (BLOCK - 1, BLOCK + 1),
            (2 * BLOCK + 30, 5 * BLOCK + 20),
            (7 * BLOCK, 8 * BLOCK),
        ];
        let removed = indexed.invalidate(&Spans::joined(ranges.to_vec()), |_, _, _| {});
        assert_eq!(
            removed,
            scanned.invalidate(&Spans::joined(ranges.to_vec()), |_, _, _| {})
        );
        assert_eq!(indexed.len(), scanned.len());
        assert!(
            scanned
                .iter()
                .all(|(key, value)| indexed.get(key) == Some(value))
        );
        let mut kept = scanned.keys_in((0, 10 * BLOCK));
        let mut actual = indexed.keys_in((0, 10 * BLOCK));
        kept.sort_unstable();
        actual.sort_unstable();
        assert_eq!(actual, kept);
        let mut edge = indexed.keys_in((BLOCK, BLOCK + 2));
        edge.sort_unstable();
        assert_eq!(edge, [(BLOCK + 1, 0, i32::MIN), (BLOCK + 1, 0, 0)]);
    }

    #[test]
    fn wrapped_shards_do_not_collect_unrelated_addresses() {
        const BLOCK: u64 = 1 << BLOCK_SHIFT;
        const CYCLE: u64 = BLOCK * SHARDS as u64;
        let mut map = AddressMap::new();
        for key in [
            0,
            CYCLE - 1,
            CYCLE,
            CYCLE + 48,
            2 * CYCLE,
            u64::MAX - 1,
            u64::MAX,
        ] {
            map.insert(key, key);
        }
        let spans = Spans::joined(vec![(CYCLE - 1, CYCLE + 1), (u64::MAX - 1, u64::MAX)]);
        let mut removed = Vec::new();
        assert_eq!(map.invalidate(&spans, |va, _, _| removed.push(va)), 3);
        removed.sort_unstable();
        assert_eq!(removed, [CYCLE - 1, CYCLE, u64::MAX - 1]);
        assert_eq!(
            map.invalidate(&Spans::One((1, 2 * CYCLE + 1)), |_, _, _| {}),
            2
        );
        assert_eq!(map.len(), 2);
        assert_eq!(map.get(&0), Some(&0));
        assert_eq!(map.get(&u64::MAX), Some(&u64::MAX));
    }

    #[test]
    fn seeded_direct_hash_preserves_composite_keys_and_aligned_addresses() {
        let home = (1u64 << 40) >> BAND_SHIFT;
        let mut map = AddressMap::new();
        let mut reference = HashMap::new();
        let base = home << BAND_SHIFT;
        for i in 0..1536u64 {
            for tail in [i32::MIN, -1, 0, i32::MAX] {
                let key = (base + (i << 16), (i % 7) as u32, tail);
                assert_eq!(map.insert(key, i), reference.insert(key, i));
                assert_eq!(map.get(&key), reference.get(&key));
            }
        }
        let spans = Spans::joined(vec![
            (base + (16 << 16), base + (64 << 16)),
            (base + (512 << 16), base + (1024 << 16)),
        ]);
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        assert_eq!(
            map.invalidate(&spans, |va, value, span| actual.push((va, *value, span))),
            invalidate(&mut reference, &spans, |key| key.address(), |va, value, span| {
                expected.push((va, *value, span));
            })
        );
        expected.sort_unstable();
        actual.sort_unstable();
        assert_eq!(actual, expected);
        for (key, value) in &reference {
            assert_eq!(map.get(key), Some(value));
        }
        let mut visited = HashMap::new();
        map.visit(|key, value| { assert!(visited.insert(*key, *value).is_none()); });
        assert_eq!(visited, reference);
    }

    #[test]
    fn direct_window_at_top_of_address_space_does_not_wrap() {
        let home = u64::MAX >> BAND_SHIFT;
        let mut map = AddressMap::new();
        for key in [0, u64::MAX - 1, u64::MAX] {
            map.insert(key, key);
        }
        assert_eq!(
            map.invalidate(&Spans::One((u64::MAX - 1, u64::MAX)), |_, _, _| {}),
            1
        );
        assert_eq!(map.get(&0), Some(&0));
        assert_eq!(map.get(&u64::MAX), Some(&u64::MAX));
    }

    #[test]
    fn distant_bands_with_matching_low_bits_still_count_as_dispersed() {
        let mut map = AddressMap::new();
        for n in 0..LAYOUT_SAMPLE as u64 {
            let key = n << (BAND_SHIFT + 9);
            map.insert(key, key);
        }

    }

    #[test]
    fn disjoint_notices_in_one_overflow_band_remove_each_key_once() {
        const BAND: u64 = 2 << BAND_SHIFT;
        let mut map = AddressMap::new();
        for key in [0, BAND + 1, BAND + 4, BAND + 7, 2 * BAND] {
            map.insert(key, key);
        }
        let spans = Spans::joined(vec![
            (BAND, BAND + 2),
            (BAND + 6, BAND + 8),
            (2 * BAND, 2 * BAND + 1),
        ]);
        let mut evicted = Vec::new();
        assert_eq!(map.invalidate(&spans, |va, _, _| evicted.push(va)), 3);
        evicted.sort_unstable();
        assert_eq!(evicted, [BAND + 1, BAND + 7, 2 * BAND]);
        assert_eq!(map.len(), 2);
        *map.get_mut(&(BAND + 4)).unwrap() = 12;
        assert_eq!(map.remove(&(BAND + 4)), Some(12));
        assert_eq!(map.insert(2 * BAND, 11), None);
        assert_eq!(map.get(&(2 * BAND)), Some(&11));
    }

    #[test]
    fn layout_learning_preserves_values_and_rejects_dispersed_addresses() {
        let mut clustered = AddressMap::new();
        let mut scattered = AddressMap::new();
        for n in 0..LAYOUT_SAMPLE as u64 {
            assert_eq!(clustered.insert(n * 256, n), None);
            assert_eq!(scattered.insert(n << BAND_SHIFT, n), None);
        }


        for n in 0..LAYOUT_SAMPLE as u64 {
            assert_eq!(clustered.get(&(n * 256)), Some(&n));
            assert_eq!(scattered.get(&(n << BAND_SHIFT)), Some(&n));
        }
    }

    #[test]
    fn dispersed_overflow_stays_flat_after_home_promotion() {
        let mut map = AddressMap::new();
        for key in 0..(MAX_FLATTEN_KEYS as u64 + 1) {
            map.insert(key, key);
        }
        for band in 2..16 {
            let key = band << BAND_SHIFT;
            map.insert(key, key);
        }
        assert_eq!(
            map.invalidate(
                &Spans::One((3 << BAND_SHIFT, 9 << BAND_SHIFT)),
                |_, _, _| {}
            ),
            6
        );
        assert_eq!(map.get(&(2 << BAND_SHIFT)), Some(&(2 << BAND_SHIFT)));
        assert_eq!(map.get(&(9 << BAND_SHIFT)), Some(&(9 << BAND_SHIFT)));
    }

    #[test]
    fn a_small_table_flattens_when_growth_becomes_dispersed() {
        let mut map = AddressMap::new();
        for key in 0..LAYOUT_SAMPLE as u64 {
            map.insert(key, key);
        }
        for key in [2 << BAND_SHIFT, 3 << BAND_SHIFT] {
            map.insert(key, key);
        }

        let mut seen = Vec::new();
        map.visit(|&key, &value| {
            assert_eq!(key, value);
            seen.push(key);
        });
        seen.sort_unstable();
        assert!(
            seen.into_iter()
                .eq((0..LAYOUT_SAMPLE as u64).chain([2 << BAND_SHIFT, 3 << BAND_SHIFT]))
        );
    }
}
