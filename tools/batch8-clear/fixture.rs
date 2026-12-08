    #[cfg(windows)]
    #[test]
    fn batch8_clear_independent() {
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
        let host = crate::host::host().expect("D3D12 host");
        let null = std::ptr::null();
        let desc = ResourceDesc { flags: 6, ..texture(512, 512, 55, 1) };
        let view = D3D12_DEPTH_STENCIL_VIEW_DESC {
            Format: DXGI_FORMAT(55),
            ViewDimension: D3D12_DSV_DIMENSION_TEXTURE2D,
            Flags: D3D12_DSV_FLAG_NONE,
            Anonymous: D3D12_DEPTH_STENCIL_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_DSV { MipSlice: 0 },
            },
        };
        for pair in 0..9 {
        for candidate in [ARM_FLAG] {
            for (earlier_read, producer) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut depth = null;
                assert_eq!(create_committed(null, &PROPERTIES, 0, &desc, 0x10,
                    null.cast(), &RESOURCE_IIDS[0], &mut depth), S_OK);
                let texture = host_resource(depth).expect("host depth");
                let twin = twin(depth).expect("depth twin");
                let copy = host_copy(depth).expect("retained depth");
                // Initialize both resources with known contents before establishing the prior state.
                use std::sync::atomic::Ordering::Relaxed;
                let setup = host.new_list().expect("prior producer");
                setup.settle(&copy, 0x10);
                unsafe { setup.list.ClearDepthStencilView(host.dsv(texture, Some(&view)),
                    D3D12_CLEAR_FLAG_DEPTH, if producer { 0.0 } else { 0.5 }, 0, None) };
                let (zero, data) = host.upload_buffer(524288).expect("prior twin upload");
                unsafe { data.write_bytes(0, 524288); }
                setup.keep(&zero);
                setup.settle(&twin.colour, 0x400);
                let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: 0, Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: DXGI_FORMAT(53), Width: 512, Height: 512, Depth: 1, RowPitch: 1024,
                    },
                };
                let placed = |buffer: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
                    pResource: unsafe { std::mem::transmute_copy(buffer) },
                    Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
                };
                let sub = |buffer: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
                    pResource: unsafe { std::mem::transmute_copy(buffer) },
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
                };
                unsafe { setup.list.CopyTextureRegion(&sub(&twin.colour.texture), 0, 0, 0, &placed(&zero), None); }
                setup.close();
                host.execute(&[&setup]);
                drop(setup);
                // Both copies agree for producer=true; otherwise the twin is authoritative.
                twin.behind.store(if producer { 0 } else { 1 }, Relaxed);
                let list = host.new_list().expect("clear list");
                let old_read = if earlier_read {
                    assert!(list.twin_use(depth, false, false));
                    let rb = host.read_back_buffer(524288).expect("prior reader readback");
                    list.settle(&copy, 0x800);
                    unsafe { list.list.CopyTextureRegion(&placed(&rb), 0, 0, 0, &sub(texture), None); }
                    Some(rb)
                } else { None };
                if producer {
                    // Actual same-list GPU producer writes known zero texels to the twin.
                    assert!(list.twin_use(depth, true, true));
                    let (upload, data) = host.upload_buffer(524288).expect("producer upload");
                    unsafe { data.write_bytes(0, 524288); }
                    list.keep(&upload);
                    list.settle(&twin.colour, 0x400);
                    let from = D3D12_TEXTURE_COPY_LOCATION {
                        pResource: unsafe { std::mem::transmute_copy(&upload) },
                        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                            PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                                Offset: 0, Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                                    Format: DXGI_FORMAT(53), Width: 512, Height: 512, Depth: 1, RowPitch: 1024,
                                },
                            },
                        },
                    };
                    let to = D3D12_TEXTURE_COPY_LOCATION {
                        pResource: unsafe { std::mem::transmute_copy(&twin.colour.texture) },
                        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
                    };
                    unsafe { list.list.CopyTextureRegion(&to, 0, 0, 0, &from, None); }
                    list.twins_written();
                }
                let copies = TWINS[2].load(Relaxed);
                let started = std::time::Instant::now();
                ARM_CLEAR
                let admission_ns = started.elapsed().as_nanos();
                let needs = earlier_read || (!candidate && !producer);
                let recorded = TWINS[2].load(Relaxed) - copies;
                assert_eq!(recorded, u64::from(producer && !candidate));
                assert_eq!(list.test_twin_clear_state(), vec![([needs, producer], [Some(false), Some(true)])]);
                // Time real recording and submission, not the test-only state oracle above.
                let started = std::time::Instant::now();
                list.settle(&copy, 0x10);
                unsafe { list.list.ClearDepthStencilView(host.dsv(texture, Some(&view)),
                    D3D12_CLEAR_FLAG_DEPTH, 1.0, 0, None) };
                list.close();
                let record_ns = started.elapsed().as_nanos();
                let started = std::time::Instant::now();
                host.execute(&[&list]);
                let submit_ns = started.elapsed().as_nanos();
                let elapsed = admission_ns + record_ns + submit_ns;
                assert_eq!(twin.behind.load(std::sync::atomic::Ordering::Relaxed), 2);
                // A real read before the clear must see the old authoritative contents.
                if let Some(rb) = &old_read {
                    unsafe {
                        let mut data = std::ptr::null_mut();
                        rb.Map(0, None, Some(&mut data)).unwrap();
                        let bytes = std::slice::from_raw_parts(data.cast::<u8>(), 524288);
                        assert!(bytes.iter().all(|&b| b == 0), "prior reader observed stale or cleared depth");
                        rb.Unmap(0, None);
                    }
                    println!("BATCH8_PRIOR_READER exact_texels=262144 producer={producer}");
                }

                // Next recording consumes the new contents of the twin.
                let next = host.new_list().expect("consumer");
                assert!(next.twin_use(depth, true, false));
                next.settle(&twin.colour, 0x800);
                let rb = host.read_back_buffer(524288).expect("readback");
                let from = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: unsafe { std::mem::transmute_copy(&twin.colour.texture) },
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
                };
                let to = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: unsafe { std::mem::transmute_copy(&rb) },
                    Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                        PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                            Offset: 0, Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                                Format: DXGI_FORMAT(53), Width: 512, Height: 512, Depth: 1, RowPitch: 1024,
                            },
                        },
                    },
                };
                unsafe { next.list.CopyTextureRegion(&to, 0, 0, 0, &from, None); }
                next.close();
                host.execute(&[&next]);
                unsafe {
                    let mut data = std::ptr::null_mut();
                    rb.Map(0, None, Some(&mut data)).unwrap();
                    let bytes = std::slice::from_raw_parts(data.cast::<u8>(), 524288);
                    for row in 0..512 { assert_eq!(&bytes[row*1024..row*1024+1024], &[255; 1024]); }
                    rb.Unmap(0, None);
                }
                println!("BATCH8_CLEAR_PHASE pair={pair} candidate={candidate} prior_read={earlier_read} producer={producer} admission_ns={admission_ns} record_ns={record_ns} submit_ns={submit_ns}");
                println!("BATCH8_CLEAR pair={pair} candidate={candidate} prior_read={earlier_read} producer={producer} ns={elapsed} exact_texels=262144");
                // Partial, invalid and missing DSV cases must retain the old read need.
                for (flags, z, rects, v) in [(1, 0.5, 1, Some(&view)), (2, 0.5, 0, Some(&view)), (1, f32::NAN, 0, Some(&view)), (1, 0.5, 0, None)] {
                    let fallback = host.new_list().expect("fallback");
                    ARM_FALLBACK
                    assert_eq!(fallback.test_twin_clear_state()[0].0, [true, false]);
                }
                drop(next);
                drop(list);
                object::slot::<extern "system" fn(This)->u32>(depth,0x10)(depth);
            }
        }
        }
    }

