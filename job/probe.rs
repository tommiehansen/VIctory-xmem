
#[cfg(test)]
#[test]
fn batch14_joinable_production_probe() {
    use std::{hint::black_box,time::Instant};
    let host=host().expect("actual D3D12 device");
    let ahead:Vec<_>=(0..128).map(|_|host.new_list().unwrap()).collect();
    let refs:Vec<_>=ahead.iter().collect();
    let next=host.new_list().unwrap();
    // Metadata only: these addresses are never submitted or dereferenced.
    for (i,l) in ahead.iter().enumerate() {
        let mut d=l.deferred();
        for n in 0..32 {
            let at=0x10000+i*4096+n*64;
            d.writes.push((at,crate::queue::Written::Value(n as u64),32));
            d.writes.push((at+16,crate::queue::Written::Value(1),32));
        }
    }
    for (name,count,kind,expected,iters) in [
        ("empty-single",1,0,true,1024),
        ("empty-batch8",8,0,true,512),
        ("empty-batch24",24,0,true,256),
        ("empty-batch128",128,0,true,64),
        ("fill-miss-single",1,1,true,512),
        ("fill-miss-batch24",24,1,true,128),
        ("fill-overlap-batch24",24,2,false,128),
        ("fill-touch-batch128",128,3,true,32),
        ("copy-refusal",24,4,false,2048),
        ("run-refusal",24,5,false,2048),
    ] {
        {
            let mut d=next.deferred();
            d.copies=match kind {
                0=>vec![],
                1=>vec![Step::Fill(0,0x800000,64)],
                2=>vec![Step::Fill(0,0x1002f,2)],
                3=>vec![Step::Fill(0,0x10030,16)],
                4=>vec![Step::Copy(0x900000,0x800000,4)],
                _=>vec![Step::Run(Box::new(||{}))],
            };
        }
        let runs=&[&next];
        for _ in 0..8 {
            assert_eq!(joinable(refs[..count].iter().copied(),runs),expected);
        }
        for sample in 0..17 {
            let start=Instant::now();
            let mut result=0;
            for _ in 0..iters {
                result+=usize::from(black_box(joinable(black_box(refs[..count].iter().copied()),black_box(runs))));
            }
            let ns=start.elapsed().as_nanos();
            assert_eq!(result,if expected{iters}else{0});
            println!("BATCH14_JOINABLE case={name} sample={sample} iters={iters} accepted={result} ns={ns}");
        }
    }
    next.deferred().copies.clear();
    for list in &ahead {list.deferred().writes.clear();}
    println!("BATCH14_JOINABLE_PRODUCTION 10 exact workloads, actual admission function; not full submission timing");
}
