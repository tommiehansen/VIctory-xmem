    #[test]
    #[ignore = "physical patched RADV unified memory required"]
    fn dev3_native_remap_exact() {
        victory_gpu::um::require();
        for n in [2usize, 64, 256] {
            let bytes = n * PAGE;
            let mut count = n;
            let mut pages = vec![0usize; n];
            assert_eq!(XMemAllocatePhysicalPages(GRAPHICS, &mut count, pages.as_mut_ptr()), 1);
            assert_eq!(count, n);
            let source: Vec<u8> = (0..bytes).map(|i| ((i / PAGE) * 31 + (i % PAGE) * 7 + (i >> 8)) as u8).collect();
            assert!(write_physical(&pages, 0, &source));
            let addr = XMemVirtualAlloc(std::ptr::null_mut(), bytes, PAGES_64K | MEM_RESERVE, GRAPHICS, PAGE_READWRITE);
            assert!(!addr.is_null());
            let check = |order: &[usize], label: &str| {
                let wanted: Vec<usize> = order.iter().map(|&i| pages[i]).collect();
                assert_eq!(XMemMapPhysicalPages(addr, n, wanted.as_ptr()), addr);
                {
                    let p = physical();
                    for (i, &page) in order.iter().enumerate() {
                        assert_eq!(p.views.get(&(addr as usize + i * PAGE)).unwrap().index, page);
                    }
                }
                let expected: Vec<u8> = order.iter().flat_map(|&i| source[i * PAGE..(i + 1) * PAGE].iter().copied()).collect();
                let gpu = victory_gpu::um::benchmark_batch9_readback(addr as usize, bytes);
                assert_eq!(gpu.len(), bytes);
                assert_eq!(gpu.iter().zip(&expected).position(|(a,b)| a != b), None, "GPU {label}, n={n}");
                let cpu = unsafe { std::slice::from_raw_parts(addr.cast::<u8>(), bytes) };
                assert_eq!(cpu.iter().zip(&expected).position(|(a,b)| a != b), None, "CPU {label}, n={n}");
                println!("DEV3_REMAP_EXACT n={n} phase={label} bytes={bytes}");
            };
            let forward: Vec<usize> = (0..n).collect();
            let reverse: Vec<usize> = (0..n).rev().collect();
            let mixed: Vec<usize> = (0..n).map(|i| if i % 4 == 0 { 0 } else { n - 1 - i }).collect();
            check(&forward, "open");
            check(&forward, "unchanged");
            check(&reverse, "replace");
            let mut invalid: Vec<usize> = reverse.iter().map(|&i| pages[i]).collect();
            invalid[n / 2] = usize::MAX;
            assert!(XMemMapPhysicalPages(addr, n, invalid.as_ptr()).is_null());
            check(&reverse, "reject");
            check(&mixed, "mixed");
            assert_eq!(XMemMapPhysicalPages(addr, n, std::ptr::null()), addr);
            { let p = physical(); assert!((0..n).all(|i| !p.views.contains_key(&(addr as usize + i * PAGE)))); }
            check(&forward, "reopen");
            assert_eq!(XMemMapPhysicalPages(addr, n, std::ptr::null()), addr);
            { let p = physical(); assert!((0..n).all(|i| !p.views.contains_key(&(addr as usize + i * PAGE)))); }
            assert_eq!(XMemFreePhysicalPages(n, pages.as_ptr()), 1);
            println!("DEV3_REMAP_CLOSED n={n}");
        }
    }

    #[test]
    #[ignore = "physical patched RADV unified memory required"]
    fn dev3_native_remap_paired() {
        use std::{hint::black_box,time::Instant};
        victory_gpu::um::require();
        for n in [2usize,64,256] {
            let bytes=n*PAGE;
            let mut count=n;
            let mut pages=vec![0usize;n];
            assert_eq!(XMemAllocatePhysicalPages(GRAPHICS,&mut count,pages.as_mut_ptr()),1);
            assert_eq!(count,n);
            let source:Vec<u8>=(0..bytes).map(|i| ((i/PAGE)*31+(i%PAGE)*7+(i>>8)) as u8).collect();
            assert!(write_physical(&pages,0,&source));
            let addr=XMemVirtualAlloc(std::ptr::null_mut(),bytes,PAGES_64K|MEM_RESERVE,GRAPHICS,PAGE_READWRITE);
            assert!(!addr.is_null());
            let forward=pages.clone();
            let reverse:Vec<_>=pages.iter().rev().copied().collect();
            let mixed:Vec<_>=(0..n).map(|i| if i%4==0 {pages[0]} else {pages[n-1-i]}).collect();
            let map=|p:&[usize]| assert_eq!(XMemMapPhysicalPages(addr,n,black_box(p.as_ptr())),addr);
            let close=|| assert_eq!(XMemMapPhysicalPages(addr,n,std::ptr::null()),addr);
            let check=|p:&[usize]| {
                let physical=physical();
                let table=page_table();
                for (i,&page) in p.iter().enumerate(){
                    let actual=physical.views.get(&(addr as usize+i*PAGE)).unwrap();
                    let expected=table.pages.get(&page).unwrap();
                    assert_eq!(actual.index,expected.index);
                    assert!(std::sync::Arc::ptr_eq(&actual.section,&expected.section));
                }
                drop(table);
                drop(physical);
                let gpu=victory_gpu::um::benchmark_batch9_readback(addr as usize,bytes);
                let cpu=unsafe{std::slice::from_raw_parts(addr.cast::<u8>(),bytes)};
                assert_eq!(gpu.len(),bytes);
                for (i,&page) in p.iter().enumerate(){
                    let k=pages.iter().position(|&x|x==page).unwrap();
                    let expected=&source[k*PAGE..(k+1)*PAGE];
                    assert_eq!(&gpu[i*PAGE..(i+1)*PAGE],expected);
                    assert_eq!(&cpu[i*PAGE..(i+1)*PAGE],expected);
                }
            };
            for shape in ["unchanged","empty","replace","mixed"] {
                close();
                if shape!="empty"{map(&forward);}
                let reps=match shape {"unchanged"|"empty"=>if n==2{16384}else{2048},_=>if n==2{128}else{16}};
                let run=|i:usize| match shape {
                    "unchanged"=>map(&forward),
                    "empty"=>close(),
                    "replace"=>if i%2==0{map(&reverse)}else{map(&forward)},
                    _=>if i%2==0{map(&mixed)}else{map(&forward)},
                };
                for i in 0..4{run(i);}
                let start=Instant::now();
                for i in 0..reps{run(i);}
                let ns=start.elapsed().as_nanos();
                if shape=="empty"{
                    let p=physical();
                    assert!((0..n).all(|i|!p.views.contains_key(&(addr as usize+i*PAGE))));
                }else{check(&forward);}
                println!("DEV3_REMAP_TIMING n={n} shape={shape} reps={reps} ns={ns} exact");
            }
            close();
            {let p=physical();assert!((0..n).all(|i|!p.views.contains_key(&(addr as usize+i*PAGE))));}
            assert_eq!(XMemFreePhysicalPages(n,pages.as_ptr()),1);
        }
    }
