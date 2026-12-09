//! Pending duplicate BLAS elimination: production wave preparation and independent ray/size oracle.
use super::*;
use std::time::Instant;

const N: usize = 8;
const VERTICES: [u32; N] = [3, 768, 3072, 12288, 768, 3072, 12288, 49152];
const ORACLE: &str = r#"
#define RS "RootConstants(num32BitConstants=1,b0), SRV(t0), UAV(u0)"
cbuffer C : register(b0) { uint n; };
RaytracingAccelerationStructure scene : register(t0);
RWByteAddressBuffer output : register(u0);
[RootSignature(RS)]
[numthreads(32,1,1)]
void main(uint id : SV_DispatchThreadID) {
    if (id >= n * 3) return;
    uint instance = id / 3;
    uint which = id % 3;
    uint counts[8] = {3,768,3072,12288,768,3072,12288,49152};
    uint primitive = which == 0 ? 0 : counts[instance] / 3 - 1;
    RayDesc ray;
    ray.Origin = float3(4 * primitive + 0.25, 8 * instance + (which == 2 ? 3.0 : 0.25), 0);
    ray.Direction = float3(0,0,1);
    ray.TMin = 0;
    ray.TMax = 256;
    RayQuery<RAY_FLAG_FORCE_OPAQUE> q;
    q.TraceRayInline(scene, RAY_FLAG_NONE, 255, ray);
    while (q.Proceed()) {}
    bool hit = q.CommittedStatus() == COMMITTED_TRIANGLE_HIT;
    output.Store4(id * 16, hit ? uint4(1,q.CommittedInstanceID(),q.CommittedPrimitiveIndex(),asuint(q.CommittedRayT())) : uint4(0,0,0,0));
}
"#;


fn oracle_code() -> Vec<u8> {
    let dxc = std::env::var_os("VICTORY_DXC").map(std::path::PathBuf::from).or_else(|| {
        let mut paths: Vec<_> = std::fs::read_dir(r"C:\Program Files (x86)\Windows Kits\10\bin").ok()?
            .filter_map(Result::ok).map(|p| p.path().join(r"x64\dxc.exe")).filter(|p| p.exists()).collect();
        paths.sort();
        paths.pop()
    }).expect("DXC required for actual DXR oracle");
    let temp = std::env::temp_dir().join(format!("victory-wave-{}", std::process::id()));
    std::fs::create_dir_all(&temp).unwrap();
    let src = temp.join("oracle.hlsl");
    let dst = temp.join("oracle.dxil");
    std::fs::write(&src, ORACLE).unwrap();
    let result = std::process::Command::new(dxc).args(["-T","cs_6_6","-E","main","-O3","-Fo"])
        .arg(&dst).arg(&src).output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let code = std::fs::read(dst).unwrap();
    let _ = std::fs::remove_dir_all(temp);
    code
}

fn verify(mgr: &HwRtManager, ids: &[Arc<HostAs>], root: &ID3D12RootSignature, pso: &ID3D12PipelineState, z: u32) {
    let host = host().unwrap();
    let list = host.new_list().unwrap();
    let (instances, ptr) = host.upload_buffer((N * 64) as u64).unwrap();
    // DXR instance descriptor: row-major 3x4 matrix, 24-bit ID + 8-bit mask, flags, BLAS VA.
    for (i,id) in ids.iter().enumerate() {
        let mut words = [0u32;16];
        words[0] = 1.0f32.to_bits(); words[5] = 1.0f32.to_bits(); words[10] = 1.0f32.to_bits();
        words[7] = ((8*i) as f32).to_bits();
        words[12] = (i as u32) | 0xff000000;
        let va = id.mem().expect("BLAS exists").gpu_va;
        words[14] = va as u32; words[15] = (va >> 32) as u32;
        unsafe { std::ptr::copy_nonoverlapping(words.as_ptr().cast::<u8>(),ptr.add(i*64),64); }
        list.hold(Box::new(id.clone()));
    }
    list.keep(&instances);
    let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
        Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
        NumDescs: N as u32, DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
        Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { InstanceDescs: unsafe { instances.GetGPUVirtualAddress() } },
        ..Default::default()
    };
    let mut sizes = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
    unsafe { mgr.device5.GetRaytracingAccelerationStructurePrebuildInfo(&inputs,&mut sizes); }
    assert!(sizes.ResultDataMaxSizeInBytes > 0);
    let tlas = host_mem(&mgr.device, as_bytes(sizes.ResultDataMaxSizeInBytes), Origin::Tlas).unwrap();
    let (_,scratch) = mgr.lease(&list, sizes.ScratchDataSizeInBytes.max(256)).unwrap();
    let l = list4(&list).unwrap();
    unsafe {
        l.BuildRaytracingAccelerationStructure(&D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
            DestAccelerationStructureData:tlas.gpu_va, Inputs:inputs, SourceAccelerationStructureData:0,
            ScratchAccelerationStructureData:scratch
        },None);
        l.ResourceBarrier(&[uav_barrier()]);
    }
    verify_scene(mgr, &list, tlas.gpu_va, root, pso, Some(z));
}

