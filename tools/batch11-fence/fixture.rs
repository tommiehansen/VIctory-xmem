
#[cfg(test)]
#[test]
fn batch11_fence_independent_timing() {
    let host=host().expect("D3D12 host");
    let empty=host.new_list().unwrap();
    empty.close();
    let mut color:Option<ID3D12Resource>=None;
    unsafe {
        host.device.CreateCommittedResource(
            &D3D12_HEAP_PROPERTIES{Type:D3D12_HEAP_TYPE_DEFAULT,..Default::default()},
            D3D12_HEAP_FLAG_NONE,&D3D12_RESOURCE_DESC {
                Dimension:D3D12_RESOURCE_DIMENSION_TEXTURE2D,Width:16,Height:16,
                DepthOrArraySize:1,MipLevels:1,Format:DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc:DXGI_SAMPLE_DESC{Count:1,Quality:0},
                Flags:D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,..Default::default()
            },D3D12_RESOURCE_STATE_RENDER_TARGET,None,&mut color).unwrap();
    }
    let color=color.unwrap();
    let clear=host.new_list().unwrap();
    let rtv=host.rtv(Some(&color),None);
    unsafe{clear.list.ClearRenderTargetView(rtv,&[0.25,0.5,0.75,1.0],None);}
    clear.close();
    for (kind,list) in [("empty",&empty),("clear",&clear)] {
        for sample in 0..17 {
            let start=std::time::Instant::now();
            for _ in 0..64 {host.execute(&[list]);}
            let ns=start.elapsed().as_nanos();
            assert!(unsafe{host.device.GetDeviceRemovedReason()}.is_ok());
            println!("BATCH11_FENCE_INDEPENDENT kind={kind} sample={sample} ns={ns} exact");
        }
    }
}
