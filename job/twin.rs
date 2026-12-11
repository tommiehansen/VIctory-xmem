
    #[cfg(windows)]
    #[test]
    fn dev3_twin_publication() {
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT,DXGI_SAMPLE_DESC};
        use std::{hint::black_box,time::Instant,sync::atomic::Ordering::Relaxed};
        let host=crate::host::host().expect("required D3D12 device");
        let null=std::ptr::null();
        let written=D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let dest=D3D12_RESOURCE_STATE_COPY_DEST;
        let source=D3D12_RESOURCE_STATE_COPY_SOURCE;
        let moved=crate::host::transition;
        let desc=ResourceDesc{flags:6,..texture(4,4,55,1)};
        let whole=|texture:&ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION{
            pResource:unsafe{std::mem::transmute_copy(texture)},
            Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:0},
        };
        let rows=|buffer:&ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION{
            pResource:unsafe{std::mem::transmute_copy(buffer)},
            Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:D3D12_PLACED_SUBRESOURCE_FOOTPRINT{
                Offset:0,Footprint:D3D12_SUBRESOURCE_FOOTPRINT{Format:DXGI_FORMAT(53),Width:4,Height:4,Depth:1,RowPitch:256},
            }},
        };
        let mut pattern=[0u8;1024];
        for y in 0..4{for x in 0..8{pattern[y*256+x]=(1+y*8+x) as u8;}}
        let (upload,data)=host.upload_buffer(1024).unwrap();
        unsafe{std::ptr::copy_nonoverlapping(pattern.as_ptr(),data,1024);}
        let heap=D3D12_HEAP_PROPERTIES{Type:D3D12_HEAP_TYPE_READBACK,..Default::default()};
        let rb_desc=D3D12_RESOURCE_DESC{Dimension:D3D12_RESOURCE_DIMENSION_BUFFER,Width:1024,Height:1,DepthOrArraySize:1,MipLevels:1,SampleDesc:DXGI_SAMPLE_DESC{Count:1,Quality:0},Layout:D3D12_TEXTURE_LAYOUT_ROW_MAJOR,..Default::default()};
        let mut rb:Option<ID3D12Resource>=None;
        unsafe{host.device.CreateCommittedResource(&heap,D3D12_HEAP_FLAG_NONE,&rb_desc,dest,None,&mut rb).unwrap();}
        let rb=rb.unwrap();
        for n in [1usize,8,32] {
            let mut resources=Vec::new();
            for _ in 0..n{
                let mut depth=null;
                assert_eq!(create_committed(null,&PROPERTIES,0,&desc,0x10,null.cast(),&RESOURCE_IIDS[0],&mut depth),S_OK);
                assert!(!depth.is_null());
                assert!(twin_resource(depth).is_some());
                resources.push(depth);
            }
            let depth=resources[0];
            let t=twin_resource(depth).unwrap();
            let d=host_resource(depth).unwrap();
            let fill=host.new_list().unwrap();
            unsafe{
                fill.list.ResourceBarrier(&[moved(t,written,dest)]);
                fill.list.CopyTextureRegion(&whole(t),0,0,0,&rows(&upload),None);
                fill.list.ResourceBarrier(&[moved(t,dest,written)]);
            }
            fill.close();
            host.execute(&[&fill]);
            for shape in ["idle","mixed","writer"] {
                let list=host.new_list().unwrap();
                for &r in &resources{assert!(list.twin_use(r,true,false));}
                assert_eq!(list.dev3_twin_snapshot(),(n,0,0));
                let ep=list.epoch();
                list.twins_written();
                assert_eq!(list.epoch(),ep);
                let reps=if shape=="writer"{16384}else{131072};
                let start=Instant::now();
                for i in 0..reps{
                    if shape=="writer" || (shape=="mixed" && i%16==0){
                        assert!(list.twin_use(black_box(depth),true,true));
                    }
                    black_box(&list).twins_written();
                }
                let ns=start.elapsed().as_nanos();
                let dirty=usize::from(shape!="idle");
                assert_eq!(list.dev3_twin_snapshot(),(n,0,dirty));
                if shape=="idle"{assert_eq!(list.epoch(),ep);}
                list.close();
                host.execute(&[&list]);
                if dirty!=0{
                    let state=D3D12_RESOURCE_STATES(host_copy(depth).unwrap().state.load(Relaxed) as i32);
                    let back=host.new_list().unwrap();
                    unsafe{
                        back.list.ResourceBarrier(&[moved(d,state,source)]);
                        back.list.CopyTextureRegion(&rows(&rb),0,0,0,&whole(d),None);
                        back.list.ResourceBarrier(&[moved(d,source,state)]);
                    }
                    back.close();host.execute(&[&back]);
                    let mut ptr=std::ptr::null_mut();
                    unsafe{rb.Map(0,Some(&D3D12_RANGE{Begin:0,End:1024}),Some(&mut ptr)).unwrap();}
                    let got=unsafe{std::slice::from_raw_parts(ptr.cast::<u8>(),1024)};
                    for y in 0..4{assert_eq!(&got[y*256..y*256+8],&pattern[y*256..y*256+8]);}
                    unsafe{rb.Unmap(0,None);}
                }
                list.reset();
                assert_eq!(list.dev3_twin_snapshot(),(0,0,0));
                let ep=list.epoch();
                list.twins_written();
                assert_eq!(list.epoch(),ep);
                list.close();
                println!("DEV3_TWIN_EXACT n={n} shape={shape} reps={reps} ns={ns} readback={dirty}");
            }
            for r in resources{let _=slot::<Release>(r,0x10)(r);}
        }
    }