// The same independent output oracle also checks the manager's empty scene.
fn verify_scene(mgr: &HwRtManager, list: &HostList, scene_va: u64,
    root: &ID3D12RootSignature, pso: &ID3D12PipelineState, z: Option<u32>) {
    let host = host().unwrap();
    let output = create_default_buffer(&mgr.device,(N*3*16) as u64,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_UNORDERED_ACCESS).unwrap();
    let back = host.read_back_buffer((N*3*16) as u64).unwrap();
    list.keep(&output); list.keep(&back);
    let l = list4(list).unwrap();
    unsafe {
        l.SetComputeRootSignature(root);
        l.SetPipelineState(pso);
        l.SetComputeRoot32BitConstant(0,N as u32,0);
        l.SetComputeRootShaderResourceView(1,scene_va);
        l.SetComputeRootUnorderedAccessView(2,output.GetGPUVirtualAddress());
        l.Dispatch(1,1,1);
        l.ResourceBarrier(&[crate::host::transition(&output,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE)]);
        l.CopyBufferRegion(&back,0,&output,0,(N*3*16) as u64);
    }
    list.close();
    host.execute(&[list]);
    assert!(unsafe { mgr.device.GetDeviceRemovedReason() }.is_ok());
    let mut data = std::ptr::null_mut();
    unsafe { back.Map(0,None,Some(&mut data)).unwrap(); }
    assert!(!data.is_null());
    let got = unsafe { std::slice::from_raw_parts(data.cast::<u32>(),N*3*4) };
    for i in 0..N {
        for q in 0..3 {
            let want = match z {
                Some(z) if q != 2 => [1,i as u32,if q==0 {0} else {VERTICES[i]/3-1},(z as f32).to_bits()],
                _ => [0,0,0,0],
            };
            assert_eq!(&got[(i*3+q)*4..(i*3+q+1)*4],&want,"instance {i}, ray {q}");
        }
    }
    unsafe { back.Unmap(0,None); }
    assert_eq!(host.log_messages(),None);
    list.reset();
}


