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

/// First overlapping interval in an already sorted, joined range set.
#[inline]
pub(crate) fn intersection(ranges:&[(usize,usize)],from:usize,to:usize)->Option<(usize,usize)> {
    if from>=to {return None;}
    let i=ranges.partition_point(|&(_,end)|end<=from);
    ranges.get(i).copied().filter(|&(start,_)|start<to)
}

/// Outside the sorted, joined GPU-owned ranges, in address order.
pub(crate) fn outside(from: usize, to: usize, skip: &[(usize, usize)]) -> Vec<(usize, usize)> {
    outside_iter(from,to,skip).collect()
}

/// Allocation-free exclusion traversal. Callers supply sorted joined ranges.
pub(crate) fn outside_iter(from:usize,to:usize,skip:&[(usize,usize)]) -> impl Iterator<Item=(usize,usize)>+'_ {
    let mut at=from;
    let mut i=skip.partition_point(|&(_,b)|b<=from);
    std::iter::from_fn(move || {
        while at<to {
            match skip.get(i).copied() {
                Some((a,b)) if a<to=>{
                    i+=1;
                    let old=at;
                    at=at.max(b);
                    if old<a {return Some((old,a));}
                }
                _=>{let old=at;at=to;return Some((old,to));}
            }
        }
        None
    })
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
        self.remove(next.at,next.end);
        self.0.insert(next.at,next);
        true
    }

    pub(crate) fn remove(&mut self,from:usize,to:usize) {
        if from>=to {return;}
        let start = self.0.range(..=from).next_back()
            .filter(|(_,r)| r.end > from).map_or(from, |(&k,_)| k);
        let keys: Vec<_> = self.0.range(start..to).map(|(&k,_)| k).collect();
        for key in keys {
            let old = self.0.remove(&key).expect("existing range");
            if old.at < from {
                self.0.insert(old.at, CopyRange { end: from, ..old });
            }
            if old.end > to {
                self.0.insert(to, CopyRange {
                    at: to, offset: old.offset + (to-old.at), ..old
                });
            }
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item=&CopyRange> { self.0.values() }

    pub(crate) fn intersecting(&self, from:usize, to:usize) -> impl Iterator<Item=&CopyRange> {
        let first=self.0.range(..=from).next_back().filter(|(_,r)|r.end>from)
            .map_or(from,|(&k,_)|k);
        self.0.range(first..to).map(|(_,r)|r)
    }
}

/// A common batch contains no overlap. Sort a flat vector only in that case;
/// use the general last-writer map solely when overlap actually exists.
#[inline]
pub(crate) fn final_ranges(mut ranges:Vec<CopyRange>)->Option<Vec<CopyRange>> {
    let mut previous_end=0;
    let mut ordered=true;
    for r in &ranges{
        if r.at>=r.end || r.offset.checked_add(r.end-r.at).is_none(){return None;}
        ordered &= previous_end<=r.at;
        previous_end=r.end;
    }
    if ordered{return Some(ranges);}
    ranges.sort_unstable_by_key(|r|(r.at,r.source));
    if ranges.windows(2).all(|p|p[0].end<=p[1].at){return Some(ranges);}
    // Preserve the original ordering of same-source pieces after sorting.
    ranges.sort_by_key(|r|r.source);
    Some(adaptive_overlay(&ranges))
}

/// Keep small live interval sets contiguous even when a long input batch
/// repeatedly overwrites the same addresses. Promote only on fragmentation,
/// preserving every already resolved interval and bounding movement cost.
#[inline(never)]
fn adaptive_overlay(ranges:&[CopyRange])->Vec<CopyRange>{
    const LIMIT:usize=128;
    let mut out:Vec<CopyRange>=Vec::with_capacity(ranges.len().saturating_mul(2).min(LIMIT+2));
    for (index,&next) in ranges.iter().enumerate(){
        if out.len()>=LIMIT{
            let mut overlay=Copies(out.into_iter().map(|r|(r.at,r)).collect());
            for &r in &ranges[index..]{assert!(overlay.insert(r));}
            return overlay.0.into_values().collect();
        }
        let first=out.partition_point(|r|r.end<=next.at);
        let last=out.partition_point(|r|r.at<next.end);
        let mut replacement=[next;3];
        let mut count=0;
        if first<last && out[first].at<next.at{
            replacement[count]=CopyRange{end:next.at,..out[first]};
            count+=1;
        }
        replacement[count]=next;
        count+=1;
        if first<last && out[last-1].end>next.end{
            let old=out[last-1];
            replacement[count]=CopyRange{
                at:next.end,offset:old.offset+(next.end-old.at),..old
            };
            count+=1;
        }
        let old_len=out.len();
        let new_len=old_len-(last-first)+count;
        if new_len>old_len{out.resize(new_len,next);}
        out.copy_within(last..old_len,first+count);
        if new_len<old_len{out.truncate(new_len);}
        out[first..first+count].copy_from_slice(&replacement[..count]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_intersection_matches_linear_reference() {
        for ranges in [vec![],vec![(5,10)],joined(&[(5,9),(8,12),(15,20),(30,40)])] {
            for a in 0..=45 {
                for b in a..=45 {
                    let expected=if a==b {None}else{ranges.iter().copied().find(|&(x,y)|x<b && a<y)};
                    assert_eq!(intersection(&ranges,a,b),expected);
                    let covered=expected.is_some_and(|(x,y)|x<=a && b<=y);
                    assert_eq!(covered,a<b && ranges.iter().any(|&(x,y)|x<=a && b<=y));
                }
            }
        }
    }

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
    fn flat_batch_fast_path_matches_general_overlay() {
        let mut seed=19u64;
        for mask in [0,1,7,31] {
            for _ in 0..128 {
                let mut input=Vec::new();let mut oracle=Copies::default();
                for source in 0..64 {
                    seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let at=((seed>>32) as usize & mask)*8+source*(32-mask);
                    let r=CopyRange{at,end:at+8,source,offset:source%3};
                    assert!(oracle.insert(r));input.push(r);
                }
                assert_eq!(final_ranges(input).unwrap(),oracle.iter().copied().collect::<Vec<_>>());
            }
        }
        assert_eq!(outside_iter(3,4,&[]).collect::<Vec<_>>(),[(3,4)]);
        assert_eq!(outside_iter(0,20,&[(2,5),(8,12),(15,30)]).collect::<Vec<_>>(),[(0,2),(5,8),(12,15)]);
    }

    #[test]
    fn small_overlay_exact_last_writer_and_split_boundaries(){
        let mut seed=0x5ca1ab1eu64;
        for count in 1..=65{
            for _ in 0..128{
                let mut ranges=Vec::new();
                let mut oracle=[None;128];
                let mut general=Copies::default();
                for source in 0..count{
                    seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let at=(seed>>32) as usize%128;
                    let len=1+((seed>>16) as usize%(128-at));
                    let offset=source%17;
                    let r=CopyRange{at,end:at+len,source,offset};
                    ranges.push(r);
                    assert!(general.insert(r));
                    for (i,slot) in oracle[at..at+len].iter_mut().enumerate(){
                        *slot=Some((source,offset+i));
                    }
                }
                let actual=final_ranges(ranges).unwrap();
                assert_eq!(actual,general.iter().copied().collect::<Vec<_>>());
                let mut bytes=[None;128];
                for r in actual{
                    for (i,slot) in bytes[r.at..r.end].iter_mut().enumerate(){
                        assert!(slot.is_none());
                        *slot=Some((r.source,r.offset+i));
                    }
                }
                assert_eq!(bytes,oracle);
            }
        }
        let at=usize::MAX-100;
        let outer=CopyRange{at,end:at+50,source:0,offset:1024};
        let inner=CopyRange{at:at+10,end:at+20,source:1,offset:0};
        assert_eq!(final_ranges(vec![outer,inner]).unwrap(),[
            CopyRange{end:at+10,..outer},inner,
            CopyRange{at:at+20,offset:1044,..outer}
        ]);
        assert!(final_ranges(vec![outer,CopyRange{offset:usize::MAX,..inner}]).is_none());
    }

    #[test]
    fn adaptive_overlay_promotes_without_losing_fragmented_history(){
        let mut input=Vec::new();
        let mut oracle=Copies::default();
        for source in 0..192{
            let at=source*16;
            let r=CopyRange{at,end:at+12,source,offset:source%7};
            input.push(r);assert!(oracle.insert(r));
        }
        for source in 192..384{
            let at=(source-192)*16+4;
            let r=CopyRange{at,end:at+9,source,offset:source%11};
            input.push(r);assert!(oracle.insert(r));
        }
        assert_eq!(final_ranges(input).unwrap(),oracle.iter().copied().collect::<Vec<_>>());
        // Long, highly overlapping histories stay on the contiguous path.
        let mut input=Vec::new();
        let mut oracle=Copies::default();
        for source in 0..512{
            let at=source%17;
            let r=CopyRange{at,end:at+32,source,offset:source%5};
            input.push(r);assert!(oracle.insert(r));
        }
        assert_eq!(final_ranges(input).unwrap(),oracle.iter().copied().collect::<Vec<_>>());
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
    fn remove_preserves_unaffected_byte_sources() {
        let mut c=Copies::default();
        assert!(c.insert(CopyRange{at:10,end:50,source:3,offset:7}));
        c.remove(20,30);
        assert_eq!(c.iter().copied().collect::<Vec<_>>(),[
            CopyRange{at:10,end:20,source:3,offset:7},
            CopyRange{at:30,end:50,source:3,offset:27},
        ]);
        c.remove(0,100);
        assert_eq!(c.iter().count(),0);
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
