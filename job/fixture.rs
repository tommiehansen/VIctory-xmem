
    #[cfg(all(windows,feature="diagnostics"))]
    fn batch12_stencil_case(width:u32,height:u32,format:u32,mips:u16,slices:u16,timing:bool) {
        use std::sync::atomic::Ordering::Relaxed;
        use windows::Win32::Foundation::RECT;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT,DXGI_SAMPLE_DESC};
        let host=crate::host::host().expect("D3D12 host");
        let physical=std::env::var("STENCIL_PHYSICAL").as_deref()==Ok("1");
        if physical { assert_eq!(u32::from_le_bytes(host.adapter_id()[..4].try_into().unwrap()),0x1002); }
        let candidate=std::env::var("STENCIL_CANDIDATE").as_deref()==Ok("1");
        let expected_direct=format==20 && mips==1 && slices==1;
        let null=std::ptr::null();
        let desc=ResourceDesc{flags:6,depth_or_array_size:slices,..texture(u64::from(width),height,format,mips)};
        let mut depth=null;
        assert_eq!(create_committed(null,&PROPERTIES,0,&desc,0x10,null.cast(),&RESOURCE_IIDS[0],&mut depth),S_OK);
        let source=host_copy(depth).expect("source");
        let twin=twin(depth).expect("stencil twin");
        assert!(twin.through.is_some());
        let target=&twin.colour;
        let (src_desc,dst_desc)=unsafe{(source.texture.GetDesc(),target.texture.GetDesc())};
        assert_eq!(src_desc.Format.0,if format==20{19}else{44});
        assert_eq!(dst_desc.Format.0,60);
        let value=|x:u32,y:u32,mip:u32,slice:u32| -> u8 {
            let w=(width>>mip).max(1);
            ((y*13+slice*29+mip*47+u32::from(x>=w/2)*113+1)&255) as u8
        };
        let fill=host.new_list().unwrap();
        let _=fill.move_copy(source.clone(),0x10);
        unsafe {
            for slice in 0..u32::from(slices) {
                for mip in 0..u32::from(mips) {
                    let w=(width>>mip).max(1);
                    let h=(height>>mip).max(1);
                    let dsv=host.dsv(&source.texture,Some(&D3D12_DEPTH_STENCIL_VIEW_DESC{
                        Format:DXGI_FORMAT(format as i32),ViewDimension:D3D12_DSV_DIMENSION_TEXTURE2DARRAY,
                        Anonymous:D3D12_DEPTH_STENCIL_VIEW_DESC_0{Texture2DArray:D3D12_TEX2D_ARRAY_DSV{MipSlice:mip,FirstArraySlice:slice,ArraySize:1}},
                        ..Default::default()
                    }));
                    for y in 0..h {
                        for (left,right) in [(0,w/2),(w/2,w)] {
                            if left==right {continue;}
                            let rect=RECT{left:left as i32,top:y as i32,right:right as i32,bottom:y as i32+1};
                            fill.list.ClearDepthStencilView(dsv,D3D12_CLEAR_FLAGS(3),0.25,value(left,y,mip,slice),Some(&[rect]));
                        }
                    }
                }
            }
        }
        fill.close();
        host.execute(&[&fill]);
        let sync=host.new_list().unwrap();
        assert!(sync.twin_use(depth,true,false));
        sync.close();

        let n=u32::from(mips)*u32::from(slices);
        let footprints=|d:&D3D12_RESOURCE_DESC,count:u32| {
            let mut rows=vec![D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();count as usize];
            let mut bytes=0;
            unsafe{host.device.GetCopyableFootprints(d,0,count,0,Some(rows.as_mut_ptr()),None,None,Some(&mut bytes));}
            assert!(bytes>0 && bytes<512*1024*1024);
            (rows,bytes)
        };
        let (target_rows,target_bytes)=footprints(&dst_desc,n);
        let (source_rows,source_bytes)=footprints(&src_desc,n*2);
        let readback=|bytes:u64| {
            let mut b:Option<ID3D12Resource>=None;
            unsafe{host.device.CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES{Type:D3D12_HEAP_TYPE_READBACK,..Default::default()},
                D3D12_HEAP_FLAG_NONE,&D3D12_RESOURCE_DESC{
                    Dimension:D3D12_RESOURCE_DIMENSION_BUFFER,Width:bytes,Height:1,DepthOrArraySize:1,MipLevels:1,
                    SampleDesc:DXGI_SAMPLE_DESC{Count:1,Quality:0},Layout:D3D12_TEXTURE_LAYOUT_ROW_MAJOR,..Default::default()
                },D3D12_RESOURCE_STATE_COPY_DEST,None,&mut b).unwrap();}
            b.unwrap()
        };
        let target_back=readback(target_bytes);
        let source_back=readback(source_bytes);
        let whole=|texture:&ID3D12Resource,index:u32|D3D12_TEXTURE_COPY_LOCATION{
            pResource:unsafe{std::mem::transmute_copy(texture)},Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:index}
        };
        let placed=|buffer:&ID3D12Resource,row:D3D12_PLACED_SUBRESOURCE_FOOTPRINT|D3D12_TEXTURE_COPY_LOCATION{
            pResource:unsafe{std::mem::transmute_copy(buffer)},Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:row}
        };
        // Full reusable readbacks outside the measured interval, then copy to ordinary CPU memory.
        let mut source_cpu=vec![0u8;source_bytes as usize];
        let mut target_cpu=vec![0u8;target_bytes as usize];
        for sample in 0..if timing{9}else{2} {
            twin.behind.store(2,Relaxed);
            let before=crate::host::STENCIL_DIRECT_CALLS.load(Relaxed);
            if timing {crate::host::ci_gpu_begin();}
            let started=std::time::Instant::now();
            host.execute(&[&sync]);
            let wall=started.elapsed().as_nanos();
            let (gpu,freq,intervals)=if timing{crate::host::ci_gpu_finish()}else{(0,0,0)};
            let direct=crate::host::STENCIL_DIRECT_CALLS.load(Relaxed)-before;
            if candidate && physical && expected_direct {assert_eq!(direct,1,"native production path must activate");}
            if !candidate || !expected_direct {assert_eq!(direct,0,"fallback must remain original");}
            assert_eq!(twin.behind.load(Relaxed),0);
            let back=host.new_list().unwrap();
            let from=0x800;
            let states=[source.state.load(Relaxed),target.state.load(Relaxed)];
            for copy in [&source,target] {let _=back.move_copy(copy.clone(),from);}
            unsafe {
                for (i,row) in target_rows.iter().enumerate(){back.list.CopyTextureRegion(&placed(&target_back,*row),0,0,0,&whole(&target.texture,i as u32),None);}
                for (i,row) in source_rows.iter().enumerate(){back.list.CopyTextureRegion(&placed(&source_back,*row),0,0,0,&whole(&source.texture,i as u32),None);}
                for (copy,state) in [&source,target].into_iter().zip(states) {
                    if let Some(old)=back.move_copy(copy.clone(),state) {
                        back.list.ResourceBarrier(&[crate::host::transition(&copy.texture,D3D12_RESOURCE_STATES(old as i32),D3D12_RESOURCE_STATES(state as i32))]);
                    }
                }
            }
            back.close();host.execute(&[&back]);
            for (resource,cpu) in [(&source_back,&mut source_cpu),(&target_back,&mut target_cpu)] {
                let mut mapped=std::ptr::null_mut();
                unsafe {
                    resource.Map(0,Some(&D3D12_RANGE{Begin:0,End:cpu.len()}),Some(&mut mapped)).unwrap();
                    std::ptr::copy_nonoverlapping(mapped.cast::<u8>(),cpu.as_mut_ptr(),cpu.len());
                    resource.Unmap(0,Some(&D3D12_RANGE{Begin:0,End:0}));
                }
            }
            let mut texels=0u64;
            for slice in 0..u32::from(slices) {
                for mip in 0..u32::from(mips) {
                    let i=(slice*u32::from(mips)+mip) as usize;
                    let (t,s,d)=(target_rows[i],source_rows[n as usize+i],source_rows[i]);
                    let (w,h)=((width>>mip).max(1),(height>>mip).max(1));
                    for y in 0..h {
                        let t_at=t.Offset as usize+y as usize*t.Footprint.RowPitch as usize;
                        let s_at=s.Offset as usize+y as usize*s.Footprint.RowPitch as usize;
                        let d_at=d.Offset as usize+y as usize*d.Footprint.RowPitch as usize;
                        for x in 0..w {
                            let expected=value(x,y,mip,slice);
                            assert_eq!(target_cpu[t_at+x as usize],expected,"twin x{x} y{y} mip{mip} slice{slice}");
                            assert_eq!(source_cpu[s_at+x as usize],expected,"source stencil");
                            if format==20 {
                                let at=d_at+4*x as usize;
                                assert_eq!(u32::from_le_bytes(source_cpu[at..at+4].try_into().unwrap()),0.25f32.to_bits(),"source depth");
                            }
                            texels+=1;
                        }
                    }
                }
            }
            assert!(unsafe{host.device.GetDeviceRemovedReason()}.is_ok());
            println!("STENCIL_PRELUDE_EXACT size={width}x{height} format={format} mips={mips} slices={slices} sample={sample} direct={direct} gpu_ns={gpu} wall_ns={wall} freq={freq} intervals={intervals} texels={texels} physical={physical}");
        }
        drop(sync);drop(fill);drop(source);drop(twin);
        assert_eq!(crate::object::slot::<extern "system" fn(This)->u32>(depth,0x10)(depth),0);
    }

    #[cfg(all(windows,feature="diagnostics"))]
    #[test]
    fn batch12_stencil_prelude_exact() {
        for (w,h,format,mips,slices) in [(17,19,20,1,1),(257,259,20,1,1),(17,19,45,1,1),(17,19,20,2,1),(17,19,20,1,2)] {
            batch12_stencil_case(w,h,format,mips,slices,false);
        }
    }

    #[cfg(all(windows,feature="diagnostics"))]
    #[test]
    fn batch12_stencil_prelude_timing() {
        for (w,h,format,mips,slices) in [(512,512,20,1,1),(1024,1024,20,1,1),(512,512,45,1,1),(512,512,20,2,1)] {
            batch12_stencil_case(w,h,format,mips,slices,true);
        }
    }
