//! Exact production TLAS remap shader comparison, bounded GPU screen.
use super::*;

#[test]
fn group_remap_compiles() {
    let code = crate::host::compile(REMAP_GROUP_STATS_HLSL, s!("remap"), s!("cs_5_1")).unwrap();
    assert!(!code.is_empty());
}

#[test]
#[ignore = "physical AMD GPU timing"]
fn group_remap_physical_screen() {
    let host = host().unwrap();
    assert_eq!(u32::from_le_bytes(host.adapter_id()[..4].try_into().unwrap()), 0x1002);
    let mgr = manager().unwrap();
    assert!(mgr.marks.is_none() && use_group_remap(4096, false));
    assert!(!use_group_remap(4095, false) && !use_group_remap(65536, true));
    let candidate = mgr.remap_group_pso.as_ref().expect("group shader active");
    let frequency = host.test_timestamp_frequency();
    assert!(frequency > 0);
    let mut stamps = None;
    unsafe { mgr.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {
        Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0
    }, &mut stamps).unwrap(); }
    let stamps: ID3D12QueryHeap = stamps.unwrap();
    let time_back = host.read_back_buffer(16).unwrap();
    let live: Vec<_> = (1..=8192u64).map(|i| (0x123400000000 + i*256, 0x456700000000 + i*512)).collect();
    let (entries, named) = table_entries(32768, &live);
    assert_eq!(named.len(), live.len());
    let (table, ptr) = host.upload_buffer((entries.len()*16) as u64).unwrap();
    unsafe { std::ptr::copy_nonoverlapping(entries.as_ptr().cast::<u8>(), ptr, entries.len()*16); }
    let table_va = unsafe { table.GetGPUVirtualAddress() };
    println!("REMAP_GROUP_DEVICE adapter={:?} frequency={frequency}",host.adapter_id());
    for n in [4097u32, 16384, 65536, 131072] {
        let bytes = u64::from(n)*64;
        for mode in 0..3 {
            let mut input = Vec::<[u32;16]>::with_capacity(n as usize);
            let mut expected = Vec::with_capacity(n as usize);
            let mut missing_keys = std::collections::HashSet::new();
            let (mut found,mut missing) = (0u32,0u32);
            for i in 0..n {
                let key = if mode==2 || (mode==1 && i%5==1) {
                    0x998800000000 + u64::from(i)*256
                } else if mode==1 && i%5==0 { 0 }
                else { live[(i.wrapping_mul(4051) as usize)%live.len()].0 };
                let mut words = std::array::from_fn::<_,16,_>(|j| i.wrapping_mul(0x9e3779b9).wrapping_add(j as u32));
                words[12] = (i & 0x00ffffff) | 0xff000000;
                words[14] = key as u32;
                words[15] = (key>>32) as u32;
                input.push(words);
                if key != 0 {
                    match remap_lookup(&entries,key).filter(|va|*va!=0) {
                        Some(va) => { found+=1; words[14]=va as u32; words[15]=(va>>32) as u32; },
                        None => { missing+=1; missing_keys.insert(key); words[12]&=0x00ffffff; words[14]=0; words[15]=0; }
                    }
                }
                expected.push(words);
            }
            // Exercise source bias and a partial final group without changing the table.
            let bias = if mode==1 { 16u32 } else { 0 };
            // Root SRV base is 16-byte aligned; the shader's byte offset is independently verified.
            let (src,ptr) = host.upload_buffer(bytes+u64::from(bias)).unwrap();
            unsafe { std::ptr::copy_nonoverlapping(input.as_ptr().cast::<u8>(),ptr.add(bias as usize),bytes as usize); }
            let run = |sample:u32,arm:u32,warm:bool| {
                let list=host.new_list().unwrap();
                let l=list4(&list).unwrap();
                let output=create_default_buffer(&mgr.device,bytes,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_UNORDERED_ACCESS).unwrap();
                let stats=create_default_buffer(&mgr.device,16,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_DEST).unwrap();
                let back=host.read_back_buffer(bytes+16).unwrap();
                let (init,init_ptr)=host.upload_buffer(16).unwrap();
                let prior=if sample%2==1 { [7u32,9,0x76543210,0x12345678] } else { [0u32;4] };
                unsafe { std::ptr::copy_nonoverlapping(prior.as_ptr().cast::<u8>(),init_ptr,16); }
                for b in [&src,&table,&output,&stats,&back,&init,&time_back] { list.keep(b); }
                let [x,y]=groups_of(n);
                let params=[n,32767,bias,x];
                unsafe {
                    l.CopyBufferRegion(&stats,0,&init,0,16);
                    l.ResourceBarrier(&[crate::host::transition(&stats,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                    l.SetComputeRootSignature(&mgr.remap_root);
                    l.SetPipelineState(if arm==0 { &mgr.remap_pso } else { candidate });
                    l.SetComputeRoot32BitConstants(0,4,params.as_ptr().cast(),0);
                    l.SetComputeRootShaderResourceView(1,src.GetGPUVirtualAddress());
                    l.SetComputeRootShaderResourceView(2,table_va);
                    l.SetComputeRootUnorderedAccessView(3,output.GetGPUVirtualAddress());
                    l.SetComputeRootUnorderedAccessView(4,stats.GetGPUVirtualAddress());
                    l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0);
                    l.Dispatch(x,y,1);
                    l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,1);
                    l.ResolveQueryData(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0,2,&time_back,0);
                    l.ResourceBarrier(&[
                        crate::host::transition(&output,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                        crate::host::transition(&stats,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                    ]);
                    l.CopyBufferRegion(&back,0,&output,0,bytes);
                    l.CopyBufferRegion(&back,bytes,&stats,0,16);
                }
                list.close();
                let started=std::time::Instant::now();
                host.execute(&[&list]);
                let wall=started.elapsed().as_nanos();
                let mut ptr=std::ptr::null_mut();
                let (begin,end,gpu_ns)=unsafe {
                    time_back.Map(0,None,Some(&mut ptr)).unwrap();
                    let a=ptr.cast::<u64>().read_unaligned();
                    let b=ptr.cast::<u64>().add(1).read_unaligned();
                    time_back.Unmap(0,None);
                    assert!(a>0 && b>a);
                    (a,b,u128::from(b-a)*1_000_000_000/u128::from(frequency))
                };
                assert!(gpu_ns>0 && gpu_ns<=wall);
                unsafe {
                    back.Map(0,None,Some(&mut ptr)).unwrap();
                    let got=std::slice::from_raw_parts(ptr.cast::<[u32;16]>(),n as usize);
                    assert!(got==expected.as_slice(),"instance bytes mismatch n={n} mode={mode} arm={arm}");
                    let count=std::slice::from_raw_parts(ptr.cast::<u8>().add(bytes as usize).cast::<u32>(),4);
                    assert_eq!(count[0],prior[0]+found);
                    assert_eq!(count[1],prior[1]+missing);
                    if prior[1]!=0 || missing==0 { assert_eq!(&count[2..],&prior[2..]); }
                    else { assert!(missing_keys.contains(&(u64::from(count[2])|(u64::from(count[3])<<32)))); }
                    back.Unmap(0,None);
                }
                assert_eq!(host.log_messages(),None);
                assert!(unsafe { mgr.device.GetDeviceRemovedReason() }.is_ok());
                list.reset();
                println!("REMAP_GROUP_EXACT n={n} mode={mode} sample={sample} arm={arm} warm={} begin={begin} end={end} frequency={frequency} gpu_ns={gpu_ns} wall_ns={wall} found={found} missing={missing}",warm as u8);
            };
            run(0,0,true); run(0,1,true);
            for sample in 0..4 {
                for arm in if sample%2==0 {[0,1]} else {[1,0]} { run(sample,arm,false); }
            }
        }
    }
}
