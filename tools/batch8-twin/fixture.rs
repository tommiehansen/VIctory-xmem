    #[cfg(windows)]
    #[test]
    fn batch8_twin_independent() {
        let host=crate::host::host().expect("host");
        let null=std::ptr::null();
        let desc=ResourceDesc { flags:6, ..texture(4,4,55,1) };
        let mut resources=Vec::new();
        for _ in 0..32 {
            let mut depth=null;
            assert_eq!(create_committed(null,&PROPERTIES,0,&desc,0x10,
                null.cast(),&RESOURCE_IIDS[0],&mut depth),S_OK);
            assert!(twin_resource(depth).is_some());
            resources.push(depth);
        }
        for (count,mode) in [(0usize,0),(1,0),(32,0),(1,1),(32,1),(32,2),(1,2)] {
            let measure=|| {
                let list=host.new_list().expect("recording");
                for &depth in &resources[..count] {assert!(list.twin_use(depth,true,false));}
                let mut elapsed=0u128;
                let mut writers=0;
                for i in 0..2048 {
                    let started=std::time::Instant::now();
                    if mode==1 || mode==2 && i%16==0 {
                        assert!(list.twin_use(resources[i%count],true,true));
                        writers+=1;
                    }
                    list.twins_written();
                    elapsed+=started.elapsed().as_nanos();
                }
                let states=list.batch8_twin_states();
                assert_eq!(states.len(),count);
                assert!(states.iter().all(|(writing,_)|!*writing));
                if mode==0 {assert!(states.iter().all(|(_,behind)|*behind==[None,Some(false)]));}
                list.close();
                elapsed
            };
            for _ in 0..4 {let _=measure();}
            for block in 0..8 {
                let elapsed=measure();
                println!("BATCH8_TWIN_ARM count={count} mode={mode} block={block} ns={elapsed} exact");
            }
        }
        for depth in resources {object::slot::<extern "system" fn(This)->u32>(depth,0x10)(depth);}
    }


