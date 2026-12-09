//! Paired physical sanitizer vector-load screen.
use super::*;

#[test]
#[ignore = "physical AMD GPU timing"]
fn vector_sanitize_physical_screen() {
    let host=host().unwrap();
    let adapter=host.adapter_id();
    assert_eq!(u32::from_le_bytes(adapter[..4].try_into().unwrap()),0x1002);
    let mgr=manager().unwrap();
    let frequency=host.test_timestamp_frequency();
    assert!(frequency>0);
    let vector=sanitize_vector_hlsl();
    let mut stamps=None;
    unsafe { mgr.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {
        Type:D3D12_QUERY_HEAP_TYPE_TIMESTAMP,Count:2,NodeMask:0
    },&mut stamps).unwrap(); }
    let stamps:ID3D12QueryHeap=stamps.unwrap();
    let time_back=host.read_back_buffer(16).unwrap();
    println!("SANITIZE_VECTOR_DEVICE adapter={adapter:?} frequency={frequency}");
    for kind in 0..2u32 {
        let entry=if kind==0 {s!("clamp_ib")} else {s!("copy_vb")};
        let original=crate::host::compile(SANITIZE_HLSL,entry,s!("cs_5_1")).unwrap();
        let changed=crate::host::compile(&vector,entry,s!("cs_5_1")).unwrap();
        let psos=[root_pipeline(&mgr.device,&original,&mgr.sanitize_root).unwrap(),
                  root_pipeline(&mgr.device,&changed,&mgr.sanitize_root).unwrap()];
        for (case,n) in [4097u32,65536,262144].into_iter().enumerate() {
            for format in 0..2u32 {
                let mode=if kind==0 {format} else {format+2};
                let stride=if kind==0 {if format==0 {6} else {12}} else {if case==0 {mode*4} else {16}};
                let limit=if kind==0 {32768} else {stride};
                let bias=if kind==0 && format==0 {2} else {4};
                let src_bytes=(u64::from(n)*u64::from(stride)+u64::from(bias)+3)&!3;
                let dst_bytes=u64::from(n)*12;
                let mut input=vec![0u8;src_bytes as usize];
                let mut expected=Vec::with_capacity(n as usize);
                let mut counts=[0u32;5];
                for i in 0..n {
                    let at=(bias+i*stride) as usize;
                    if kind==0 {
                        let mut v=std::array::from_fn::<_,3,_>(|j| (i.wrapping_mul(4051).wrapping_add(j as u32*101))&0x7fff);
                        if i%19==0 {v[2]=32768+i%32768;}
                        for (j,&word) in v.iter().enumerate() {
                            if format==0 {
                                input[at+j*2..at+j*2+2].copy_from_slice(&(word as u16).to_le_bytes());
                            } else {input[at+j*4..at+j*4+4].copy_from_slice(&word.to_le_bytes());}
                        }
                        if v.iter().any(|&v|v>=limit) {counts[0]+=1;v=[0;3];}
                        expected.push(v);
                    } else {
                        let mut p=[0x3f800000u32,0xc0400000,if mode==3 {0x80000000} else {0}];
                        match i%31 {
                            0=>p[0]=0x7fc12345,1=>p[1]=0xffc00001,
                            2=>p[0]=0x7f800000,3=>p[1]=0xd01502fa,
                            4=>p[0]=0x501502f9,5=>p[0]=0x00000001,
                            6=>p[0]=0x80000000,_=>{}
                        }
                        for j in 0..mode as usize {input[at+j*4..at+j*4+4].copy_from_slice(&p[j].to_le_bytes());}
                        let mag=p.map(|v|v&0x7fffffff);
                        let class=if mag[0]>0x7f800000 {1}
                            else if mag[1..].iter().any(|&v|v>0x7f800000) {2}
                            else if mag.contains(&0x7f800000) {3}
                            else if mag.iter().any(|&v|v>0x501502f9) {4}
                            else {0};
                        if class!=0 {counts[class]+=1;}
                        if class==1||class==2 {p=[0x7fc00000;3];}
                        expected.push(p);
                    }
                }
                let (src,ptr)=host.upload_buffer(src_bytes).unwrap();
                unsafe {std::ptr::copy_nonoverlapping(input.as_ptr(),ptr,input.len());}
                let run=|sample:u32,arm:usize,warm:bool| {
                    let list=host.new_list().unwrap();
                    let l=list4(&list).unwrap();
                    let output=create_default_buffer(&mgr.device,dst_bytes,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_UNORDERED_ACCESS).unwrap();
                    let stats=create_default_buffer(&mgr.device,32,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_DEST).unwrap();
                    let back=host.read_back_buffer(dst_bytes+32).unwrap();
                    let (init,ptr)=host.upload_buffer(32).unwrap();
                    let seed=[7u32,11,13,17,19,23,29,31];
                    unsafe {std::ptr::copy_nonoverlapping(seed.as_ptr().cast::<u8>(),ptr,32);}
                    for b in [&src,&output,&stats,&back,&init,&time_back] {list.keep(b);}
                    let [x,y]=groups_of(n);
                    let params=[n,limit,bias,mode,x];
                    unsafe {
                        l.CopyBufferRegion(&stats,0,&init,0,32);
                        l.ResourceBarrier(&[crate::host::transition(&stats,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                        l.SetComputeRootSignature(&mgr.sanitize_root);
                        l.SetPipelineState(&psos[arm]);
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
                            crate::host::transition(&stats,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE)
                        ]);
                        l.CopyBufferRegion(&back,0,&output,0,dst_bytes);
                        l.CopyBufferRegion(&back,dst_bytes,&stats,0,32);
                    }
                    list.close();
                    let start=std::time::Instant::now();
                    host.execute(&[&list]);
                    let wall=start.elapsed().as_nanos();
                    let mut ptr=std::ptr::null_mut();
                    let (begin,end,gpu_ns)=unsafe {
                        time_back.Map(0,None,Some(&mut ptr)).unwrap();
                        let a=ptr.cast::<u64>().read_unaligned();
                        let b=ptr.cast::<u64>().add(1).read_unaligned();
                        time_back.Unmap(0,None);
                        assert!(a>0&&b>a);
                        (a,b,u128::from(b-a)*1_000_000_000/u128::from(frequency))
                    };
                    assert!(gpu_ns>0&&gpu_ns<=wall);
                    unsafe {
                        back.Map(0,None,Some(&mut ptr)).unwrap();
                        assert!(std::slice::from_raw_parts(ptr.cast::<[u32;3]>(),n as usize)==expected.as_slice(),"sanitizer output mismatch");
                        let got=std::slice::from_raw_parts(ptr.cast::<u8>().add(dst_bytes as usize).cast::<u32>(),8);
                        for j in 0..8 {assert_eq!(got[j],seed[j]+counts.get(j).copied().unwrap_or(0));}
                        back.Unmap(0,None);
                    }
                    assert_eq!(host.log_messages(),None);
                    assert!(unsafe {mgr.device.GetDeviceRemovedReason()}.is_ok());
                    list.reset();
                    println!("SANITIZE_VECTOR_EXACT kind={kind} n={n} format={format} sample={sample} arm={arm} warm={} begin={begin} end={end} frequency={frequency} gpu_ns={gpu_ns} wall_ns={wall}",warm as u8);
                };
                run(0,0,true);run(0,1,true);
                for sample in 0..3 {
                    for arm in if sample%2==0 {[0,1]} else {[1,0]} {run(sample,arm,false);}
                }
            }
        }
    }
}
