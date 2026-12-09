//! Paired physical packed-index screen, using the production PSOs.
use super::*;

#[test]
#[ignore = "physical AMD GPU timing"]
fn packed_index_physical_screen() {
    let host = host().unwrap();
    let adapter = host.adapter_id();
    assert_eq!(u32::from_le_bytes(adapter[..4].try_into().unwrap()), 0x1002);
    let mgr = manager().unwrap();
    let psos = [&mgr.clamp_ib_pso, mgr.clamp_ib16_pso.as_ref().expect("packed production PSO")];
    let frequency = host.test_timestamp_frequency();
    assert!(frequency > 0);
    let mut stamps = None;
    unsafe {
        mgr.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {
            Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0,
        }, &mut stamps).unwrap();
    }
    let stamps: ID3D12QueryHeap = stamps.unwrap();
    let time_back = host.read_back_buffer(16).unwrap();
    println!("PACKED_INDEX_DEVICE adapter={adapter:?} frequency={frequency}");
    for n in [4097u32, 65535, 65536, 65537, 262145] {
        for bias in [0u32, 2] {
            for invalid in [0u32, 19] {
                let limit = if invalid == 0 { 65536 } else { 32768 };
                let src_bytes = (u64::from(n)*6 + u64::from(bias)).next_multiple_of(4);
                let mut input = vec![0u8; src_bytes as usize];
                let mut expected = Vec::with_capacity(n as usize * 3);
                let mut bad = 0u32;
                for i in 0..n {
                    let mut tri = std::array::from_fn::<_,3,_>(|j| ((i.wrapping_mul(4051).wrapping_add(j as u32*101)) & (limit-1)) as u16);
                    if invalid != 0 && i % invalid == 0 { tri[2] = 65535; }
                    for (j, &word) in tri.iter().enumerate() {
                        let at = (bias + i*6) as usize + j*2;
                        input[at..at+2].copy_from_slice(&word.to_le_bytes());
                    }
                    if tri.iter().any(|&v| u32::from(v) >= limit) {
                        tri = [0;3]; bad += 1;
                    }
                    expected.extend_from_slice(&tri);
                }
                let (src, ptr) = host.upload_buffer(src_bytes).unwrap();
                unsafe { std::ptr::copy_nonoverlapping(input.as_ptr(),ptr,input.len()); }
                let run = |sample:u32, arm:usize, warm:bool| {
                    let active = arm == 1 && packed_index_eligible(2, n, mgr.clamp_ib16_pso.is_some());
                    assert_eq!(active, arm == 1 && n >= 65_536);
                    let bytes = if !active { u64::from(n)*12 } else { (u64::from(n)*6).next_multiple_of(4) };
                    let list = host.new_list().unwrap();
                    let l = list4(&list).unwrap();
                    let output = create_default_buffer(&mgr.device,bytes,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_UNORDERED_ACCESS).unwrap();
                    let stats = create_default_buffer(&mgr.device,32,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_DEST).unwrap();
                    let back = host.read_back_buffer(bytes+32).unwrap();
                    let (init, ptr) = host.upload_buffer(32).unwrap();
                    let seed = [7u32,11,13,17,19,23,29,31];
                    unsafe { std::ptr::copy_nonoverlapping(seed.as_ptr().cast::<u8>(),ptr,32); }
                    for b in [&src,&output,&stats,&back,&init,&time_back] { list.keep(b); }
                    let [x,y] = groups_of(if !active {n} else {n.div_ceil(2)});
                    let params = [n,limit,bias,if !active {0} else {4},x];
                    unsafe {
                        l.CopyBufferRegion(&stats,0,&init,0,32);
                        l.ResourceBarrier(&[crate::host::transition(&stats,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                        l.SetComputeRootSignature(&mgr.sanitize_root);
                        l.SetPipelineState(psos[usize::from(active)]);
                        l.SetComputeRoot32BitConstants(0,5,params.as_ptr().cast(),0);
                        l.SetComputeRootShaderResourceView(1,src.GetGPUVirtualAddress());
                        l.SetComputeRootUnorderedAccessView(2,output.GetGPUVirtualAddress());
                        l.SetComputeRootUnorderedAccessView(3,stats.GetGPUVirtualAddress());
                        l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0);
                        l.Dispatch(x,y,1);
                        l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,1);
                        l.ResolveQueryData(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0,2,&time_back,0);
                        l.ResourceBarrier(&[
                            crate::host::transition(&output,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                            crate::host::transition(&stats,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                        ]);
                        l.CopyBufferRegion(&back,0,&output,0,bytes);
                        l.CopyBufferRegion(&back,bytes,&stats,0,32);
                    }
                    list.close();
                    let start = std::time::Instant::now();
                    host.execute(&[&list]);
                    let wall = start.elapsed().as_nanos();
                    let mut ptr = std::ptr::null_mut();
                    let (begin,end,gpu_ns) = unsafe {
                        time_back.Map(0,None,Some(&mut ptr)).unwrap();
                        let a = ptr.cast::<u64>().read_unaligned();
                        let b = ptr.cast::<u64>().add(1).read_unaligned();
                        time_back.Unmap(0,None);
                        assert!(a>0 && b>a);
                        (a,b,u128::from(b-a)*1_000_000_000/u128::from(frequency))
                    };
                    assert!(gpu_ns>0 && gpu_ns<=wall);
                    unsafe {
                        back.Map(0,None,Some(&mut ptr)).unwrap();
                        if !active {
                            let got=std::slice::from_raw_parts(ptr.cast::<u32>(),expected.len());
                            assert!(got.iter().zip(&expected).all(|(&a,&b)| a==u32::from(b)));
                        } else {
                            let got=std::slice::from_raw_parts(ptr.cast::<u16>(),bytes as usize/2);
                            assert_eq!(&got[..expected.len()],expected.as_slice());
                            assert!(got[expected.len()..].iter().all(|&v| v==0));
                        }
                        let got=std::slice::from_raw_parts(ptr.cast::<u8>().add(bytes as usize).cast::<u32>(),8);
                        assert_eq!(got[0],seed[0]+bad);
                        assert_eq!(&got[1..],&seed[1..]);
                        back.Unmap(0,None);
                    }
                    assert_eq!(host.log_messages(),None);
                    assert!(unsafe {mgr.device.GetDeviceRemovedReason()}.is_ok());
                    list.reset();
                    println!("PACKED_INDEX_EXACT n={n} bias={bias} invalid={invalid} sample={sample} arm={arm} active={} warm={} bytes={bytes} begin={begin} end={end} frequency={frequency} gpu_ns={gpu_ns} wall_ns={wall}",active as u8,warm as u8);
                };
                run(0,0,true); run(0,1,true);
                for sample in 0..4 {
                    for arm in if sample%2==0 {[0,1]} else {[1,0]} { run(sample,arm,false); }
                }
            }
        }
    }
}
