    #[test]
    #[ignore = "physical patched RADV unified memory required"]
    fn batch9_native_remap_exact() {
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
                println!("BATCH9_REMAP_EXACT n={n} phase={label} bytes={bytes}");
            };
            let forward: Vec<usize> = (0..n).collect();
            let reverse: Vec<usize> = (0..n).rev().collect();
            let mixed: Vec<usize> = (0..n).map(|i| if i % 4 == 0 { 0 } else { n - 1 - i }).collect();
            check(&forward, "open");
            check(&forward, "unchanged");
            check(&reverse, "replace");
            check(&mixed, "mixed");
            assert_eq!(XMemMapPhysicalPages(addr, n, std::ptr::null()), addr);
            { let p = physical(); assert!((0..n).all(|i| !p.views.contains_key(&(addr as usize + i * PAGE)))); }
            check(&forward, "reopen");
            assert_eq!(XMemMapPhysicalPages(addr, n, std::ptr::null()), addr);
            { let p = physical(); assert!((0..n).all(|i| !p.views.contains_key(&(addr as usize + i * PAGE)))); }
            assert_eq!(XMemFreePhysicalPages(n, pages.as_ptr()), 1);
            println!("BATCH9_REMAP_CLOSED n={n}");
        }
    }
