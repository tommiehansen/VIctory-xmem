
#[cfg(test)]
#[test]
#[ignore = "actual host texture staging and readback"]
fn batch7_gpu_written_staging() {
    use std::sync::atomic::Ordering::{Relaxed,Acquire};
    use victory_formats::texture::{Desc,Dimension,Layout,Swizzle};
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;
    use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,MEM_COMMIT,MEM_RESERVE,MEM_RELEASE,PAGE_READWRITE};
    let host=host().expect("D3D12 host");
    assert!(keep_gpu_written());
    let width=512u32;
    let layout=Layout::new(&Desc{dimension:Dimension::Tex2d,width,height:width,depth:1,mips:2,element_bytes:4,block:1,samples:1,swizzle:Swizzle::LINEAR}).unwrap();
    let size=layout.size as usize;
    let desc=D3D12_RESOURCE_DESC{Dimension:D3D12_RESOURCE_DIMENSION_TEXTURE2D,Width:width as u64,Height:width,DepthOrArraySize:1,MipLevels:2,Format:DXGI_FORMAT_R8G8B8A8_UNORM,SampleDesc:windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC{Count:1,Quality:0},Layout:D3D12_TEXTURE_LAYOUT_UNKNOWN,..Default::default()};
    let mut footprints=[D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();2];
    let mut rows=[0u32;2];let mut bytes=0;
    unsafe{host.device.GetCopyableFootprints(&desc,0,2,0,Some(footprints.as_mut_ptr()),Some(rows.as_mut_ptr()),None,Some(&mut bytes));}
    let heap=D3D12_HEAP_PROPERTIES{Type:D3D12_HEAP_TYPE_DEFAULT,CreationNodeMask:1,VisibleNodeMask:1,..Default::default()};
    let make_copy=||{
        let mut tex:Option<ID3D12Resource>=None;
        unsafe{host.device.CreateCommittedResource(&heap,D3D12_HEAP_FLAG_NONE,&desc,D3D12_RESOURCE_STATE_COPY_DEST,None,&mut tex).unwrap();}
        Arc::new(crate::resource::batch7_test_host_texture(tex.unwrap()))
    };
    let (writer,writer_ptr)=host.texture_staging(bytes).unwrap();
    unsafe{std::ptr::write_bytes(writer_ptr,0x72,bytes as usize);}
    let (readback,out)=host.shared_buffer(bytes).unwrap();
    let placed=|b:&ID3D12Resource,i:usize|D3D12_TEXTURE_COPY_LOCATION{pResource:unsafe{std::mem::transmute_copy(b)},Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:footprints[i]}};
    let sub=|b:&ID3D12Resource,i:usize|D3D12_TEXTURE_COPY_LOCATION{pResource:unsafe{std::mem::transmute_copy(b)},Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:i as u32}};
    let measure=|mode:u32|{
        let memory=unsafe{VirtualAlloc(std::ptr::null(),size.next_multiple_of(1<<16),MEM_COMMIT|MEM_RESERVE|0x0020_0000,PAGE_READWRITE)}.cast::<u8>();
        assert!(!memory.is_null());unsafe{std::ptr::write_bytes(memory,0x31,size);}
        let copy=make_copy();
        let old=if mode==4 {Some(make_copy())}else{None};
        if let Some(old)=&old{old.gpu_written.submit(old.gpu_written.record(None));}
        let (buffer,data)=host.texture_staging(bytes).unwrap();
        STAGED[0].fetch_add(1,Relaxed);STAGED[1].fetch_add(bytes,Relaxed);
        let stage=Arc::new(Staging{buffer,base:0,_piece:None,data,from_recheck:Default::default(),
            footprints:footprints.to_vec(),rows:rows.to_vec(),layout:layout.clone(),mips:2,first:0,level0:0,partly_first:Default::default(),valid_first:Default::default(),read:size,serial:copy.serial,holds:copy.holds.clone(),once:Default::default(),bytes,shape:[0;4],memory,last:Mutex::default(),dirty:true.into(),dirty_levels:u32::MAX.into(),uploaded:Default::default(),staged:Default::default(),used:Default::default(),expected:Default::default()});
        let bake=host.new_list().unwrap();
        let upload=host.new_list().unwrap();
        let count=if mode==2 {1}else if mode==0||mode==1||mode==3 {2}else{0};
        if count>0{
            let target=if mode==3 {&upload}else{&bake};
            for i in 0..count{unsafe{target.list.CopyTextureRegion(&sub(&copy.texture,i),0,0,0,&placed(&writer,i),None);}}
            let mask=if count==2 {copy.gpu_written.record(None)}else{copy.gpu_written.record(Some(0))};
            assert_ne!(mask,0);
            target.batch7_note_texture_copy(copy.clone(),mask);
        }
        upload.defer_texture(PreludeUpload{staging:stage.clone(),copy:copy.clone(),_placed:None,spared:0,valid:0});
        unsafe{
            upload.list.ResourceBarrier(&[crate::host::transition(&copy.texture,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            for i in 0..2{upload.list.CopyTextureRegion(&placed(&readback,i),0,0,0,&sub(&copy.texture,i),None);}
            upload.list.ResourceBarrier(&[crate::host::transition(&copy.texture,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_COPY_DEST)]);
        }
        bake.close();upload.close();
        if mode==0 {host.execute(&[&bake]);}
        let began=std::time::Instant::now();
        if mode==1||mode==2 {host.execute(&[&bake,&upload]);}else{host.execute(&[&upload]);}
        let ns=began.elapsed().as_nanos();
        let staged=stage.staged.load(Acquire);
        if mode>=2 {assert!(staged,"partial, same-list or new-generation fallback did not stage");}
        for i in 0..2 {
            let fp=footprints[i];
            let expected=if i<count {0x72}else{0x31};
            for y in 0..rows[i] as usize{
                let p=unsafe{out.cast::<u8>().add(fp.Offset as usize+y*fp.Footprint.RowPitch as usize)};
                assert!(unsafe{std::slice::from_raw_parts(p,fp.Footprint.Width as usize*4)}.iter().all(|&b|b==expected),"mode {mode} mip {i} row {y}");
            }
        }
        drop(bake);drop(upload);drop(stage);drop(copy);drop(old);
        assert_ne!(unsafe{VirtualFree(memory.cast(),0,MEM_RELEASE)},0);
        (ns,staged)
    };
    for mode in 0..5{
        let _=measure(mode);
        for block in 0..4{
            let mut ns=0;let mut staged=0;
            for _ in 0..4{let (n,s)=measure(mode);ns+=n;staged+=usize::from(s);}
            println!("BATCH7_TEXTURE mode={mode} block={block} total_ns={ns} staged={staged} exact");
        }
    }
}