fn verify_sizes(mgr: &HwRtManager, ids: &[Arc<HostAs>], tickets: &[(u64, Arc<Ticket>)]) {
    let host = host().unwrap();
    let list = host.new_list().unwrap();
    let size_bytes = (N*8) as u64;
    let size_buf = create_default_buffer(&mgr.device,size_bytes,D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_UNORDERED_ACCESS).unwrap();
    let back = host.read_back_buffer(size_bytes).unwrap();
    let l = list4(&list).unwrap();
    // independent single-address queries; compare actual compacted sizes, not prebuild estimates.
    for (i,id) in ids.iter().enumerate() {
        let (_, ticket) = tickets.iter().find(|(va,_)| *va == 0x1000000000 + ((i as u64)<<28)).expect("ticket for each BLAS");
        assert!(Arc::ptr_eq(&ticket.clone, id));
        assert_eq!(ticket.va, 0x1000000000 + ((i as u64)<<28));
        list.hold(Box::new(id.clone()));
        unsafe {
            l.EmitRaytracingAccelerationStructurePostbuildInfo(
                &D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC {
                    DestBuffer: size_buf.GetGPUVirtualAddress()+i as u64*8,
                    InfoType: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_COMPACTED_SIZE,
                }, &[id.mem().unwrap().gpu_va]);
        }
    }
    unsafe {
        l.ResourceBarrier(&[crate::host::transition(&size_buf,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE)]);
        l.CopyBufferRegion(&back,0,&size_buf,0,size_bytes);
    }
    list.close(); host.execute(&[&list]);
    let mut ptr = std::ptr::null_mut();
    unsafe { back.Map(0,None,Some(&mut ptr)).unwrap(); }
    assert!(!ptr.is_null());
    let expected = unsafe { std::slice::from_raw_parts(ptr.cast::<u64>(),N) };
    for (i,id) in ids.iter().enumerate() {
        let (_,ticket) = tickets.iter().find(|(va,_)| *va == 0x1000000000+((i as u64)<<28)).unwrap();
        let size = mgr.size_at(ticket.slot.0);
        assert!(size > 0 && size <= id.mem().unwrap().size);
        assert_eq!(size,expected[i],"compacted size/ticket {i}");
    }
    unsafe { back.Unmap(0,None); }
    assert_eq!(host.log_messages(),None);
    list.reset();
}


// Direct device query, deliberately independent of the production cache.
fn raw_size(mgr: &HwRtManager, flags: i32, geoms: &[D3D12_RAYTRACING_GEOMETRY_DESC]) -> [u64;3] {
    let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
        Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,
        Flags: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS(flags),
        NumDescs: geoms.len() as u32,
        DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
        Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { pGeometryDescs: geoms.as_ptr() },
    };
    let mut info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
    unsafe { mgr.device5.GetRaytracingAccelerationStructurePrebuildInfo(&inputs, &mut info); }
    [info.ResultDataMaxSizeInBytes,info.ScratchDataSizeInBytes,info.UpdateScratchDataSizeInBytes]
}

fn production_size(mgr: &HwRtManager, flags: i32, geoms: &[D3D12_RAYTRACING_GEOMETRY_DESC]) -> [u64;3] {
    let info=mgr.blas_prebuild_info(flags,geoms);
    [info.ResultDataMaxSizeInBytes,info.ScratchDataSizeInBytes,info.UpdateScratchDataSizeInBytes]
}

