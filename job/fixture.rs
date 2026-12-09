    #[cfg(windows)]
    #[test]
    fn dev838_array_clear() {
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
        use std::sync::atomic::Ordering::Relaxed;
        let host = crate::host::host().expect("D3D12 host");
        let physical = std::env::var("DEV_CLEAR_AMD").as_deref() == Ok("1");
        if physical { assert_eq!(u32::from_le_bytes(host.adapter_id()[..4].try_into().unwrap()), 0x1002); }
        println!("ARRAY_ADAPTER {:?} physical={physical}", host.adapter_id());
        let candidate = ARM_FLAG;
        let null = std::ptr::null();
        for pair in 0..5 {
            for (case,w,bytes,slices,first,count,earlier_read,producer) in [
                (0,512u32,2u32,4u16,0u32,4u32,false,false),
                (1,2048,4,4,0,4,false,false),
                (2,512,2,4,1,2,false,false),
                (3,512,2,4,0,4,true,false),
                (4,512,2,4,0,4,false,true),
                (5,512,2,4,0,4,true,true),
                (6,512,2,1,0,1,false,false),
            ] {
                let (df,cf) = if bytes == 2 { (55,53) } else { (40,39) };
                let z = if pair % 2 == 0 { 1.0f32 } else { 0.0 };
                let old = 1.0 - z;
                let desc = ResourceDesc { flags:6, depth_or_array_size:slices, ..texture(u64::from(w),w,df as u32,1) };
                let view_for = |first:u32,count:u32| D3D12_DEPTH_STENCIL_VIEW_DESC {
                    Format:DXGI_FORMAT(df),
                    ViewDimension:if slices == 1 { D3D12_DSV_DIMENSION_TEXTURE2D } else { D3D12_DSV_DIMENSION_TEXTURE2DARRAY },
                    Flags:D3D12_DSV_FLAG_NONE,
                    Anonymous:if slices == 1 {
                        D3D12_DEPTH_STENCIL_VIEW_DESC_0 { Texture2D:D3D12_TEX2D_DSV { MipSlice:0 } }
                    } else {
                        D3D12_DEPTH_STENCIL_VIEW_DESC_0 { Texture2DArray:D3D12_TEX2D_ARRAY_DSV { MipSlice:0,FirstArraySlice:first,ArraySize:count } }
                    },
                };
                let full=view_for(0,u32::from(slices));
                let view=view_for(first,count);
                let plane_bytes=(w*w*bytes) as usize;
                let total=plane_bytes*usize::from(slices);
                let mut depth=null;
                assert_eq!(create_committed(null,&PROPERTIES,0,&desc,0x10,null.cast(),&RESOURCE_IIDS[0],&mut depth),S_OK);
                let texture=host_resource(depth).expect("host depth array");
                let twin=twin(depth).expect("array twin");
                let copy=host_copy(depth).expect("retained depth");
                let d=unsafe {texture.GetDesc()};
                assert_eq!(d.DepthOrArraySize,slices);
                assert_eq!(d.MipLevels,1);
                assert!(twin.through.is_none() && twin.plane.is_none());
                let placed=|buffer:&ID3D12Resource,slice:u32| D3D12_TEXTURE_COPY_LOCATION {
                    pResource:unsafe {std::mem::transmute_copy(buffer)},
                    Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous:D3D12_TEXTURE_COPY_LOCATION_0 {PlacedFootprint:D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset:slice as u64*plane_bytes as u64,
                        Footprint:D3D12_SUBRESOURCE_FOOTPRINT {Format:DXGI_FORMAT(cf),Width:w,Height:w,Depth:1,RowPitch:w*bytes},
                    }},
                };
                let sub=|buffer:&ID3D12Resource,slice:u32| D3D12_TEXTURE_COPY_LOCATION {
                    pResource:unsafe {std::mem::transmute_copy(buffer)},
                    Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous:D3D12_TEXTURE_COPY_LOCATION_0 {SubresourceIndex:slice},
                };
                let (upload,data)=host.upload_buffer(total as u64).expect("array upload");
                unsafe {
                    if bytes==2 {data.write_bytes(if old==0.0 {0} else {255},total);}
                    else {std::slice::from_raw_parts_mut(data.cast::<u32>(),total/4).fill(old.to_bits());}
                }
                let setup=host.new_list().expect("setup");
                setup.settle(&copy,0x10);
                unsafe {setup.list.ClearDepthStencilView(host.dsv(texture,Some(&full)),D3D12_CLEAR_FLAG_DEPTH,if producer {old} else {z},0,None)};
                setup.keep(&upload);
                setup.settle(&twin.colour,0x400);
                for s in 0..u32::from(slices) {unsafe {setup.list.CopyTextureRegion(&sub(&twin.colour.texture,s),0,0,0,&placed(&upload,s),None);}}
                setup.close();
                host.execute(&[&setup]);
                drop(setup);
                twin.behind.store(if producer {0} else {1},Relaxed);
                let list=host.new_list().expect("clear list");
                let prior=if earlier_read {
                    assert!(list.twin_use(depth,false,false));
                    let rb=host.read_back_buffer(total as u64).expect("prior read");
                    list.settle(&copy,0x800);
                    for s in 0..u32::from(slices) {unsafe {list.list.CopyTextureRegion(&placed(&rb,s),0,0,0,&sub(texture,s),None);}}
                    Some(rb)
                } else {None};
                if producer {
                    assert!(list.twin_use(depth,true,true));
                    list.keep(&upload);
                    list.settle(&twin.colour,0x400);
                    for s in 0..u32::from(slices) {unsafe {list.list.CopyTextureRegion(&sub(&twin.colour.texture,s),0,0,0,&placed(&upload,s),None);}}
                    list.twins_written();
                }
                if physical {crate::host::ci_gpu_begin();}
                let copies=TWINS[2].load(Relaxed);
                let started=std::time::Instant::now();
                assert!(list.twin_clear(depth,texture,Some(&view),1,z,0));
                let admission_ns=started.elapsed().as_nanos();
                let admit=slices==1 || (candidate && first==0 && count==u32::from(slices));
                let needs=earlier_read || (!admit && !producer);
                assert_eq!(TWINS[2].load(Relaxed)-copies,u64::from(producer && !admit));
                assert_eq!(list.test_twin_clear_state(),vec![([needs,producer],[Some(false),Some(true)])]);
                let started=std::time::Instant::now();
                list.settle(&copy,0x10);
                unsafe {list.list.ClearDepthStencilView(host.dsv(texture,Some(&view)),D3D12_CLEAR_FLAG_DEPTH,z,0,None);}
                list.close();
                let record_ns=started.elapsed().as_nanos();
                let started=std::time::Instant::now();
                host.execute(&[&list]);
                let wall=admission_ns+record_ns+started.elapsed().as_nanos();
                if physical {
                    let (ns,freq,submissions)=crate::host::ci_gpu_finish();
                    println!("ARRAY_GPU pair={pair} case={case} ns={ns} freq={freq} submissions={submissions}");
                }
                assert_eq!(twin.behind.load(Relaxed),2);
                let check=|rb:&ID3D12Resource,final_read:bool| {
                    unsafe {
                        let mut data=std::ptr::null_mut();
                        rb.Map(0,None,Some(&mut data)).unwrap();
                        let all=std::slice::from_raw_parts(data.cast::<u8>(),total);
                        for (s,plane) in all.chunks_exact(plane_bytes).enumerate() {
                            let s=s as u32;
                            let value=if final_read && s>=first && s<first+count {z} else {old};
                            if bytes==2 {
                                let expected=if value==0.0 {0} else {255};
                                assert!(plane.iter().all(|&b|b==expected),"D16 case={case} slice={s}");
                            } else {
                                let words=std::slice::from_raw_parts(plane.as_ptr().cast::<u32>(),plane_bytes/4);
                                assert!(words.iter().all(|&v|v==value.to_bits()),"D32 case={case} slice={s}");
                            }
                        }
                        rb.Unmap(0,None);
                    }
                };
                if let Some(rb)=&prior {check(rb,false);println!("ARRAY_PRIOR pair={pair} case={case} bytes={total}");}
                let next=host.new_list().expect("next-list consumer");
                assert!(next.twin_use(depth,true,false));
                next.settle(&twin.colour,0x800);
                let rb=host.read_back_buffer(total as u64).expect("array readback");
                for s in 0..u32::from(slices) {unsafe {next.list.CopyTextureRegion(&placed(&rb,s),0,0,0,&sub(&twin.colour.texture,s),None);}}
                next.close();
                host.execute(&[&next]);
                check(&rb,true);
                println!("ARRAY_EXACT pair={pair} case={case} candidate={candidate} ns={wall} bytes={total}");
                drop(next);
                drop(list);
                object::slot::<extern "system" fn(This)->u32>(depth,0x10)(depth);
            }
        }
    }

