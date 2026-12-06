mod baseline {
    include!("base.rs");
    pub(super) fn select(input: &[(usize,usize,u8)], most: usize) -> Vec<(usize,usize,usize)> {
        runs(input.iter().map(|&(id,index,weight)| Move{id,index,weight}).collect(),most)
    }
    pub(super) fn limit() -> usize { RUN }
}
#[path="candidate.rs"] mod candidate;
use std::{collections::BTreeSet, hint::black_box,time::Instant};
type Page=(usize,usize);
type Run=(usize,usize,usize);
fn expand(runs:&[Run], max:usize)->BTreeSet<Page> {
    let mut set=BTreeSet::new();
    for &(id,start,n) in runs {
        assert!(n>0 && n<=max);
        for at in start..start+n {assert!(set.insert((id,at)));}
    }
    set
}
fn reference(input:&[(usize,usize,u8)], most:usize, cpu:bool)->BTreeSet<Page> {
    let mut copy=input.to_vec();
    copy.sort_by_key(|&(id,index,w)| {
        let w=if cpu && index%4<2 {w.saturating_sub(4)} else {w};
        (std::cmp::Reverse(w),id,index)
    });
    copy.into_iter().take(most).map(|(id,index,_)|(id,index)).collect()
}
fn main() {
    let max=baseline::limit();
    for size in [4096usize,65536,262144] {
        // Entire weight classes selected: no ambiguous cutoff tie in the
        // baseline. Recent CPU pages have higher original heat (8 vs 6).
        let input:Vec<_>=(0..size).map(|i|(i/4096,i,if i%4<2 {8} else {6})).collect();
        let most=size/2;
        let wanted=reference(&input,most,false);
        let ranked_wanted=reference(&input,most,true);
        assert_ne!(wanted,ranked_wanted);
        let execute=|arm:usize| {
            let start=Instant::now();
            let (runs,delta)=if arm==0 {
                (baseline::select(black_box(&input),most),None)
            } else {
                // Both arms include construction of production Move input.
                let moves:Vec<_>=black_box(&input).iter().map(|&(id,index,weight)|candidate::Move{id,index,weight}).collect();
                let ordinary=candidate::select_runs(&moves,most,max);
                if arm==1 {(ordinary,None)} else {
                    let ranked=candidate::select_ranked_runs(&moves,most,max,10000,|_,i|if i%4<2 {9750}else{0});
                    let diff=candidate::diff_run_counts(&ordinary,&ranked);
                    (ordinary,Some((ranked,diff)))
                }
            };
            let ns=start.elapsed().as_nanos();
            assert_eq!(expand(&runs,max),wanted);
            if let Some((ranked,diff))=delta {
                assert_eq!(expand(&ranked,max),ranked_wanted);
                assert_eq!(diff,(most,most));
            }
            ns
        };
        for arm in 0..3 {execute(arm);}
        for block in 0..8 {
            let order=if block%2==0 {[0,1,2,2,1,0]}else{[2,1,0,0,1,2]};
            for arm in order {
                let ns=execute(arm);
                println!("RESIDENCY_303_EXACT version=1 size={size} block={block} arm={arm} ns={ns} ranked={} oracle=exact",arm==2);
            }
        }
    }
}
