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


struct GuestVertices {
    ptr: *mut u8,
    layout: std::alloc::Layout,
}
impl GuestVertices {
    fn new(count: u32,z:f32) -> Self {
        let bytes=(count as usize*12).max(16).next_multiple_of(65536);
        let layout=std::alloc::Layout::from_size_align(bytes,65536).unwrap();
        let ptr=unsafe {std::alloc::alloc_zeroed(layout)};
        assert!(!ptr.is_null());
        for i in 0..count {
            let xyz=[(4*(i/3)+u32::from(i%3==1)) as f32,u32::from(i%3==2) as f32,z];
            unsafe {std::ptr::copy_nonoverlapping(xyz.as_ptr().cast::<u8>(),ptr.add(i as usize*12),12);}
        }
        crate::shadow::register(ptr as usize,ptr as u64,bytes as u64);
        Self {ptr,layout}
    }
    fn va(&self)->u64 {self.ptr as u64}
}
impl Drop for GuestVertices {
    fn drop(&mut self) {
        crate::shadow::unregister(self.ptr as usize,self.va());
        unsafe {std::alloc::dealloc(self.ptr,self.layout);}
    }
}

#[test]
#[ignore = "physical AMD DXR 1.1 and DXC required"]
fn integrated_blas_production_exact() {
    let host=host().expect("native D3D12 host");
    assert!(supported(&host.device));
    let adapter=host.adapter_id();
    assert_eq!(u32::from_le_bytes(adapter[..4].try_into().unwrap()),0x1002);
    println!("INTEGRATED_BLAS_DEVICE adapter={adapter:?} driver={}",host.driver());
    let mgr=manager().expect("HWRT manager");
    assert!(!demote_on() && !reuse_on() && !named_on());
    let code=oracle_code();
    let root:ID3D12RootSignature=unsafe {mgr.device.CreateRootSignature(0,&code).unwrap()};
    let pso=root_pipeline(&mgr.device,&code,&root).unwrap();
    let frequency=host.test_timestamp_frequency();
    assert!(frequency>0);
    let mut stamps=None;
    unsafe {mgr.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {Type:D3D12_QUERY_HEAP_TYPE_TIMESTAMP,Count:2,NodeMask:0},&mut stamps).unwrap();}
    let stamps:ID3D12QueryHeap=stamps.unwrap();
    let time_back=host.read_back_buffer(16).unwrap();
    let inputs:Vec<_>=VERTICES.iter().map(|&n|GuestVertices::new(n,16.0)).collect();
    let changed:Vec<_>=VERTICES.iter().map(|&n|GuestVertices::new(n,32.0)).collect();
    let warm=host.new_list().unwrap();
    for x in inputs.iter().chain(&changed) {
        let sh=crate::shadow::find(x.va(),x.layout.size() as u64).expect("registered shadow");
        sh.refresh(&warm,x.va(),x.layout.size() as u64);
        warm.keep(&sh.buffer);
    }
    warm.close();host.execute(&[&warm]);warm.reset();
    let geo=reuse_vertex_copy_on();
    let build=coalesce_identical_blas_on();
    let flags=FLAG_ALLOW_COMPACT;
    let run=|repeat:usize,mutate:bool,sample:usize| {
        let ids:Vec<_>=(0..N).map(|_|blas_identity(32<<20)).collect();
        let mut plans=Vec::new();
        for (i,id) in ids.iter().enumerate() {
            for j in 0..repeat {
                let x=if mutate&&j%2==1 {&changed[i]} else {&inputs[i]};
                plans.push(Planned {
                    req:OwnedBuild {dest_va:0x1000000000+((i as u64)<<28),source_va:0,is_tlas:false,is_rehydrate:false,
                        flags:flags as u32,num_descs:1,instance_descs_va:0,
                        geometries:vec![OwnedGeometry::Triangles {flags:D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE.0 as u32,
                            transform3x4:0,index_format:0,vertex_format:DXGI_FORMAT_R32G32B32_FLOAT.0 as u32,index_count:0,
                            vertex_count:VERTICES[i],index_buffer:0,vertex_buffer:x.va(),vertex_stride:12}]},
                    dest:Some(id.clone()),refit:None,base_flags:flags,
                });
            }
        }
        let list=host.new_list().unwrap();
        let l=list4(&list).unwrap();
        let mut bound=false;
        let old_copy=VERTEX_COPY_SAVED.load(Ordering::Relaxed);
        let old_build=DUPLICATE_BLAS_SAVED.load(Ordering::Relaxed);
        let old_dispatch=SANITY[1].load(Ordering::Relaxed);
        let old_physical=STATS[0].load(Ordering::Relaxed);
        let old_loss=[NOT_DONE.load(Ordering::Relaxed),SANITY[2].load(Ordering::Relaxed)];
        let old_lease=LEASED[1].load(Ordering::Relaxed);
        let started=Instant::now();
        unsafe {l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0);}
        let record=Instant::now();
        mgr.execute_blas_batch(&list,&mut bound,next_seq(),&plans);
        let record_ns=record.elapsed().as_nanos();
        unsafe {
            l.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,1);
            l.ResolveQueryData(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0,2,&time_back,0);
        }
        let scratch=LEASED[1].load(Ordering::Relaxed)-old_lease;
        list.close();host.execute(&[&list]);
        let total_ns=started.elapsed().as_nanos();
        let mut ptr=std::ptr::null_mut();
        let gpu_ns=unsafe {
            time_back.Map(0,None,Some(&mut ptr)).unwrap();
            let a=ptr.cast::<u64>().read_unaligned();let b=ptr.cast::<u64>().add(1).read_unaligned();
            time_back.Unmap(0,None);
            assert!(b>a && a!=0);
            u128::from(b-a)*1_000_000_000/u128::from(frequency)
        };
        let copies=VERTEX_COPY_SAVED.load(Ordering::Relaxed)-old_copy;
        let builds=DUPLICATE_BLAS_SAVED.load(Ordering::Relaxed)-old_build;
        let possible=if mutate {0} else {(N*(repeat-1)) as u64};
        assert_eq!(copies,if geo {possible}else{0},"actual sanitizer reuse activation");
        assert_eq!(builds,if geo&&build {possible}else{0},"actual build coalescing activation");
        assert_eq!(SANITY[1].load(Ordering::Relaxed)-old_dispatch,(N*repeat) as u64-copies);
        assert_eq!(STATS[0].load(Ordering::Relaxed)-old_physical,(N*repeat) as u64-builds);
        assert_eq!([NOT_DONE.load(Ordering::Relaxed),SANITY[2].load(Ordering::Relaxed)],old_loss);
        assert!(bound);
        let z=if mutate&&repeat%2==0{32}else{16};
        verify(mgr,&ids,&root,&pso,z);
        host.execute(&[&list]);
        verify(mgr,&ids,&root,&pso,z);
        list.reset();
        assert_eq!(LEASED[1].load(Ordering::Relaxed),old_lease);
        assert_eq!(host.log_messages(),None);
        assert!(unsafe {mgr.device.GetDeviceRemovedReason()}.is_ok());
        println!("INTEGRATED_BLAS_EXACT geo={} build={} repeat={repeat} mutate={} sample={sample} record_ns={record_ns} gpu_ns={gpu_ns} total_ns={total_ns} scratch_bytes={scratch} copies={copies} builds={builds}",geo as u8,build as u8,mutate as u8);
    };
    for sample in 0..4 {
        for repeat in [1,2,4,8] {run(repeat,false,sample);}
        run(2,true,sample);
    }
}
