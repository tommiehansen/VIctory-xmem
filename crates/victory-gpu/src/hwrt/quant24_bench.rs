//! Actual production BLAS batch A/B, with independent analytic ray oracle.
use super::*;
use std::cell::Cell;
use std::time::Instant;

thread_local! {
    pub(super) static FORCE_CPU: Cell<bool> = const { Cell::new(false) };
    pub(super) static FORCE_SCALAR: Cell<bool> = const { Cell::new(false) };
}

pub(super) static SIMD_JOBS: AtomicU64 = AtomicU64::new(0);

// Instrumented diagnostic only; exclude this arm from net timing comparisons.
thread_local! {
    static CPU_STAGE: std::cell::RefCell<Vec<(ID3D12Resource, Vec<u8>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}
fn verify_inputs_on() -> bool {
    std::env::var_os("VICTORY_QUANT24_VERIFY_INPUTS").is_some_and(|v| v == "1")
}
pub(super) fn capture_cpu_stage(list: &HostList, src: &ID3D12Resource, at: u64, bytes: &[u8]) {
    if !verify_inputs_on() { return; }
    let back = host().unwrap().read_back_buffer(bytes.len() as u64).unwrap();
    list.keep(&back);
    let l = list4(list).unwrap();
    unsafe { l.CopyBufferRegion(&back, 0, src, at, bytes.len() as u64); }
    CPU_STAGE.with(|v| v.borrow_mut().push((back, bytes.to_vec())));
}
fn verify_cpu_stage() {
    CPU_STAGE.with(|v| {
        for (back, expected) in v.borrow_mut().drain(..) {
            let mut data = std::ptr::null_mut();
            unsafe { back.Map(0, None, Some(&mut data)).unwrap(); }
            assert!(!data.is_null());
            let got = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), expected.len()) };
            let mismatch = got.iter().zip(&expected).position(|(a,b)| a != b);
            unsafe { back.Unmap(0,None); }
            assert_eq!(mismatch, None, "CPU fallback staging bytes differ");
            eprintln!("QUANT24_CPU_STAGE_EXACT bytes={}", expected.len());
        }
    });
}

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

fn packed(count: u32, z: u32) -> Vec<u8> {
    let mut b = vec![0u8; 32 + count as usize * 8];
    b[12..16].copy_from_slice(&2u32.to_le_bytes());
    for i in 0..3 {
        b[16+i*4..20+i*4].copy_from_slice(&1.0f32.to_le_bytes());
    }
    for i in 0..count {
        let x = 4 * (i / 3) + u32::from(i % 3 == 1);
        let y = u32::from(i % 3 == 2);
        let w = [(x << 8) | (y & 255), (z << 16) | (y >> 8)];
        let at = 32 + i as usize * 8;
        b[at..at+4].copy_from_slice(&w[0].to_le_bytes());
        b[at+4..at+8].copy_from_slice(&w[1].to_le_bytes());
    }
    b
}

