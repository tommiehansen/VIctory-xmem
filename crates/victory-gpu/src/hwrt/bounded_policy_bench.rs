#[path="freed.rs"] mod freed;
#[path="meshlet_cache.rs"] mod meshlet_cache;
#[path="meshlet_cache_previous.rs"] mod meshlet_cache_previous;

#[test]
fn bounded_policy_exact_replay() {
    use std::{hint::black_box,time::Instant,sync::Arc};
    for (scenario,budget) in [("hot",512u64<<20),("streaming",512u64<<20),("pressure",64u64<<20)] {
        let ops:Vec<_>=(0..100_000u64).map(|i|{
            let k=if scenario=="hot" {i%2048} else if i%4!=0 {i%2048} else {i+2048};
            ((k*256,12,false),i/128,64u64<<10)
        }).collect();
        macro_rules! replay {
            ($m:ident) => {{
                let mut c=$m::MeshletCache::<Arc<u64>>::new(true,budget);
                let mut digest=0u64;
                let start=Instant::now();
                for &(key,now,charge) in black_box(&ops) {
                    if let Some(v)=c.get(&key,now) {digest=digest.wrapping_add(**v);}
                    else {
                        let value=Arc::new(key.0);
                        digest=digest.wrapping_add(*value);
                        let dropped=c.insert(key,value,charge,now);
                        for v in dropped {digest=digest.wrapping_add(*v^0x5a5a);}
                    }
                }
                let elapsed=start.elapsed().as_nanos();
                let s=c.stats();
                (elapsed,(digest,s.entries,s.bytes,s.peak,s.hits,s.misses,s.evicted,s.expired,s.freed,s.oversized))
            }}
        }
        let a=replay!(meshlet_cache_previous).1;
        assert_eq!(a,replay!(meshlet_cache).1);
        for block in 0..8 {
            for new in if block%2==0 {[false,true,true,false]} else {[true,false,false,true]} {
                let (t,d)=if new {replay!(meshlet_cache)} else {replay!(meshlet_cache_previous)};
                assert_eq!(a,d);
                println!("bounded_policy,{scenario},{block},{new},{t}");
            }
        }
    }
}
