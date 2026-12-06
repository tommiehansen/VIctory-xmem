// SPDX-License-Identifier: GPL-3.0-or-later
//! Event-time copy ordering. The exclusion split is adapted from Larp
//! heapfeed.rs (a02f9164) and Mandy #151. Copy intervals are submission
//! data, not ownership: the unified registry must supply exclusions.

use std::collections::BTreeMap;

pub(crate) fn joined(ranges: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<_> = ranges.iter().copied().filter(|(a,b)| a < b).collect();
    ranges.sort_unstable();
    let mut out: Vec<(usize,usize)> = Vec::new();
    for (a,b) in ranges {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a,b)),
        }
    }
    out
}

/// Outside the sorted, joined GPU-owned ranges, in address order.
pub(crate) fn outside(from: usize, to: usize, skip: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = from;
    for &(a,b) in skip {
        if b <= at { continue; }
        if a >= to { break; }
        if at < a { out.push((at, a)); }
        at = at.max(b);
        if at >= to { break; }
    }
    if at < to { out.push((at,to)); }
    out
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CopyRange {
    pub(crate) at: usize,
    pub(crate) end: usize,
    pub(crate) source: usize,
    pub(crate) offset: usize,
}

#[derive(Default)]
pub(crate) struct Copies(BTreeMap<usize, CopyRange>);

impl Copies {
    /// Last announcement wins per byte, including partial overlap. Record
    /// disjoint destination ranges; no overlapping GPU copy write hazards.
    pub(crate) fn insert(&mut self, next: CopyRange) -> bool {
        if next.at >= next.end || next.offset.checked_add(next.end-next.at).is_none() {
            return false;
        }
        let start = self.0.range(..=next.at).next_back()
            .filter(|(_,r)| r.end > next.at).map_or(next.at, |(&k,_)| k);
        let keys: Vec<_> = self.0.range(start..next.end).map(|(&k,_)| k).collect();
        for key in keys {
            let old = self.0.remove(&key).expect("existing range");
            if old.at < next.at {
                self.0.insert(old.at, CopyRange { end: next.at, ..old });
            }
            if old.end > next.end {
                self.0.insert(next.end, CopyRange {
                    at: next.end, offset: old.offset + (next.end-old.at), ..old
                });
            }
        }
        self.0.insert(next.at,next);
        true
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item=&CopyRange> { self.0.values() }

    pub(crate) fn intersecting(&self, from:usize, to:usize) -> impl Iterator<Item=&CopyRange> {
        let first=self.0.range(..=from).next_back().filter(|(_,r)|r.end>from)
            .map_or(from,|(&k,_)|k);
        self.0.range(first..to).map(|(_,r)|r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusions_are_exact_even_for_unsorted_overlapping_ranges() {
        let own=joined(&[(15,20),(5,9),(8,12),(30,40),(2,2)]);
        assert_eq!(outside(0,32,&own),[(0,5),(12,15),(20,30)]);
        assert!(outside(6,9,&own).is_empty());
    }
    #[test]
    fn overlapping_announcements_match_independent_byte_oracle() {
        let mut copies=Copies::default();
        let mut oracle=[None;256];
        let mut seed=0x5ca1ab1eu64;
        for source in 0..2000 {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let at=(seed>>32) as usize%256;
            let len=1+((seed>>16) as usize%(256-at));
            let offset=source%17;
            assert!(copies.insert(CopyRange{at,end:at+len,source,offset}));
            for (i,slot) in oracle[at..at+len].iter_mut().enumerate() {
                *slot=Some((source,offset+i));
            }
            let mut actual=[None;256];
            for r in copies.iter() {
                for (i,slot) in actual[r.at..r.end].iter_mut().enumerate() {
                    assert!(slot.is_none(),"overlap");
                    *slot=Some((r.source,r.offset+i));
                }
            }
            assert_eq!(actual,oracle);
        }
    }
    #[test]
    fn split_at_high_address_uses_relative_offset_without_overflow() {
        let mut copies=Copies::default();
        let at=usize::MAX-100;
        assert!(copies.insert(CopyRange{at,end:at+50,source:0,offset:1024}));
        assert!(copies.insert(CopyRange{at:at+10,end:at+20,source:1,offset:0}));
        assert_eq!(copies.iter().last().unwrap().offset,1044);
    }
    #[test]
    fn invalid_copy_does_not_change_previous_ranges() {
        let mut copies=Copies::default();
        let good=CopyRange{at:4,end:10,source:0,offset:0};
        assert!(copies.insert(good));
        assert!(!copies.insert(CopyRange{at:10,end:11,source:0,offset:usize::MAX}));
        assert!(!copies.insert(CopyRange{at:5,end:5,source:0,offset:0}));
        assert_eq!(copies.iter().copied().collect::<Vec<_>>(),[good]);
    }
}