fn prebuild_oracle(mgr: &HwRtManager, original: &[D3D12_RAYTRACING_GEOMETRY_DESC], alternate: &[D3D12_RAYTRACING_GEOMETRY_DESC]) {
    let cache = std::env::var_os("VICTORY_HW_RT_PREBUILD_CACHE").is_some_and(|v| v=="1") as u8;
    let host = host().unwrap();
    let (boxes, _) = host.upload_buffer(4096).unwrap();
    let box_va = unsafe { boxes.GetGPUVirtualAddress() };
    let mut shapes = original.to_vec();
    shapes.extend_from_slice(alternate);
    for stride in [24,32,48] {
        shapes.push(D3D12_RAYTRACING_GEOMETRY_DESC {
            Type:D3D12_RAYTRACING_GEOMETRY_TYPE_PROCEDURAL_PRIMITIVE_AABBS,
            Flags:D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE,
            Anonymous:D3D12_RAYTRACING_GEOMETRY_DESC_0 {
                AABBs:D3D12_RAYTRACING_GEOMETRY_AABBS_DESC {
                    AABBCount: 8,
                    AABBs:D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE {StartAddress:box_va,StrideInBytes:stride},
                }
            }
        });
    }
    // Size queries inspect CPU descriptors and nullness, never geometry memory.
    let mut variants=Vec::new();
    for &g in original {
        for v in 0..4 {
            let mut other=g;
            unsafe {
                let t=&mut other.Anonymous.Triangles;
                match v {
                    0=>t.Transform3x4=box_va,
                    1=>{t.IndexBuffer=box_va;t.IndexFormat=DXGI_FORMAT_R16_UINT;t.IndexCount=3;},
                    2=>{t.IndexBuffer=box_va;t.IndexFormat=DXGI_FORMAT_R32_UINT;t.IndexCount=3;},
                    _=>t.VertexBuffer.StrideInBytes=16,
                }
            }
            variants.push(other);
        }
    }
    shapes.extend(variants);
    let flag_sets = [0,
        D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_COMPACTION.0,
        D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE.0,
        D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_BUILD.0,
        D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE.0];
    let mut checked=0;
    for flags in flag_sets {
        for g in &shapes {
            let one=std::slice::from_ref(g);
            let want=raw_size(mgr,flags,one);
            assert!(want[0]>0 && want[1]>0);
            for _ in 0..2 {
                assert_eq!(production_size(mgr,flags,one),want,"exact prebuild oracle");
                checked+=1;
            }
        }
        let two=&original[..2];
        assert_eq!(production_size(mgr,flags,two),raw_size(mgr,flags,two));
        checked+=1;
    }
    println!("DUPLICATE_BLAS_PREBUILD_ORACLE cache={cache} checked={checked}");
    // Measure real D3D12 sizing, not a mock. Hold geometry addresses constant
    // except for a valid alternate address; unique counts stress miss costs.
    let flags=flag_sets[1];
    let mut unique=Vec::with_capacity(4096);
    for i in 0..4096 {
        let mut g=original[7];
        unsafe { g.Anonymous.Triangles.VertexCount=3*(i+1); }
        unique.push(g);
    }
    let repeated:Vec<_>=(0..4096).map(|i|if i%2==0 {original[i%8]} else {alternate[i%8]}).collect();
    for (mode,descs) in [("repeat",&repeated),("unique",&unique)] {
        let expected=descs.iter().fold(0u64,|acc,g|acc.wrapping_add(raw_size(mgr,flags,std::slice::from_ref(g)).into_iter().fold(0u64,u64::wrapping_add)));
        for sample in 0..4 {
            let started=Instant::now();
            let got=descs.iter().fold(0u64,|acc,g|acc.wrapping_add(std::hint::black_box(production_size(mgr,flags,std::slice::from_ref(std::hint::black_box(g)))).into_iter().fold(0u64,u64::wrapping_add)));
            let ns=started.elapsed().as_nanos();
            assert_eq!(got,expected);
            println!("DUPLICATE_BLAS_PREBUILD_SAMPLE cache={cache} mode={mode} sample={sample} ns={ns} checksum={got}");
        }
    }
}

