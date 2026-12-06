//! Lean builder ownership uses disjoint aligned/unaligned hash sets.
//! Range frees probe aligned addresses directly for small spans, and scan
//! only when doing so is cheaper. No alignment assumption affects correctness.
use super::freed::DirectHashBuilder;
use std::collections::HashSet;
const STRIDE: u64 = 256;
type Set = HashSet<u64, DirectHashBuilder>;

pub(crate) struct LeanReal {
    aligned: Set,
    unaligned: Set,
}

impl Default for LeanReal {
    fn default() -> Self {
        Self {
            aligned: HashSet::with_hasher(DirectHashBuilder::seeded()),
            unaligned: HashSet::with_hasher(DirectHashBuilder::seeded()),
        }
    }
}

impl LeanReal {
    #[inline]
    fn set(&self, key: u64) -> &Set {
        if key & (STRIDE - 1) == 0 { &self.aligned } else { &self.unaligned }
    }

    #[inline]
    fn set_mut(&mut self, key: u64) -> &mut Set {
        if key & (STRIDE - 1) == 0 { &mut self.aligned } else { &mut self.unaligned }
    }

    #[inline]
    pub(crate) fn contains(&self, key: &u64) -> bool { self.set(*key).contains(key) }
    #[inline]
    pub(crate) fn insert(&mut self, key: u64) -> bool { self.set_mut(key).insert(key) }
    #[inline]
    pub(crate) fn remove(&mut self, key: &u64) -> bool { self.set_mut(*key).remove(key) }
    pub(crate) fn len(&self) -> usize { self.aligned.len() + self.unaligned.len() }

    pub(crate) fn forget(&mut self, lo: u64, hi: u64) -> usize {
        if lo >= hi { return 0; }
        let before = self.len();
        if let Some(first) = lo.checked_next_multiple_of(STRIDE).filter(|first| *first < hi) {
            let count = (hi - 1 - first) / STRIDE + 1;
            // Small ranges: O(number of possible aligned addresses), not
            // O(all retained addresses). Large ranges scan existing entries.
            if count <= (self.aligned.len() as u64 / 2).max(16) {
                for i in 0..count {
                    self.aligned.remove(&(first + i * STRIDE));
                }
            } else {
                self.aligned.retain(|v| *v < lo || *v >= hi);
            }
        }
        if !self.unaligned.is_empty() {
            self.unaligned.retain(|v| *v < lo || *v >= hi);
        }
        before - self.len()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool { self.len() == 0 }

    #[cfg(test)]
    pub(crate) fn snapshot(&self) -> std::collections::BTreeSet<u64> {
        self.aligned.iter().chain(&self.unaligned).copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn lean_real_exact_mixed_alignment_and_upper_boundary() {
        let mut r = LeanReal::default();
        for v in [0,1,255,256,257,511,512,u64::MAX-255,u64::MAX-1,u64::MAX] {
            r.insert(v);
        }
        assert_eq!(r.forget(1,256),2);
        assert_eq!(r.forget(256,512),3);
        assert_eq!(r.forget(u64::MAX-255,u64::MAX),2);
        assert_eq!(r.snapshot(),BTreeSet::from([0,512,u64::MAX]));
        assert_eq!(r.forget(u64::MAX,u64::MAX),0);
    }

    #[test]
    fn lean_real_range_churn_matches_ordered_oracle() {
        let mut r = LeanReal::default();
        let mut oracle = BTreeSet::new();
        let mut state = 0x9e3779b97f4a7c15u64;
        for i in 0..50000 {
            state ^= state<<13;state ^= state>>7;state ^= state<<17;
            let k = (state % 8192)*STRIDE + if i%7==0 {state%255+1} else {0};
            match i%4 {
                0 => assert_eq!(r.insert(k),oracle.insert(k)),
                1 => assert_eq!(r.remove(&k),oracle.remove(&k)),
                2 => assert_eq!(r.contains(&k),oracle.contains(&k)),
                _ => {
                    let hi=k.saturating_add(if i%31==0 {0x40000} else {1024});
                    let old=oracle.len();
                    oracle.retain(|v| *v<k || *v>=hi);
                    assert_eq!(r.forget(k,hi),old-oracle.len());
                }
            }
        }
        assert_eq!(r.snapshot(),oracle);
    }
}
