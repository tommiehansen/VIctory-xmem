#[cfg(test)]
#[test]
fn batch8_stencil_independent() {
    use crate::object::{This,slot};
    let host=host().expect("WARP host");
    let device=&host.device;
    for (format,twin_expected) in [(45u32,true),(40,true),(40,false)] {
        let stencil=format==45;
        let resource=crate::resource::dr39_test_depth_layout(format,if twin_expected {6}else{2});
        let depth=crate::resource::host_copy(resource).unwrap();
        let twin=crate::resource::twin(resource);
        assert_eq!(twin.is_some(),twin_expected);
        let source=twin.as_ref().map_or(&depth.texture,|t|&t.colour.texture);
        let mut fp=D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
        let mut bytes=0u64;
        unsafe {device.GetCopyableFootprints(&source.GetDesc(),0,1,0,Some(&mut fp),None,None,Some(&mut bytes));}
        let read=host.read_back_buffer(bytes).unwrap();
        let dsv=host.dsv(&depth.texture,Some(&D3D12_DEPTH_STENCIL_VIEW_DESC {
            Format:DXGI_FORMAT(format as i32),ViewDimension:D3D12_DSV_DIMENSION_TEXTURE2D,
            Flags:D3D12_DSV_FLAG_NONE,..Default::default()
        }));
        let clear_flags=if stencil {D3D12_CLEAR_FLAGS(3)}else{D3D12_CLEAR_FLAG_DEPTH};
        let run=|value:u8| {
            let start=std::time::Instant::now();
            let list=host.new_list().unwrap();
            list.settle(&depth,0x10);
            unsafe {list.list.ClearDepthStencilView(dsv,clear_flags,0.5,value,None);}
            let mut copy_ns=0u128;
            if let Some(twin)=&twin {
                list.settle(&depth,0x800);
                list.settle(&twin.colour,0x400);
                let before=std::time::Instant::now();
                record_twin_copy(&list.list,&depth.texture,twin,true);
                copy_ns+=before.elapsed().as_nanos();
                list.settle(&depth,0x10);
                unsafe {list.list.ClearDepthStencilView(dsv,clear_flags,0.25,value^0xff,None);}
                list.settle(&depth,0x400);
                list.settle(&twin.colour,0x800);
                let before=std::time::Instant::now();
                record_twin_copy(&list.list,&depth.texture,twin,false);
                copy_ns+=before.elapsed().as_nanos();
                list.settle(&depth,0x800);
                list.settle(&twin.colour,0x400);
                let before=std::time::Instant::now();
                record_twin_copy(&list.list,&depth.texture,twin,true);
                copy_ns+=before.elapsed().as_nanos();
                list.settle(&twin.colour,0x800);
            } else {
                list.settle(&depth,0x800);
            }
            let dst=D3D12_TEXTURE_COPY_LOCATION {
                pResource:unsafe {std::mem::transmute_copy(&read)},
                Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous:D3D12_TEXTURE_COPY_LOCATION_0 {PlacedFootprint:fp}
            };
            let src=D3D12_TEXTURE_COPY_LOCATION {
                pResource:unsafe {std::mem::transmute_copy(source)},
                Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous:D3D12_TEXTURE_COPY_LOCATION_0 {SubresourceIndex:0}
            };
            unsafe {list.list.CopyTextureRegion(&dst,0,0,0,&src,None);}
            list.close();
            host.execute(&[&list]);
            let elapsed=start.elapsed().as_nanos();
            assert!(unsafe {device.GetDeviceRemovedReason()}.is_ok());
            let mut ptr=std::ptr::null_mut();
            unsafe {
                read.Map(0,None,Some(&mut ptr)).unwrap();
                for y in 0..64usize {
                    let row=ptr.cast::<u8>().add(fp.Offset as usize+y*fp.Footprint.RowPitch as usize);
                    if stencil {
                        assert!(std::slice::from_raw_parts(row,64).iter().all(|&v|v==value));
                    } else {
                        assert!(std::slice::from_raw_parts(row.cast::<u32>(),64).iter().all(|&v|v==0.5f32.to_bits()));
                    }
                }
                read.Unmap(0,None);
            }
            (elapsed,copy_ns)
        };
        let measure=|| {
            let mut wall=0u128;
            let mut record=0u128;
            for value in [0u8,1,37,127,128,199,254,255] {
                let (w,r)=run(value);
                wall+=w;
                record+=r;
            }
            (wall,record)
        };
        for _ in 0..4 { let _=measure(); }
        for block in 0..8 {
            let (wall,record)=measure();
            println!("BATCH8_STENCIL_ARM format={format} twin={twin_expected} block={block} wall_ns={wall} record_ns={record} exact");
        }
        slot::<extern "system" fn(This)->u32>(resource,0x10)(resource);
    }
}
