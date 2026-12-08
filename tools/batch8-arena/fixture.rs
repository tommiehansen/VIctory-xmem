
#[cfg(test)]
#[test]
fn batch8_arena_independent() {
    let host=host().expect("host");
    for requests in [1usize,2,32] {
        for block in 0..12 {
            let recording=host.new_list().expect("recording");
            let sources:Vec<Vec<u8>>=(0..requests).map(|i|vec![i as u8; if i%2==0{777}else{513}]).collect();
            let started=std::time::Instant::now();
            let mut slices=Vec::new();
            for i in 0..requests {
                let size=if i%2==0{777}else{513};
                let (buffer,offset,data)=ARM_CALL.expect("upload");
                unsafe {data.write_bytes(i as u8,size as usize);}
                slices.push((buffer,offset,data,size));
            }
            let elapsed=started.elapsed().as_nanos();
            let d=recording.deferred();
            assert_eq!(d.copies.len(),requests);
            assert_eq!(d.uploads.len(),ARM_ALLOCS);
            for (i,(_,offset,data,size)) in slices.iter().enumerate() {
                assert!(matches!(d.copies[i],Step::Fill(dst,src,len) if dst==*data as usize && src==sources[i].as_ptr() as usize && len==*size as usize));
                assert_eq!(offset%512,0);
                assert!(unsafe{std::slice::from_raw_parts(*data,*size as usize)}.iter().all(|&b|b==i as u8));
            }
            drop(d);
            if block>=4 {println!("BATCH8_ARENA_ARM requests={requests} block={block} ns={elapsed} exact");}
        }
    }
}