fn oracle_code() -> Vec<u8> {
    let dxc = std::env::var_os("VICTORY_DXC").map(std::path::PathBuf::from).or_else(|| {
        let mut paths: Vec<_> = std::fs::read_dir(r"C:\Program Files (x86)\Windows Kits\10\bin").ok()?
            .filter_map(Result::ok).map(|p| p.path().join(r"x64\dxc.exe")).filter(|p| p.exists()).collect();
        paths.sort();
        paths.pop()
    }).expect("DXC required for actual DXR oracle");
    let temp = std::env::temp_dir().join(format!("victory-quant24-{}", std::process::id()));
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
    if std::env::var_os("VICTORY_QUANT24_SPLIT_ORACLE").is_some_and(|v| v == "1") {
        // Diagnostic only: separate TLAS completion from the ray query.
        // Keep the TLAS alive across both synchronized submissions.
        eprintln!("QUANT24_ORACLE tlas_submit");
        list.close();
        host.execute(&[&list]);
        eprintln!("QUANT24_ORACLE tlas_complete");
        assert!(unsafe { mgr.device.GetDeviceRemovedReason() }.is_ok());
        list.reset();
        let rays = host.new_list().unwrap();
        rays.keep(tlas.kept.own());
        verify_scene(mgr, &rays, tlas.gpu_va, root, pso, Some(z));
    } else {
        verify_scene(mgr, &list, tlas.gpu_va, root, pso, Some(z));
    }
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
    eprintln!("QUANT24_ORACLE ray_submit z={z:?}");
    host.execute(&[list]);
    eprintln!("QUANT24_ORACLE ray_complete z={z:?}");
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

#[test]
#[ignore = "DXR1.1 and DXC required; explicit capability marker on unavailable device"]
fn quant24_production_blas_net() {
    eprintln!("QUANT24_STAGE host_init");
    let host = host().expect("D3D12 host");
    eprintln!("QUANT24_STAGE host_ready tier={}",raytracing_tier(&host.device).0);
    if !supported(&host.device) {
        println!("QUANT24_BLAS_NOT_RUN tier={}",raytracing_tier(&host.device).0);
        assert!(std::env::var_os("VICTORY_QUANT24_REQUIRE_DXR").is_none(),"DXR required");
        return;
    }
    eprintln!("QUANT24_STAGE manager_init");
    let mgr = manager().expect("VICTORY_HW_RT=1");
    assert!(quant24_cpu::available(128,8),"AVX2+FMA required for candidate");
    assert!(!demote_on(),"benchmark requires demotion disabled");
    eprintln!("QUANT24_STAGE manager_ready");
    let code = oracle_code();
    eprintln!("QUANT24_STAGE oracle_compiled");
    let root: ID3D12RootSignature = unsafe { mgr.device.CreateRootSignature(0,&code).unwrap() };
    let pso = root_pipeline(&mgr.device,&code,&root).unwrap();
    let empty_list = host.new_list().unwrap();
    verify_scene(mgr, &empty_list, mgr.empty_tlas.gpu_va, &root, &pso, None);
    println!("QUANT24_EMPTY_TLAS_EXACT 24 rays");
    println!("QUANT24_MIN_VERTICES {}",quant24_min_vertices());
    let input: Vec<_> = VERTICES.iter().map(|&n| packed(n,8)).collect();
    let updated: Vec<_> = VERTICES.iter().map(|&n| packed(n,16)).collect();
    let blocks = if verify_inputs_on() { 1 } else if std::env::var_os("VICTORY_QUANT24_QUICK").is_some() {2} else {32};
    let selected = std::env::var("VICTORY_QUANT24_REFITS").ok().map(|s| s.parse::<usize>().unwrap());
    assert!(selected.is_none_or(|n| matches!(n, 0 | 4 | 8)));
    for refits in [0usize,4,8].into_iter().filter(|n| selected.is_none_or(|s| s == *n)) {
        let run = |gpu: bool| {
            eprintln!("QUANT24_STAGE arm gpu={gpu} refits={refits}");
            FORCE_CPU.with(|v| v.set(true));
            FORCE_SCALAR.with(|v| v.set(!gpu));
            let ids: Vec<_> = (0..N).map(|_| blas_identity(32 << 20)).collect();
            let make = |bytes: &[Vec<u8>], refs: usize| -> Vec<Planned> {
                (0..N).map(|i| {
                    let va = 0x1000000000 + ((i as u64) << 28);
                    let refit = i < refs;
                    let flags = FLAG_ALLOW_UPDATE | if refit { FLAG_PERFORM_UPDATE } else { 0 };
                    Planned { req: OwnedBuild { dest_va:va, source_va:if refit {va} else {0},
                        is_tlas:false,is_rehydrate:false,flags:flags as u32,num_descs:1,instance_descs_va:0,
                        geometries: vec![OwnedGeometry::Triangles { flags:D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE.0 as u32,
                            transform3x4:0,index_format:0,vertex_format:TITLE_QUANT24_VFMT,index_count:0,
                            vertex_count:VERTICES[i],index_buffer:0,vertex_buffer:bytes[i].as_ptr() as u64+32,vertex_stride:8 }] },
                        dest:Some(ids[i].clone()),refit:refit.then(||(ids[i].clone(),FLAG_ALLOW_UPDATE)),base_flags:FLAG_ALLOW_UPDATE }
                }).collect()
            };
            let list = host.new_list().unwrap();
            let mut bound = false;
            if refits > 0 {
                mgr.execute_blas_batch(&list,&mut bound,next_seq(),&make(&input,0));
                list.close(); host.execute(&[&list]); verify_cpu_stage(); list.reset();
            }
            let plans = make(&updated,refits);
            let before = [STATS[0].load(Ordering::Relaxed),STATS[1].load(Ordering::Relaxed),
                QUANT24_GPU[0].load(Ordering::Relaxed),NOT_DONE.load(Ordering::Relaxed),SANITY[2].load(Ordering::Relaxed)];
            let simd_before=SIMD_JOBS.load(Ordering::Relaxed);
            let begin = Instant::now();
            eprintln!("QUANT24_STAGE record_batch");
            mgr.execute_blas_batch(&list,&mut bound,next_seq(),&plans);
            eprintln!("QUANT24_STAGE batch_recorded");
            list.close();
            let prep_ns = begin.elapsed().as_nanos();
            host.execute(&[&list]);
            let total_ns = begin.elapsed().as_nanos();
            eprintln!("QUANT24_STAGE batch_executed");
            verify_cpu_stage();
            assert!(unsafe { mgr.device.GetDeviceRemovedReason() }.is_ok());
            let after = [STATS[0].load(Ordering::Relaxed),STATS[1].load(Ordering::Relaxed),
                QUANT24_GPU[0].load(Ordering::Relaxed),NOT_DONE.load(Ordering::Relaxed),SANITY[2].load(Ordering::Relaxed)];
            assert_eq!(after[0]-before[0],(N-refits) as u64);
            assert_eq!(after[1]-before[1],refits as u64);
            assert_eq!(after[2]-before[2],0,"no GPU decoder dispatch in either arm");
            assert_eq!(SIMD_JOBS.load(Ordering::Relaxed)-simd_before,if gpu {
                VERTICES.iter().filter(|&&n| n>=128).count() as u64
            } else {0},"production SIMD activation");
            assert_eq!(&after[3..],&before[3..]);
            assert_eq!(host.log_messages(),None);
            // The analytic ray oracle is outside the timing; checks every BLAS after every arm.
            eprintln!("QUANT24_STAGE oracle_begin");
            verify(mgr,&ids,&root,&pso,16);
            eprintln!("QUANT24_STAGE oracle_verified");
            list.reset();
            FORCE_CPU.with(|v| v.set(false));
            FORCE_SCALAR.with(|v| v.set(false));
            (prep_ns,total_ns)
        };
        run(false); run(true);
        for block in 0..blocks {
            for gpu in if block%2==0 {[false,true,true,false]} else {[true,false,false,true]} {
                let (prep,total) = run(gpu);
                println!("QUANT24_SIMD_BLAS_EXACT refits={refits} block={block} simd={gpu} prep_ns={prep} total_ns={total}");
            }
        }
    }
}

#[test]
#[ignore = "independent D3D12 indirect signature capability reproduction"]
fn quant24_indirect_signature_repro() {
    let host = host().expect("D3D12 host");
    let device = &host.device;
    let code = crate::host::compile(REMAP_HLSL, s!("remap"), s!("cs_5_1")).unwrap();
    let root: ID3D12RootSignature = unsafe { device.CreateRootSignature(0, &code).unwrap() };
    let _pso = root_pipeline(device, &code, &root).unwrap();
    let dispatch = D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default()
    };
    let srv = D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE_SHADER_RESOURCE_VIEW,
        Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
            ShaderResourceView: D3D12_INDIRECT_ARGUMENT_DESC_0_3 { RootParameterIndex: 2 },
        },
    };
    let constant = D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT,
        Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
            Constant: D3D12_INDIRECT_ARGUMENT_DESC_0_1 {
                RootParameterIndex: 0, DestOffsetIn32BitValues: 1, Num32BitValuesToSet: 1,
            },
        },
    };
    for (name, args, stride, with_root) in [
        ("dispatch", vec![dispatch], 12, false),
        ("constant_dispatch", vec![constant, dispatch], 16, true),
        ("srv_dispatch", vec![srv, dispatch], 20, true),
        ("production", vec![srv, constant, dispatch], REMAP_ARGS as u32, true),
        ("reordered", vec![constant, srv, dispatch], 24, true),
        ("padded", vec![srv, constant, dispatch], 32, true),
    ] {
        let desc = D3D12_COMMAND_SIGNATURE_DESC {
            ByteStride: stride, NumArgumentDescs: args.len() as u32,
            pArgumentDescs: args.as_ptr(), NodeMask: 0,
        };
        let mut signature: Option<ID3D12CommandSignature> = None;
        let result = unsafe {
            device.CreateCommandSignature(&desc, if with_root { Some(&root) } else { None }, &mut signature)
        };
        eprintln!("QUANT24_SIGNATURE {name} stride={stride} result={result:?} object={} debug={:?}",
            signature.is_some(), host.log_messages());
        // dispatch-only is the positive control; report other outcomes independently
        if name == "dispatch" { assert!(result.is_ok() && signature.is_some()); }
    }
    eprintln!("QUANT24_SIGNATURE_PROBE_COMPLETE");
}
