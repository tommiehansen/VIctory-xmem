//! Lean builder ownership uses disjoint aligned and exceptional-address
//! stores. Small frees probe aligned slots and exceptional pages directly;
//! neither store assumes alignment for correctness.
use std::hash::{BuildHasher, Hasher, RandomState};

// identical seeded hash from the historical HWRT registry; kept local for independent qualification
#[derive(Clone, Copy)]
struct DirectHashBuilder(u64);

struct DirectHash(u64);

impl DirectHashBuilder {
    fn seeded() -> Self { Self(RandomState::new().hash_one(0u64)) }
}

impl BuildHasher for DirectHashBuilder {
    type Hasher = DirectHash;

    #[inline]
    fn build_hasher(&self) -> DirectHash {
        DirectHash(self.0)
    }
}

impl Hasher for DirectHash {
    #[inline]
    fn finish(&self) -> u64 {
        // SplitMix64 finalizer: diffuse high address bits into low bucket bits.
        let mut h = self.0;
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        h ^ (h >> 31)
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(21) ^ value).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    #[inline]
    fn write_u32(&mut self, value: u32) {
        self.write_u64(u64::from(value));
    }

    #[inline]
    fn write_i32(&mut self, value: i32) {
        self.write_u32(value as u32);
    }

    #[inline]
    fn write_u8(&mut self, value: u8) {
        self.write_u64(u64::from(value));
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u8(byte);
        }
    }
}


use std::collections::{HashSet, HashMap, hash_map::Entry};
const STRIDE: u64 = 256;
const PAGE_SHIFT: u32 = 12;
const PAGE: u64 = 1 << PAGE_SHIFT;
type Set = HashSet<u64, DirectHashBuilder>;

enum Bucket {
    One(u16),
    Many(Vec<u16>),
}

impl Bucket {
    fn contains(&self, off: u16) -> bool {
        match self {
            Self::One(v) => *v == off,
            Self::Many(v) => v.binary_search(&off).is_ok(),
        }
    }

    fn insert(&mut self, off: u16) -> bool {
        match self {
            Self::One(v) if *v == off => false,
            Self::One(v) => {
                let (a,b) = ((*v).min(off), (*v).max(off));
                *self = Self::Many(vec![a,b]);
                true
            }
            Self::Many(v) => match v.binary_search(&off) {
                Ok(_) => false,
                Err(i) => { v.insert(i,off); true }
            },
        }
    }

    fn forget(&mut self, lo: u16, hi: u16) -> (usize,bool) {
        match self {
            Self::One(v) => {
                let removed = lo <= *v && *v < hi;
                (usize::from(removed),removed)
            }
            Self::Many(v) => {
                let first = v.partition_point(|x| *x < lo);
                let last = v.partition_point(|x| *x < hi);
                let n = last - first;
                v.drain(first..last);
                let empty = v.is_empty();
                if v.len() == 1 { *self = Self::One(v[0]); }
                (n,empty)
            }
        }
    }

    #[cfg(test)]
    fn visit(&self, mut f: impl FnMut(u16)) {
        match self { Self::One(v)=>f(*v), Self::Many(v)=>v.iter().copied().for_each(f) }
    }
}

struct Exceptional {
    pages: HashMap<u64, Bucket, DirectHashBuilder>,
    len: usize,
}

impl Default for Exceptional {
    fn default() -> Self {
        Self { pages: HashMap::with_hasher(DirectHashBuilder::seeded()), len: 0 }
    }
}

impl Exceptional {
    #[inline]
    fn split(key: u64) -> (u64,u16) {
        (key >> PAGE_SHIFT, (key & (PAGE - 1)) as u16)
    }

    fn contains(&self, key: u64) -> bool {
        let (page,off) = Self::split(key);
        self.pages.get(&page).is_some_and(|b| b.contains(off))
    }

