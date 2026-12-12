    fn dev3_sparse_clear_case(n: usize, mapped: usize, timed: bool) {
        use std::{hint::black_box,time::Instant};
        let count = mapped + 1;
        let mut allocated = count;
        let mut pages = vec![0usize; count];
        assert_eq!(XMemAllocatePhysicalPages(GRAPHICS, &mut allocated, pages.as_mut_ptr()), 1);
        assert_eq!(allocated, count);
        let source: Vec<u8> = (0..count*PAGE).map(|i| ((i/PAGE)*31+(i%PAGE)*7+(i>>8)) as u8).collect();
        assert!(write_physical(&pages,0,&source));
        let addr=XMemVirtualAlloc(std::ptr::null_mut(),(n+1)*PAGE,PAGES_64K|MEM_RESERVE,GRAPHICS,PAGE_READWRITE);
        assert!(!addr.is_null());
        let base=addr as usize;
        let sentinel=(base+n*PAGE) as *mut std::ffi::c_void;
        assert_eq!(XMemMapPhysicalPages(sentinel,1,pages[mapped..].as_ptr()),sentinel);
        let chunks=if mapped==0{0}else if mapped==n{1}else{4};
        let span=if chunks==0{0}else{mapped/chunks};
        let map=||{
            for i in 0..chunks{
                let at=(base+i*(n/chunks)*PAGE) as *mut std::ffi::c_void;
                assert_eq!(XMemMapPhysicalPages(at,span,pages[i*span..].as_ptr()),at);
            }
        };
        let check=|at:usize,first:usize,len:usize|{
            let expected=&source[first*PAGE..(first+len)*PAGE];
            let gpu=victory_gpu::um::benchmark_batch9_readback(at,len*PAGE);
            assert_eq!(gpu.as_slice(),expected);
            let cpu=unsafe{std::slice::from_raw_parts(at as *const u8,len*PAGE)};
            assert_eq!(cpu,expected);
        };
        let check_mapped=||{
            for i in 0..chunks{check(base+i*(n/chunks)*PAGE,i*span,span);}
            check(base+n*PAGE,mapped,1);
        };
        let close=||assert_eq!(XMemMapPhysicalPages(black_box(addr),black_box(n),std::ptr::null()),addr);
        let check_closed=||{
            let p=physical();
            assert!((0..n).all(|i|!p.views.contains_key(&(base+i*PAGE))));
            assert!(p.views.contains_key(&(base+n*PAGE)));
        };
        map();
        check_mapped();
        if mapped<n{
            let p=physical();
            assert!(p.views.capacity()<=n/8,"sparse path not eligible: capacity={} n={n}",p.views.capacity());
        }
        close();
        check_closed();
        check(base+n*PAGE,mapped,1);
        map();
        check_mapped();
        close();
        check_closed();
        if timed{
            let reps=match (n,mapped){
                (256,8)=>1024,
                (2,2)=>2048,
                (16,16)=>2048,
                _ if mapped==0=>4096,
                _ if mapped==n=>32,
                _=>64,
            };
            for _ in 0..32{
                map();
                close();
            }
            let mut ns=0u128;
            for _ in 0..reps{
                map();
                let start=Instant::now();
                close();
                ns+=start.elapsed().as_nanos();
            }
            check_closed();
            check(base+n*PAGE,mapped,1);
            map();
            check_mapped();
            close();
            check_closed();
            println!("DEV3_SPARSE_NATIVE_TIMING n={n} mapped={mapped} reps={reps} ns={ns} exact");
        }
        assert_eq!(XMemMapPhysicalPages(sentinel,1,std::ptr::null()),sentinel);
        assert_eq!(XMemFreePhysicalPages(count,pages.as_ptr()),1);
        println!("DEV3_SPARSE_NATIVE_EXACT n={n} mapped={mapped} sentinel=exact");
    }

    #[test]
    #[ignore = "physical patched RADV unified memory required"]
    fn dev3_native_remap_exact() {
        victory_gpu::um::require();
        for (n,mapped) in [(256,0),(4096,0),(256,8),(4096,64),(2,2),(16,16),(256,256)] {
            dev3_sparse_clear_case(n,mapped,false);
        }
    }

    #[test]
    #[ignore = "physical patched RADV unified memory required"]
    fn dev3_native_remap_paired() {
        victory_gpu::um::require();
        for (n,mapped) in [(256,0),(4096,0),(256,8),(4096,64),(2,2),(16,16),(256,256)] {
            dev3_sparse_clear_case(n,mapped,true);
        }
    }
