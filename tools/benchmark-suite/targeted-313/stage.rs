
#[cfg(test)]
pub(crate) struct PrcStreamStage {
    stage: Staging,
    target: ID3D12Resource,
    readback: ID3D12Resource,
    out: *mut u8,
    footprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    expected: u8,
    size: usize,
}
#[cfg(test)]
impl PrcStreamStage {
    pub(crate) fn new(expected:u8)->Self {
        use std::sync::atomic::Ordering::Relaxed;
        use victory_formats::texture::{Desc,Dimension,Layout,Swizzle};
        use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;
        use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
        let h=host().expect("WARP host");
        let (width,height)=(64u32,4u32);
        let layout=Layout::new(&Desc{dimension:Dimension::Tex2d,width,height,depth:1,mips:1,element_bytes:4,block:1,samples:1,swizzle:Swizzle::LINEAR}).unwrap();
        let size=layout.size as usize;
        let memory=unsafe{VirtualAlloc(std::ptr::null(),size,MEM_COMMIT|MEM_RESERVE|0x20_0000,PAGE_READWRITE)}.cast::<u8>();
        assert!(!memory.is_null());unsafe{std::ptr::write_bytes(memory,expected,size);}
        let desc=D3D12_RESOURCE_DESC{Dimension:D3D12_RESOURCE_DIMENSION_TEXTURE2D,Width:u64::from(width),Height:height,DepthOrArraySize:1,MipLevels:1,Format:DXGI_FORMAT_R8G8B8A8_UNORM,SampleDesc:windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC{Count:1,Quality:0},Layout:D3D12_TEXTURE_LAYOUT_UNKNOWN,..Default::default()};
        let mut footprint=D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();let mut rows=0;let mut total=0;
        unsafe{h.device.GetCopyableFootprints(&desc,0,1,0,Some(&mut footprint),Some(&mut rows),None,Some(&mut total));}
        assert_eq!(size,width as usize*height as usize*4);
        assert_eq!(footprint.Footprint.RowPitch,256);
        let (buffer,data)=h.texture_staging(total).unwrap();
        STAGED[0].fetch_add(1,Relaxed);STAGED[1].fetch_add(total,Relaxed);
        let stage=Staging{buffer,base:0,_piece:None,data,from_recheck:Default::default(),footprints:vec![footprint],rows:vec![rows],layout,mips:1,first:0,level0:0,read:size,serial:1,holds:Arc::new(Mutex::new(None)),once:Default::default(),bytes:total,shape:[0;4],memory,last:Mutex::default(),dirty:true.into(),dirty_levels:u32::MAX.into(),uploaded:Default::default(),used:Default::default(),expected:Default::default()};
        let heap=D3D12_HEAP_PROPERTIES{Type:D3D12_HEAP_TYPE_DEFAULT,CreationNodeMask:1,VisibleNodeMask:1,..Default::default()};
        let mut target:Option<ID3D12Resource>=None;
        unsafe{h.device.CreateCommittedResource(&heap,D3D12_HEAP_FLAG_NONE,&desc,D3D12_RESOURCE_STATE_COPY_DEST,None,&mut target).unwrap();}
        let (readback,out)=h.shared_buffer(total).unwrap();
        Self{stage,target:target.unwrap(),readback,out:out.cast(),footprint,expected,size}
    }
    pub(crate) fn rewrite(&mut self,expected:u8) {
        self.expected=expected;
        unsafe{std::ptr::write_bytes(self.stage.memory as *mut u8,expected,self.size);}
    }
    pub(crate) fn refresh_record(&self,list:&HostList)->usize {
        self.stage.refresh();
        assert!(claim_upload(&self.stage.uploaded,&self.stage.dirty).is_some());
        let placed=|b:&ID3D12Resource|D3D12_TEXTURE_COPY_LOCATION{pResource:unsafe{std::mem::transmute_copy(b)},Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:self.footprint}};
        let sub=D3D12_TEXTURE_COPY_LOCATION{pResource:unsafe{std::mem::transmute_copy(&self.target)},Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:0}};
        unsafe{
            list.list.CopyTextureRegion(&sub,0,0,0,&placed(&self.stage.buffer),None);
            list.list.ResourceBarrier(&[crate::host::transition(&self.target,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            list.list.CopyTextureRegion(&placed(&self.readback),0,0,0,&sub,None);
            list.list.ResourceBarrier(&[crate::host::transition(&self.target,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_COPY_DEST)]);
        }
        self.size
    }
    pub(crate) fn verify(&self){
        assert!(unsafe{std::slice::from_raw_parts(self.out,self.size)}.iter().all(|&b|b==self.expected),"actual texture readback");
    }
}