#[test]
#[ignore = "requires actual DXR 1.1 with the replacement HWRT manager"]
fn duplicate_blas_production_exact() {
    let host = host().expect("native D3D12 host");
    assert!(supported(&host.device), "DXR 1.1 required");
    let adapter = host.adapter_id();
    assert_eq!(u32::from_le_bytes(adapter[..4].try_into().unwrap()), 0x1002, "physical AMD required");
    println!("DUPLICATE_BLAS_DEVICE adapter={adapter:?} driver={}", host.driver());
    let mgr = manager().expect("HWRT manager");
    let code = oracle_code();
    let root: ID3D12RootSignature = unsafe { mgr.device.CreateRootSignature(0,&code).unwrap() };
    let pso = root_pipeline(&mgr.device,&code,&root).unwrap();
    let frequency = host.test_timestamp_frequency();
    assert!(frequency > 0);
    let mut stamps = None;
    unsafe { mgr.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,Count:2,NodeMask:0 },&mut stamps).unwrap(); }
    let stamps: ID3D12QueryHeap = stamps.unwrap();
    let time_back = host.read_back_buffer(16).unwrap();
    let flags = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_COMPACTION;
    let mut geometry = Vec::new();
    let mut changed = Vec::new();
    let mut uploads = Vec::new();
    let mut sizes = Vec::new();
    for &count in &VERTICES {
        let mut pair = Vec::new();
        for z in [16.0f32, 32.0] {
            let (upload, ptr) = host.upload_buffer(u64::from(count)*12).unwrap();
            for i in 0..count {
                let xyz = [(4*(i/3)+u32::from(i%3==1)) as f32,u32::from(i%3==2) as f32,z];
                unsafe { std::ptr::copy_nonoverlapping(xyz.as_ptr().cast::<u8>(),ptr.add(i as usize*12),12); }
            }
            pair.push(D3D12_RAYTRACING_GEOMETRY_DESC {
                Type:D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES,
                Flags:D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE,
                Anonymous:D3D12_RAYTRACING_GEOMETRY_DESC_0 {
                    Triangles:D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
                        Transform3x4:0,IndexFormat:DXGI_FORMAT_UNKNOWN,VertexFormat:DXGI_FORMAT_R32G32B32_FLOAT,
                        IndexCount:0,VertexCount:count,IndexBuffer:0,
                        VertexBuffer:D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE {
                            StartAddress:unsafe { upload.GetGPUVirtualAddress() },StrideInBytes:12
                        },
                    },
                },
            });
            uploads.push(upload);
        }
        let inputs = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS {
            Type:D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,Flags:flags,
            NumDescs:1,DescsLayout:D3D12_ELEMENTS_LAYOUT_ARRAY,
            Anonymous:D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { pGeometryDescs:&pair[0] },
        };
        let mut info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
        unsafe { mgr.device5.GetRaytracingAccelerationStructurePrebuildInfo(&inputs,&mut info); }
        assert!(info.ResultDataMaxSizeInBytes>0 && info.ScratchDataSizeInBytes>0);
        geometry.push(pair[0]); changed.push(pair[1]); sizes.push(info);
    }
    let enabled = coalesce_identical_blas_on();
    let cache = std::env::var_os("VICTORY_HW_RT_PREBUILD_CACHE").is_some_and(|v| v=="1") as u8;
    println!("DUPLICATE_BLAS_CACHE_MODE cache={cache}");
    let run = |repeat: usize, mutate: bool, sample: usize, warm: bool| {
        let ids: Vec<_> = sizes.iter().map(|size| {
            let bytes=as_bytes(size.ResultDataMaxSizeInBytes);
            let id=blas_identity(bytes);
            assert!(id.mem.set(host_mem(&mgr.device,bytes,Origin::Built).unwrap()).is_ok());
            id
        }).collect();
        let list=host.new_list().unwrap();
        for b in &uploads { list.keep(b); }
        let l=list4(&list).unwrap();
        let seq=next_seq();
        let mut out=BatchOut {seq,events:Vec::new(),tickets:Vec::new(),wave_size_storage:Vec::new()};
        let mut prepared=Vec::new();
        for (i,id) in ids.iter().enumerate() {
            for j in 0..repeat {
                let geom=if mutate && j%2==1 {changed[i]} else {geometry[i]};
                prepared.push(PreparedBlas {
                    dest_va:0x1000000000+((i as u64)<<28),source_va:0,
                    was_update_req:false,dest:id.clone(),refit:None,base_flags:flags.0,
                    geoms:vec![geom],topology:vec![0],patches:Vec::new(),inputs:None,
                });
            }
        }
        let before_lease=LEASED[1].load(Ordering::Relaxed);
        let before_build=STATS[0].load(Ordering::Relaxed);
        let before_save=DUPLICATE_BLAS_SAVED.load(Ordering::Relaxed);
        let not_done=NOT_DONE.load(Ordering::Relaxed);
        let started=Instant::now();
        unsafe { l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0); }
        let begin_record=Instant::now();
        mgr.flush_blas_waves(&list,&mut Vec::new(),&mut prepared,&mut out);
        let record_ns=begin_record.elapsed().as_nanos();
        unsafe {
            l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,1);
            l.ResolveQueryData(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0,2,&time_back,0);
        }
        let scratch=LEASED[1].load(Ordering::Relaxed)-before_lease;
        list.close(); host.execute(&[&list]);
        let total_ns=started.elapsed().as_nanos();
        let mut ptr=std::ptr::null_mut();
        let (begin,end,gpu_ns)=unsafe {
            time_back.Map(0,None,Some(&mut ptr)).unwrap();
            let a=ptr.cast::<u64>().read_unaligned();let b=ptr.cast::<u64>().add(1).read_unaligned();
            time_back.Unmap(0,None);
            assert!(b>a && a!=0);
            (a,b,u128::from(b-a)*1_000_000_000/u128::from(frequency))
        };
        assert!(gpu_ns > 0 && gpu_ns <= total_ns, "invalid GPU timestamp interval");
        println!("DUPLICATE_BLAS_TIMESTAMP enabled={} repeat={repeat} mutate={} sample={sample} warm={} begin={begin} end={end} frequency={frequency} gpu_ns={gpu_ns} wall_ns={total_ns}", enabled as u8, mutate as u8, warm as u8);
        let saved=DUPLICATE_BLAS_SAVED.load(Ordering::Relaxed)-before_save;
        let expected=if enabled && !mutate {(N*(repeat-1)) as u64} else {0};
        assert_eq!(saved,expected);
        assert_eq!(STATS[0].load(Ordering::Relaxed)-before_build,(N*repeat) as u64-expected);
        assert_eq!(NOT_DONE.load(Ordering::Relaxed),not_done);
        assert!(prepared.is_empty());
        assert_eq!(out.events.len(),N*repeat,"logical writes must not be dropped");
        for (j,e) in out.events.iter().enumerate() {
            let i=j/repeat;
            let Event::Set {va,placed}=e else {panic!("unexpected event")};
            assert_eq!(*va,0x1000000000+((i as u64)<<28));
            assert_eq!(placed.serial,ids[i].serial);
            assert_eq!(placed.flags,flags.0);
        }
        assert_eq!(out.tickets.len(),N);
        let z=if mutate && repeat%2==0 {32} else {16};
        verify_sizes(mgr,&ids,&out.tickets);
        verify(mgr,&ids,&root,&pso,z);
        host.execute(&[&list]);
        verify_sizes(mgr,&ids,&out.tickets);
        verify(mgr,&ids,&root,&pso,z);
        list.reset();
        assert_eq!(LEASED[1].load(Ordering::Relaxed),before_lease);
        assert_eq!(host.log_messages(),None);
        assert!(unsafe { mgr.device.GetDeviceRemovedReason() }.is_ok());
        let label = if warm { "DUPLICATE_BLAS_WARM" } else { "DUPLICATE_BLAS_EXACT" };
        println!("{label} enabled={} repeat={repeat} mutate={} sample={sample} record_ns={record_ns} gpu_ns={gpu_ns} total_ns={total_ns} scratch_bytes={scratch} saved={saved}",enabled as u8,mutate as u8);
    };
    // Equal non-coalescing GPU work before every measured sample, in both arms.
    // Keep the original measured shape order, oracle, and four sample counts.
    // Warmup workloads are independently validated but never included in timing gates.
    let mut warm_id = 0;
    for sample in 0..3 {
        for (repeat, mutate) in [(1,false),(2,false),(4,false),(8,false),(2,true)] {
            for _ in 0..4 {
                run(8,true,warm_id,true);
                warm_id += 1;
            }
            run(repeat,mutate,sample,false);
        }
    }
    prebuild_oracle(mgr, &geometry, &changed);

}

#[test]
#[ignore = "physical DXR 1.1 singleton postbuild activation and exact oracle"]
fn inline_singleton_activation() {
    let before = INLINE_SINGLETON_POSTBUILD.load(Ordering::Relaxed);
    duplicate_blas_production_exact();
    let hits = INLINE_SINGLETON_POSTBUILD.load(Ordering::Relaxed) - before;
    let active = inline_singleton_postbuild_on() && !batch_wave_sizes();
    assert_eq!(hits > 0, active, "inline postbuild path activation");
    println!("INLINE_SINGLETON_ACTIVATION active={} hits={hits}",active as u8);
}