    fn insert(&mut self, key: u64) -> bool {
        let (page,off) = Self::split(key);
        let added = match self.pages.entry(page) {
            Entry::Vacant(e) => { e.insert(Bucket::One(off)); true }
            Entry::Occupied(mut e) => e.get_mut().insert(off),
        };
        self.len += usize::from(added);
        added
    }

    fn remove(&mut self, key: u64) -> bool {
        let (page,off) = Self::split(key);
        let Entry::Occupied(mut e) = self.pages.entry(page) else { return false };
        let (n,empty) = e.get_mut().forget(off,off+1);
        if empty { e.remove(); }
        self.len -= n;
        n != 0
    }

    fn forget(&mut self, lo: u64, hi: u64) -> usize {
        if self.len == 0 { return 0; }
        let first = lo >> PAGE_SHIFT;
        let last = (hi - 1) >> PAGE_SHIFT;
        let bounds = |page: u64| {
            let base = page << PAGE_SHIFT;
            (lo.saturating_sub(base).min(PAGE) as u16, hi.saturating_sub(base).min(PAGE) as u16)
        };
        let mut removed=0;
        if last-first+1 <= (self.pages.len() as u64/2).max(16) {
            for page in first..=last {
                if let Entry::Occupied(mut e) = self.pages.entry(page) {
                    let (lo,hi)=bounds(page);
                    let (n,empty)=e.get_mut().forget(lo,hi);
                    removed+=n;
                    if empty {e.remove();}
                }
            }
        } else {
            self.pages.retain(|&page,b| {
                if page<first || page>last {return true;}
                let (lo,hi)=bounds(page);
                let (n,empty)=b.forget(lo,hi);
                removed+=n;
                !empty
            });
        }
        self.len-=removed;
        removed
    }
}

pub(crate) struct LeanReal {
    aligned: Set,
    unaligned: Exceptional,
}

impl Default for LeanReal {
    fn default() -> Self {
        Self {
            aligned: HashSet::with_hasher(DirectHashBuilder::seeded()),
            unaligned: Exceptional::default(),
        }
    }
}

impl LeanReal {
    #[inline]
    pub(crate) fn contains(&self, key: &u64) -> bool {
        if key & (STRIDE-1)==0 {self.aligned.contains(key)} else {self.unaligned.contains(*key)}
    }

    #[inline]
    pub(crate) fn insert(&mut self, key: u64) -> bool {
        if key & (STRIDE-1)==0 {self.aligned.insert(key)} else {self.unaligned.insert(key)}
    }

    #[inline]
    pub(crate) fn remove(&mut self, key: &u64) -> bool {
        if key & (STRIDE-1)==0 {self.aligned.remove(key)} else {self.unaligned.remove(*key)}
    }

    pub(crate) fn len(&self) -> usize { self.aligned.len()+self.unaligned.len }

