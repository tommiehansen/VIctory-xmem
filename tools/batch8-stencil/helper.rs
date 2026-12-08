#[cfg(all(test,windows))]
pub(crate) fn dr39_test_depth_layout(format:u32, flags:u32)->This {
    let heap=HeapProperties {kind:1,cpu_pages:0,pool:0,creation_nodes:0,visible_nodes:0};
    let desc=ResourceDesc {dimension:3,alignment:0,width:64,height:64,depth_or_array_size:1,
        mip_levels:1,format,sample_count:1,sample_quality:0,layout:0,flags};
    let mut out=std::ptr::null();
    assert_eq!(create_committed(std::ptr::null(),&heap,0,&desc,0,std::ptr::null(),
        &RESOURCE_IIDS[0],&mut out),S_OK);
    out
}
