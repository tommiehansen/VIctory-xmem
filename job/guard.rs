    #[test]
    fn batch9_guard_gpu_exact() {
        use windows::core::Interface;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
        let host = crate::host::host().expect("D3D12 host");
        let device = &host.device;
        unsafe {
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() }).unwrap();
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let event = CreateEventW(None, false, false, None).unwrap();
            let mut serial = 0u64;
            let mut submit = |list: &ID3D12GraphicsCommandList| {
                list.Close().unwrap();
                queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
                serial += 1;
                queue.Signal(&fence, serial).unwrap();
                fence.SetEventOnCompletion(serial, event).unwrap();
                assert_eq!(WaitForSingleObject(event, 15000), windows::Win32::Foundation::WAIT_OBJECT_0);
            };
            for n in [2usize, 64, 256] {
                for baseline in [true, false] {
                    CLEAN_SCAN_BASELINE.set(baseline);
                    let size = n * BLOCK;
                    let (section, view, other) = two_views(size);
                    let mut expected: Vec<u8> = (0..size).map(|i| ((i / BLOCK) * 29 + i * 7 + (i >> 8)) as u8).collect();
                    std::ptr::copy_nonoverlapping(expected.as_ptr(), other as *mut u8, size);
                    let dst = host.uav_buffer(size as u64).expect("device buffer");
                    let (upload, ptr) = host.upload_buffer(size as u64).expect("upload buffer");
                    let back = host.read_back_buffer(size as u64).expect("readback buffer");
                    for phase in 0..5usize {
                        let dirty: Vec<usize> = match phase {
                            0 => (0..n).collect(), 1 | 4 => vec![], 2 => vec![n-1], 3 => vec![0,n-1], _ => unreachable!(),
                        };
                        if phase == 2 || phase == 3 {
                            for &i in &dirty {
                                let offset = i * BLOCK + 8;
                                expected[offset] ^= 0x5a;
                                ((other + offset) as *mut u8).write(expected[offset]);
                            }
                        }
                        CLEAN_SCAN_CALLS.set(0);
                        let pages = guard(view, view + size).expect("guarded view");
                        assert!(CLEAN_SCAN_CALLS.get() > 0);
                        let want: Vec<usize> = dirty.iter().map(|i| (view + i * BLOCK) / PAGE).collect();
                        assert_eq!(pages, want);
                        let a: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
                        let l: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &a, None).unwrap();
                        for page in pages {
                            let off = page * PAGE - view;
                            assert_eq!(off % BLOCK, 0);
                            assert!(off + BLOCK <= size);
                            std::ptr::copy_nonoverlapping((view + off) as *const u8, ptr.add(off), BLOCK);
                            l.CopyBufferRegion(&dst, off as u64, &upload, off as u64, BLOCK as u64);
                        }
                        submit(&l);
                        let a: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
                        let l: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &a, None).unwrap();
                        l.CopyBufferRegion(&back, 0, &dst, 0, size as u64);
                        submit(&l);
                        let mut data = std::ptr::null_mut();
                        back.Map(0, None, Some(&mut data)).unwrap();
                        let actual = std::slice::from_raw_parts(data.cast::<u8>(), size);
                        assert_eq!(actual.iter().zip(&expected).position(|(a,b)| a != b), None, "n={n} phase={phase} baseline={baseline}");
                        back.Unmap(0, None);
                        println!("BATCH9_GUARD_GPU_EXACT n={n} baseline={baseline} phase={phase} bytes={size}");
                    }
                    upload.Unmap(0, None);
                    drop_views(section, &[view, other], size);
                }
            }
            CLEAN_SCAN_BASELINE.set(false);
            windows::Win32::Foundation::CloseHandle(event).unwrap();
        }
    }