    pub(crate) fn forget(&mut self, lo: u64, hi: u64) -> usize {
        if lo >= hi {return 0;}
        let before=self.len();
        if let Some(first)=lo.checked_next_multiple_of(STRIDE).filter(|first|*first<hi) {
            let count=(hi-1-first)/STRIDE+1;
            if count <= (self.aligned.len() as u64/2).max(16) {
                for i in 0..count {self.aligned.remove(&(first+i*STRIDE));}
            } else {self.aligned.retain(|v|*v<lo||*v>=hi);}
        }
        self.unaligned.forget(lo,hi);
        before-self.len()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool { self.len()==0 }

    #[cfg(test)]
    pub(crate) fn snapshot(&self) -> std::collections::BTreeSet<u64> {
        let mut out:std::collections::BTreeSet<_>=self.aligned.iter().copied().collect();
        for (&page,b) in &self.unaligned.pages {
            b.visit(|off|{out.insert((page<<PAGE_SHIFT)+u64::from(off));});
        }
        out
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
    #[test]
    #[ignore = "paired native timing of the actual lean ownership registry"]
    fn lean_real_lifetime_paired_bench() {
        use std::{hint::black_box, time::Instant};

        // The reference is the original HashSet with exact half-open free semantics.
        // Set-up and full state comparison are outside the measured interval.
        for mixed in [false, true] {
            let keys: Vec<u64> = (0..8192u64)
                .map(|n| n * STRIDE + if mixed && n % 7 == 0 { n % 255 + 1 } else { 0 })
                .collect();
            for work in ["lookup", "insert", "remove", "sparse", "dense"] {
                let mut expected = keys.iter().copied().collect::<BTreeSet<_>>();
                match work {
                    "lookup" => {}
                    "insert" => {
                        expected.extend((8192..10240u64).map(|n| n * STRIDE));
                    }
                    "remove" => {
                        for key in keys.iter().step_by(4) { expected.remove(key); }
                    }
                    "sparse" => {
                        for n in 0..64u64 {
                            let lo = n * 32 * STRIDE;
                            expected.retain(|v| *v < lo || *v >= lo + 1024);
                        }
                    }
                    "dense" => {
                        expected.retain(|v| *v < 1024 * STRIDE || *v >= 7168 * STRIDE);
                    }
                    _ => unreachable!(),
                }
                let run = |candidate: bool| -> u128 {
                    let mut flat: HashSet<u64> = HashSet::new();
                    let mut indexed = LeanReal::default();
                    for &key in &keys {
                        if candidate { indexed.insert(key); } else { flat.insert(key); }
                    }
                    let mut hits = 0usize;
                    let now = Instant::now();
                    if candidate {
                        match work {
                            "lookup" => for &key in &keys {
                                hits += usize::from(indexed.contains(black_box(&key)));
                                hits += usize::from(indexed.contains(black_box(&(key + (1 << 40)))));
                            },
                            "insert" => for n in 8192..10240u64 {
                                black_box(indexed.insert(black_box(n * STRIDE)));
                            },
                            "remove" => for key in keys.iter().step_by(4) {
                                black_box(indexed.remove(black_box(key)));
                            },
                            "sparse" => for n in 0..64u64 {
                                let lo = n * 32 * STRIDE;
                                black_box(indexed.forget(black_box(lo), black_box(lo + 1024)));
                            },
                            "dense" => { black_box(indexed.forget(black_box(1024 * STRIDE), black_box(7168 * STRIDE))); },
                            _ => unreachable!(),
                        }
                    } else {
                        match work {
                            "lookup" => for &key in &keys {
                                hits += usize::from(flat.contains(black_box(&key)));
                                hits += usize::from(flat.contains(black_box(&(key + (1 << 40)))));
                            },
                            "insert" => for n in 8192..10240u64 {
                                black_box(flat.insert(black_box(n * STRIDE)));
                            },
                            "remove" => for key in keys.iter().step_by(4) {
                                black_box(flat.remove(black_box(key)));
                            },
                            "sparse" => for n in 0..64u64 {
                                let lo = black_box(n * 32 * STRIDE);
                                let hi = black_box(lo + 1024);
                                flat.retain(|v| *v < lo || *v >= hi);
                            },
                            "dense" => {
                                let lo = black_box(1024 * STRIDE);
                                let hi = black_box(7168 * STRIDE);
                                flat.retain(|v| *v < lo || *v >= hi);
                            },
                            _ => unreachable!(),
                        }
                    }
                    let ns = now.elapsed().as_nanos();
                    if work == "lookup" { assert_eq!(hits, keys.len()); }
                    let actual = if candidate { indexed.snapshot() } else { flat.into_iter().collect() };
                    assert_eq!(actual, expected);
                    ns
                };
                for arm in [false, true] { black_box(run(arm)); }
                for block in 0..8 {
                    let arms = if block % 2 == 0 { [false, true, true, false] } else { [true, false, false, true] };
                    for arm in arms {
                        let ns = run(arm);
                        println!("LEAN_LIFETIME,{mixed},{work},{block},{arm},{ns}");
                    }
                }
            }
        }
    }

}
