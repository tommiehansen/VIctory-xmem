#[cfg(target_arch = "x86_64")]
#[test]
fn dev_gather_exact() {
    assert!(accelerated(), "AVX2 activation required");
    let mut checks = 0u64;
    let t = Tables::parse(&tables()).unwrap();
    for n in [4usize, 8, 12, 16] {
        let widths: Vec<u8> = (0..n).map(|i| 3 + (i % 5) as u8).collect();
        for per in [1, 2] {
            for blocks in [1, 17, 300, 1000] {
                let records = random_records(&widths, per, blocks, false);
                let src = stream(&t, &widths, per, &records);
                let expected = records.concat();
                for len in [src.len(), 0, 1, src.len()/2, src.len()-1] {
                    let mut a = vec![0xa5; expected.len()];
                    let mut b = a.clone();
                    let ra = lanes(&t, &widths, per, blocks, &src[..len], &mut a, false);
                    let rb = lanes(&t, &widths, per, blocks, &src[..len], &mut b, true);
                    assert_eq!(ra, rb, "lanes {n} per {per} blocks {blocks} len {len}");
                    assert_eq!(a,b);
                    if len == src.len() {
                        assert!(ra.is_ok());
                        assert_eq!(a,expected);
                    }
                    checks += 1;
                }
            }
        }
    }
    for (i, &(widths, per)) in LAYOUTS.iter().enumerate() {
        let (bc, block) = [(1u8,8usize),(3,16),(4,8),(5,16),(6,16),(7,16)][i];
        for blocks in [1,17,300] {
            let mut records = random_records(widths,per,blocks,bc==7);
            if bc==6 { for r in &mut records { r[30] %= 14; } }
            let src = stream(&t,widths,per,&records);
            for len in [src.len(),0,1,src.len()/2,src.len()-1] {
                let mut a = vec![0xa5;blocks*block];
                let mut b = a.clone();
                let ra = decode_with(bc,&src[..len],&mut a,&t,false);
                let rb = decode_with(bc,&src[..len],&mut b,&t,true);
                assert_eq!(ra,rb,"BC{bc} blocks {blocks} len {len}");
                assert_eq!(a,b);
                if len==src.len() { assert!(ra.is_ok()); }
                checks += 1;
            }
        }
    }
    let mut raw = tables();
    for m in 0..MODELS {
        let used = m/16+2;
        for b in 0..BUCKETS {
            let f = if b>=used { 0u16 }
                else if b==1 { (65537u32-(1u32<<(used-1))) as u16 }
                else { 1 };
            let at = (m*BUCKETS+b)*2;
            raw[at..at+2].copy_from_slice(&f.to_le_bytes());
        }
    }
    for t in [Tables::builtin().unwrap(),Tables::parse(&raw).unwrap()] {
        for model in 0..MODELS as u8 {
            let m = usize::from(model);
            let mut slots: Vec<u32> = (0..65536u32).step_by(if m==0 || m==127 {1} else {257}).collect();
            for &edge in &t.start[m] {
                slots.extend([edge.saturating_sub(1),edge,edge+1]);
            }
            slots.retain(|&s|s<65536);
            slots.extend([0,1,65535]);
            while slots.len()%16!=0 {slots.push(0);}
            for chunk in slots.chunks_exact(16) {
                for high in [0x100u32,0x1234,0xffff] {
                    let xs = std::array::from_fn(|i|high<<16|chunk[i]);
                    let (sym,next) = x86::decode_step(&t,model,&xs);
                    for i in 0..16 {
                        if xs[i]<=LOW {continue;}
                        let mut lane = Lane {phase:3,model,x:xs[i],left:1,..Default::default()};
                        lane.step(&t);
                        assert_eq!((lane.out,lane.x),(Some(sym[i] as u8),next[i]),"model {model} state {}",xs[i]);
                        checks += 1;
                    }
                }
            }
        }
    }
    println!("DEV_GATHER_EXACT checks={checks}");
}

#[cfg(target_arch = "x86_64")]
#[test]
#[ignore = "physical paired benchmark"]
fn dev_gather_timing() {
    assert!(accelerated(),"AVX2 activation required");
    let t = Tables::parse(&tables()).unwrap();
    for (i,&(widths,per)) in LAYOUTS.iter().enumerate() {
        let (bc,block) = [(1u8,8usize),(3,16),(4,8),(5,16),(6,16),(7,16)][i];
        for blocks in [256usize,4096] {
            let mut records = random_records(widths,per,blocks,bc==7);
            if bc==6 { for r in &mut records {r[30] %= 14;} }
            let src = stream(&t,widths,per,&records);
            let expected = records.concat();
            let mut expected_full = vec![0u8;blocks*block];
            decode_with(bc,&src,&mut expected_full,&t,false).unwrap();
            let mut out = vec![0u8;expected.len()];
            let mut full = vec![0u8;expected_full.len()];
            for phase in ["lanes","full"] {
                let reps = 65536/blocks;
                let mut execute = || {
                    if phase=="lanes" {
                        lanes(&t,widths,per,blocks,std::hint::black_box(&src),std::hint::black_box(&mut out),true).unwrap();
                    } else {
                        decode_with(bc,std::hint::black_box(&src),std::hint::black_box(&mut full),&t,true).unwrap();
                    }
                };
                for _ in 0..4 { execute(); }
                let started = std::time::Instant::now();
                for _ in 0..reps { execute(); }
                let ns = started.elapsed().as_nanos();
                if phase=="lanes" {assert_eq!(out,expected);} else {assert_eq!(full,expected_full);}
                println!("DEV_GATHER_TIMING bc={bc} blocks={blocks} phase={phase} reps={reps} ns={ns}");
            }
        }
    }
}
