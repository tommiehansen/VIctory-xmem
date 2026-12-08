//! Test-only original physical remap fixtures; native HashMap retained in every arm.
use super::*;

fn remap_command_signature(device: &ID3D12Device, remap_root: &ID3D12RootSignature) -> windows::core::Result<ID3D12CommandSignature> {
            let args = [
                D3D12_INDIRECT_ARGUMENT_DESC {
                    Type: D3D12_INDIRECT_ARGUMENT_TYPE_SHADER_RESOURCE_VIEW,
                    Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
                        ShaderResourceView: D3D12_INDIRECT_ARGUMENT_DESC_0_3 { RootParameterIndex: 2 },
                    },
                },
                D3D12_INDIRECT_ARGUMENT_DESC {
                    Type: D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT,
                    Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
                        Constant: D3D12_INDIRECT_ARGUMENT_DESC_0_1 {
                            RootParameterIndex: 0,
                            DestOffsetIn32BitValues: 1,
                            Num32BitValuesToSet: 1,
                        },
                    },
                },
                D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() },
            ];
            let desc = D3D12_COMMAND_SIGNATURE_DESC {
                ByteStride: REMAP_ARGS as u32,
                NumArgumentDescs: args.len() as u32,
                pArgumentDescs: args.as_ptr(),
                NodeMask: 0,
            };
            let mut sig: Option<ID3D12CommandSignature> = None;
            // SAFETY: a description of three arguments of `remap_root`'s.
            unsafe { device.CreateCommandSignature(&desc, remap_root, &mut sig) }
                .inspect_err(|e| {
                    tracing::error!(error = %e, "hwrt: the remap's indirect command is refused by the host card's driver")
                })?;
            sig.ok_or_else(windows::core::Error::empty)
}

    // Actual remap compute/indirect submission with real upload resources;
    // this fixture intentionally does not claim DXR ray-hit coverage.
    #[test]
    #[ignore = "isolated WARP or physical remap submission lifecycle"]
    fn prc_hwrt_remap_indirect_lifecycle() {
        let h = host().expect("requested host");
        let device = &h.device;
        let code = crate::host::compile(REMAP_HLSL, s!("remap"), s!("cs_5_1")).expect("remap compiler");
        let root: ID3D12RootSignature = unsafe { device.CreateRootSignature(0, &code).unwrap() };
        let pso = root_pipeline(device, &code, &root).unwrap();
        let physical = std::env::var("VICTORY_D3D12_WARP").as_deref() != Ok("1");
        let adapter = h.adapter_id();
        let vendor = u32::from_le_bytes(adapter[..4].try_into().unwrap());
        if physical {
            assert_eq!(vendor, 0x1002, "physical AMD adapter required");
            assert!(raytracing_tier(device).0 >= D3D12_RAYTRACING_TIER_1_1.0, "DXR 1.1 required");
        }
        // Direct recording is a separately labelled software proxy, not a
        // successful execution of the production indirect signature.
        let sig = physical.then(|| remap_command_signature(device, &root).expect("physical indirect signature"));
        let mode = if physical { "indirect" } else { "direct_proxy" };
        println!("HWRT_REMAP_ADAPTER mode={mode} vendor={vendor:#x} adapter={adapter:?} driver={} tier={}",h.driver(),raytracing_tier(device).0);
        let n = 256usize;
        let bytes = (n * 64) as u64;
        let (source, source_ptr) = h.upload_buffer(bytes).unwrap();
        let (zeros, zeros_ptr) = h.upload_buffer(256).unwrap();
        unsafe { std::ptr::write_bytes(zeros_ptr, 0, 256); }
        let dst = create_default_buffer(device, bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS).unwrap();
        let stats = create_default_buffer(device, 256, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_COPY_DEST).unwrap();
        let read = h.read_back_buffer(bytes).unwrap();
        let counters = h.read_back_buffer(256).unwrap();
        for block in 0..8 {
            let order = if block % 2 == 0 { [false,true,true,false] } else { [true,false,false,true] };
            for (pos,reuse) in order.into_iter().enumerate() {
                let mut ledger = Ledger::<u64>::new();

                let mut oracle = std::collections::BTreeMap::new();
                let mut cache = remap::TableCache::<ID3D12Resource,Vec<u64>>::default();
                let mut run = remap::RemapRun::default();
                let (args, args_ptr) = h.upload_buffer(REMAP_ARGS).unwrap();
                unsafe { args_ptr.add(12).cast::<[u32;3]>().write_unaligned([4,1,1]); }
                let record = |va: u64, mask: u32| {
                let list = h.new_list().unwrap();
                let l = list4(&list).expect("command list4");
                unsafe {
                    l.CopyBufferRegion(&stats, 0, &zeros, 0, 256);
                    l.ResourceBarrier(&[crate::host::transition(&stats,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                    l.SetComputeRootSignature(&root);
                    l.SetPipelineState(&pso);
                    l.SetComputeRoot32BitConstants(0,4,[n as u32,0,0,4].as_ptr().cast(),0);
                    l.SetComputeRootShaderResourceView(1,source.GetGPUVirtualAddress());
                    l.SetComputeRootUnorderedAccessView(3,dst.GetGPUVirtualAddress());
                    l.SetComputeRootUnorderedAccessView(4,stats.GetGPUVirtualAddress());
                    if let Some(sig) = &sig {
                        l.ExecuteIndirect(sig,1,&args,0,None::<&ID3D12Resource>,0);
                    } else {
                        l.SetComputeRoot32BitConstant(0,mask,1);
                        l.SetComputeRootShaderResourceView(2,va);
                        l.Dispatch(4,1,1);
                    }
                    l.ResourceBarrier(&[
                        crate::host::transition(&dst,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                        crate::host::transition(&stats,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                    ]);
                    l.CopyBufferRegion(&read,0,&dst,0,bytes);
                    l.CopyBufferRegion(&counters,0,&stats,0,256);
                    l.ResourceBarrier(&[
                        crate::host::transition(&dst,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
                        crate::host::transition(&stats,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_COPY_DEST),
                    ]);
                }
                list.close();
                list
                };
                let indirect_list = physical.then(|| record(0,0));
                let mut prepare_ns=0u128;
                let mut submit_ns=0u128;
                let mut record_ns=0u128;
                let mut retire_ns=0u128;
                for generation in 1..=16u64 {
                    let started=std::time::Instant::now();
                    if generation==1 {
                        for i in 1..=1024u64 {
                            let key=i*256;
                            let value=0x10000000+i*512;
                            ledger.put(key,Placed::new(i,value,true,0,Vec::new()));
                            oracle.insert(key,value);
                        }
                    } else if generation%4==0 {
                        let lo=(generation*7)*256;
                        let hi=lo+4096;
                        ledger.free(generation,lo,hi);
                        ledger.catch_up(generation+1);
                        oracle.retain(|&key,_| key<lo||key>=hi);
                        let value=0x20000000+generation*512;
                        ledger.put(lo,Placed::new(2048+generation,value,true,0,Vec::new()));
                        oracle.insert(lo,value);
                    }
                    let mut expected=Vec::with_capacity(n*16);
                    let mut found=0u32;
                    let mut missing=0u32;
                    let mut missing_keys=Vec::new();
                    for i in 0..n {
                        let key=if i%17==0 {0} else if i%19==0 {0x40000000+(i as u64)*256} else {((i*3+generation as usize)%1024+1) as u64*256};
                        let mut words=[0u32;16];
                        for k in 0..14 {words[k]=(generation as u32).wrapping_mul(37).wrapping_add((i*16+k) as u32);}
                        words[12]|=0xff000000;
                        words[14]=key as u32;
                        words[15]=(key>>32) as u32;
                        unsafe {std::ptr::copy_nonoverlapping(words.as_ptr(),source_ptr.cast::<u32>().add(i*16),16);}
                        if key!=0 {
                            if let Some(&v)=oracle.get(&key) {
                                found+=1;words[14]=v as u32;words[15]=(v>>32) as u32;
                            } else {
                                missing+=1;missing_keys.push(key);words[12]&=0xffffff;words[14]=0;words[15]=0;
                            }
                        }
                        expected.extend(words);
                    }
                    let table=cache.prepare_remap(ledger.version,reuse,
                        |buf| {
                            let mut refs=Vec::with_capacity(oracle.len());
                            for (key,p) in ledger.placed_blases() {buf.push((key,p.host));refs.push(p.host);}
                            (refs,0)
                        },
                        |named,refs| named.iter().map(|&i|refs[i]).collect(),
                        |entries| {
                            let size=std::mem::size_of_val(entries) as u64;
                            let (buffer,ptr)=h.upload_buffer(size)?;
                            unsafe {std::ptr::copy_nonoverlapping(entries.as_ptr().cast::<u8>(),ptr,size as usize);}
                            let va=unsafe {buffer.GetGPUVirtualAddress()};
                            Some((buffer,va,size))
                        },drop,drop).expect("remap upload");
                    let bound=run.bind_no_wait(table,generation,generation-1,
                        |va,mask| unsafe {args_ptr.cast::<u64>().write_unaligned(va);args_ptr.add(8).cast::<u32>().write_unaligned(mask);},
                        drop,drop,drop);
                    assert!(!bound.prior_in_flight && !bound.same_sub_conflict);
                    prepare_ns+=started.elapsed().as_nanos();
                    let started=std::time::Instant::now();
                    let direct_list = if physical { None } else {
                        // Read the same bound arguments that production ExecuteIndirect consumes.
                        let va = unsafe { args_ptr.cast::<u64>().read_unaligned() };
                        let mask = unsafe { args_ptr.add(8).cast::<u32>().read_unaligned() };
                        Some(record(va,mask))
                    };
                    let list = indirect_list.as_ref().or(direct_list.as_ref()).unwrap();
                    record_ns+=started.elapsed().as_nanos();
                    let started=std::time::Instant::now();
                    h.execute(&[list]);
                    submit_ns+=started.elapsed().as_nanos();
                    let started=std::time::Instant::now();
                    drop(direct_list);
                    retire_ns+=started.elapsed().as_nanos();
                    unsafe {
                        let mut ptr=std::ptr::null_mut();
                        read.Map(0,None,Some(&mut ptr)).unwrap();
                        assert_eq!(std::slice::from_raw_parts(ptr.cast::<u32>(),n*16),expected);
                        read.Unmap(0,None);
                        counters.Map(0,None,Some(&mut ptr)).unwrap();
                        let got=std::slice::from_raw_parts(ptr.cast::<u32>(),4);
                        assert_eq!(&got[..2],&[found,missing]);
                        if missing!=0 {assert!(missing_keys.contains(&(u64::from(got[2])|(u64::from(got[3])<<32))));}
                        counters.Unmap(0,None);
                    }
                }
                let stats=cache.stats;
                let t=std::time::Instant::now();
                drop(run);drop(cache);drop(indirect_list);drop(args);
                retire_ns+=t.elapsed().as_nanos();
                assert_eq!(stats.snapshot_hits,if reuse {11}else{0});
                println!("HWRT_REMAP_LIFECYCLE mode={mode} block={block} pos={pos} reuse={} submissions=16 words={} hits={} allocations={} copied_bytes={} prepare_ns={prepare_ns} record_ns={record_ns} submit_ns={submit_ns} retire_ns={retire_ns} oracle=exact",u32::from(reuse),16*n*16,stats.snapshot_hits,stats.upload_allocs,stats.copied_bytes);
            }
        }
    }


    // Physical streaming/remap -> TLAS -> inline ray query. The two BLASes
    // are retained for the whole fixture; this is not a title lifetime soak.
    #[test]
    #[ignore = "physical AMD DXR 1.1 and compiled ray query required"]
    fn prc_hwrt_remap_ray_hit_equivalence() {
        let h = host().expect("requested host");
        let device = &h.device;
        let adapter = h.adapter_id();
        assert_eq!(u32::from_le_bytes(adapter[..4].try_into().unwrap()),0x1002);
        assert!(raytracing_tier(device).0 >= D3D12_RAYTRACING_TIER_1_1.0);
        let device5: ID3D12Device5 = device.cast().unwrap();
        let ray_code = std::fs::read(std::env::var_os("PRC_RAY_QUERY_DXIL").expect("compiled ray query")).unwrap();
        let remap_code = crate::host::compile(REMAP_HLSL,s!("remap"),s!("cs_5_1")).unwrap();
        let root: ID3D12RootSignature = unsafe { device.CreateRootSignature(0,&remap_code).unwrap() };
        let ray_root: ID3D12RootSignature = unsafe { device.CreateRootSignature(0,&ray_code).unwrap() };
        let pso = root_pipeline(device,&remap_code,&root).unwrap();
        let ray_pso = root_pipeline(device,&ray_code,&ray_root).unwrap();
        let sig = remap_command_signature(device,&root).unwrap();
        let make = |bytes,state| create_default_buffer(device,bytes,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,state).unwrap();
        let va = |b: &ID3D12Resource| unsafe { b.GetGPUVirtualAddress() };
        let (vertices,ptr) = h.upload_buffer(72).unwrap();
        let mut blases = Vec::new();
        for (i,z) in [2.0f32,4.0].into_iter().enumerate() {
            let verts = [-1.0f32,-1.0,z, 1.0,-1.0,z, 0.0,1.0,z];
            unsafe { std::ptr::copy_nonoverlapping(verts.as_ptr(),ptr.cast::<f32>().add(i*9),9); }
            let geom = D3D12_RAYTRACING_GEOMETRY_DESC {
                Type: D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES,
                Flags: D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE,
                Anonymous: D3D12_RAYTRACING_GEOMETRY_DESC_0 {
                    Triangles: D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
                        Transform3x4: 0, IndexFormat: DXGI_FORMAT_UNKNOWN,
                        VertexFormat: DXGI_FORMAT_R32G32B32_FLOAT,
                        IndexCount: 0, VertexCount: 3, IndexBuffer: 0,
                        VertexBuffer: D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE {
                            StartAddress: va(&vertices)+i as u64*36, StrideInBytes: 12,
                        },
                    },
                },
            };
            let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
                Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,
                Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE,
                NumDescs: 1, DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
                Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { pGeometryDescs: &geom },
            };
            let mut info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
            unsafe { device5.GetRaytracingAccelerationStructurePrebuildInfo(&inputs,&mut info); }
            assert!(info.ResultDataMaxSizeInBytes > 0 && info.ScratchDataSizeInBytes > 0);
            let dest = make(info.ResultDataMaxSizeInBytes,D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE);
            let scratch = make(info.ScratchDataSizeInBytes,D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
            let list = h.new_list().unwrap();
            let l = list4(&list).unwrap();
            unsafe {
                l.BuildRaytracingAccelerationStructure(&D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
                    DestAccelerationStructureData: va(&dest), Inputs: inputs,
                    SourceAccelerationStructureData: 0, ScratchAccelerationStructureData: va(&scratch),
                },None);
                l.ResourceBarrier(&[uav_barrier()]);
            }
            list.close();
            h.execute(&[&list]);
            blases.push(dest);
        }
        let n = std::env::var("PRC_RAY_INSTANCES").map_or(2, |v| v.parse::<usize>().expect("instance count"));
        assert!([2,256,1024].contains(&n), "qualified synthetic replay sizes");
        let misses = (n/4).max(1);
        let rays = n + misses;
        let instance_bytes = n as u64 * 64;
        let ray_bytes = rays as u64 * 12;
        let remap_groups = (n as u32).div_ceil(64);
        let ray_groups = (rays as u32).div_ceil(64);
        let (source,source_ptr) = h.upload_buffer(instance_bytes).unwrap();
        let (zeros,zero_ptr) = h.upload_buffer(256).unwrap();
        unsafe { std::ptr::write_bytes(zero_ptr,0,256); }
        let instances = make(instance_bytes,D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
        let stats = make(256,D3D12_RESOURCE_STATE_COPY_DEST);
        let output = make(ray_bytes,D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
        let read = h.read_back_buffer(instance_bytes+8+ray_bytes).unwrap();
        let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
            Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
            Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE,
            NumDescs: n as u32, DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
            Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { InstanceDescs: va(&instances) },
        };
        let mut info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
        unsafe { device5.GetRaytracingAccelerationStructurePrebuildInfo(&inputs,&mut info); }
        assert!(info.ResultDataMaxSizeInBytes > 0 && info.ScratchDataSizeInBytes > 0);
        let tlas = make(info.ResultDataMaxSizeInBytes,D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE);
        let scratch = make(info.ScratchDataSizeInBytes,D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
        println!("HWRT_RAY_ADAPTER adapter={adapter:?} driver={} tier={}",h.driver(),raytracing_tier(device).0);
        for block in 0..8 {
            let order = if block%2==0 {[0,1,2,2,1,0]} else {[2,1,0,0,1,2]};
            for (pos,arm) in order.into_iter().enumerate() {
                let reuse = arm==2;
                let mut ledger = Ledger::<usize>::new();

                let mut cache = remap::TableCache::<ID3D12Resource,Vec<ID3D12Resource>>::default();
                let mut run = remap::RemapRun::default();
                let (args,args_ptr) = h.upload_buffer(REMAP_ARGS).unwrap();
                unsafe { args_ptr.add(12).cast::<[u32;3]>().write_unaligned([remap_groups,1,1]); }
                let keys: Vec<u64> = (1..=n as u64).map(|i| i*0x10000).collect();
                let mut owners: Vec<usize> = (0..n).map(|i| i%2).collect();
                let mut prepare_ns=0u128;
                let mut record_ns=0u128;
                let mut submit_ns=0u128;
                let mut retire_ns=0u128;
                for generation in 1..=16u64 {
                    let started=std::time::Instant::now();
                    if generation==1 || generation%4==0 {
                        let changed = |i: usize| generation==1 || n==2 || i%4==(generation as usize/4)%4;
                        if generation!=1 {
                            for (i,&key) in keys.iter().enumerate() {
                                if changed(i) { ledger.free(generation,key,key+256); owners[i]^=1; }
                            }
                            ledger.catch_up(generation+1);
                        }
                        for (i,&key) in keys.iter().enumerate() {
                            if changed(i) {
                                ledger.put(key,Placed::new(generation*n as u64+i as u64,owners[i],true,0,Vec::new()));
                            }
                        }
                    }
                    let mut expected = Vec::with_capacity(n*16);
                    for i in 0..n {
                        let mut words = [0u32;16];
                        words[0]=1f32.to_bits(); words[5]=1f32.to_bits(); words[10]=1f32.to_bits();
                        words[3]=(i as f32*4.0).to_bits();
                        words[12]=0xff000000|(10+i as u32);
                        words[14]=keys[i] as u32; words[15]=(keys[i]>>32) as u32;
                        unsafe { std::ptr::copy_nonoverlapping(words.as_ptr(),source_ptr.cast::<u32>().add(i*16),16); }
                        let addr=va(&blases[owners[i]]);
                        words[14]=addr as u32; words[15]=(addr>>32) as u32;
                        expected.extend(words);
                    }
                    let table=cache.prepare_remap(ledger.version,reuse,
                        |buf| {
                            let mut refs=Vec::new();
                            for (key,p) in ledger.placed_blases() {
                                buf.push((key,va(&blases[p.host]))); refs.push(p.host);
                            }
                            (refs,0)
                        },
                        |named,refs| named.iter().map(|&i| blases[refs[i]].clone()).collect(),
                        |entries| {
                            let size=std::mem::size_of_val(entries) as u64;
                            let (buffer,ptr)=h.upload_buffer(size)?;
                            unsafe { std::ptr::copy_nonoverlapping(entries.as_ptr().cast::<u8>(),ptr,size as usize); }
                            let addr=va(&buffer);
                            Some((buffer,addr,size))
                        },drop,drop).expect("table allocation");
                    let bound=run.bind_no_wait(table,generation,generation-1,
                        |addr,mask| unsafe {args_ptr.cast::<u64>().write_unaligned(addr);args_ptr.add(8).cast::<u32>().write_unaligned(mask);},
                        drop,drop,drop);
                    assert!(!bound.prior_in_flight && !bound.same_sub_conflict);
                    prepare_ns+=started.elapsed().as_nanos();
                    let started=std::time::Instant::now();
                    let list=h.new_list().unwrap();
                    let l=list4(&list).unwrap();
                    unsafe {
                        l.CopyBufferRegion(&stats,0,&zeros,0,256);
                        l.ResourceBarrier(&[crate::host::transition(&stats,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                        l.SetComputeRootSignature(&root);
                        l.SetPipelineState(&pso);
                        l.SetComputeRoot32BitConstants(0,4,[n as u32,0,0,remap_groups].as_ptr().cast(),0);
                        l.SetComputeRootShaderResourceView(1,va(&source));
                        l.SetComputeRootUnorderedAccessView(3,va(&instances));
                        l.SetComputeRootUnorderedAccessView(4,va(&stats));
                        l.ExecuteIndirect(&sig,1,&args,0,None::<&ID3D12Resource>,0);
                        l.ResourceBarrier(&[crate::host::transition(&instances,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)]);
                        l.BuildRaytracingAccelerationStructure(&D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
                            DestAccelerationStructureData: va(&tlas),Inputs: inputs,
                            SourceAccelerationStructureData:0,ScratchAccelerationStructureData:va(&scratch),
                        },None);
                        l.ResourceBarrier(&[uav_barrier()]);
                        l.SetComputeRootSignature(&ray_root);
                        l.SetPipelineState(&ray_pso);
                        l.SetComputeRootShaderResourceView(0,va(&tlas));
                        l.SetComputeRootUnorderedAccessView(1,va(&output));
                        l.SetComputeRoot32BitConstants(2,2,[n as u32,rays as u32].as_ptr().cast(),0);
                        l.Dispatch(ray_groups,1,1);
                        l.ResourceBarrier(&[
                            crate::host::transition(&instances,D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,D3D12_RESOURCE_STATE_COPY_SOURCE),
                            crate::host::transition(&stats,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                            crate::host::transition(&output,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE),
                        ]);
                        l.CopyBufferRegion(&read,0,&instances,0,instance_bytes);
                        l.CopyBufferRegion(&read,instance_bytes,&stats,0,8);
                        l.CopyBufferRegion(&read,instance_bytes+8,&output,0,ray_bytes);
                        l.ResourceBarrier(&[
                            crate::host::transition(&instances,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
                            crate::host::transition(&stats,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_COPY_DEST),
                            crate::host::transition(&output,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
                        ]);
                    }
                    list.close();
                    record_ns+=started.elapsed().as_nanos();
                    let started=std::time::Instant::now();
                    h.execute(&[&list]);
                    submit_ns+=started.elapsed().as_nanos();
                    unsafe {
                        let mut ptr=std::ptr::null_mut();
                        read.Map(0,None,Some(&mut ptr)).unwrap();
                        let got=std::slice::from_raw_parts(ptr.cast::<u32>(),n*16+2+rays*3);
                        assert_eq!(&got[..n*16],expected.as_slice());
                        assert_eq!(&got[n*16..n*16+2],&[n as u32,0]);
                        let depth=|i:usize| [2.0f32,4.0][owners[i]].to_bits();
                        for i in 0..n {
                            let at=n*16+2+i*3;
                            assert_eq!(&got[at..at+3],&[1,10+i as u32,depth(i)],"instance {i} generation {generation}");
                        }
                        for i in n..rays {
                            let at=n*16+2+i*3;
                            assert_eq!(&got[at..at+3],&[0,u32::MAX,0],"miss {i}");
                        }
                        read.Unmap(0,None);
                    }
                    let started=std::time::Instant::now();
                    drop(bound);drop(list);
                    retire_ns+=started.elapsed().as_nanos();
                }
                let counters=cache.stats;
                assert_eq!(counters.snapshot_hits,if reuse {11}else{0});
                let started=std::time::Instant::now();
                drop(run);drop(cache);drop(args);
                retire_ns+=started.elapsed().as_nanos();
                println!("HWRT_RAY_CHAIN arm={arm} block={block} pos={pos} submissions=16 instances={n} rays={} hits={} snapshot_hits={} copied_bytes={} prepare_ns={prepare_ns} record_ns={record_ns} submit_ns={submit_ns} retire_ns={retire_ns} oracle=exact",rays*16,n*16,counters.snapshot_hits,counters.copied_bytes);
            }
        }
    }

