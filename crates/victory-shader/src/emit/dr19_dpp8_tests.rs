//! Four-lane DPP16 and swizzle EXEC oracle; no cross-quad reads.

use super::host::{Dispatch, Host, Root, View};
use super::{HostShader, lower, validator};
use crate::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};
use crate::{ShaderError, io, ir, resource, structure};

const THREADS: u32 = 4;
const OLD: u32 = 42;
const BASE: u32 = 0x1234_0000;

fn native(fi: bool, branched: bool) -> NativeProgram {
    let mov = |dst: u32, src: u32| 0x7E00_0200 | dst << 17 | src;
    let smov = |dst: u32, src: u32| 0xBE80_0300 | dst << 16 | src;
    let mut words = vec![
        smov(5, 128),
        0x3D << 26 | 0x02 << 18 | 8 << 6 | 2,
        125 << 25,
        0x340E_0082,
        0x4A0A_00FF, BASE,
        mov(6, 128 + OLD),
        smov(126, 2),
    ];
    if branched { words.push(0xBF88_0002); }
    // DPP8 permutation stays inside each four-lane subgroup of the octet.
    let sel = [1u32,0,3,2,5,4,7,6].into_iter().enumerate()
        .fold(0u32, |bits,(i,p)| bits | (p << (3*i)));
    words.extend([
        0x7E00_0000 | 6 << 17 | 1 << 9 | if fi { 0xEA } else { 0xE9 },
        (sel << 8) | 5,
    ]);
    words.extend([
        smov(126, 193),
        0x38 << 26 | 0x1C << 18 | 1 << 12,
        0x80 << 24 | 2 << 16 | 6 << 8 | 7,
        0xBF81_0000,
    ]);
    NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 8,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1,
            threads: [THREADS, 1, 1],
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    }
}

fn lowered(native: &NativeProgram, host_wave: u32) -> Result<HostShader, ShaderError> {
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir");
    let st = structure::structure(&p).expect("structure");
    let dpp8 = p.blocks.iter().flat_map(|b| &b.insts).filter(|inst|
        matches!(&inst.fields, crate::gfx10::Fields::Valu(v)
            if matches!(v.dpp, Some(crate::gfx10::Dpp::Lanes { .. })))).count();
    assert_eq!(dpp8,1,"fixture must decode exactly one DPP8 instruction");

    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resources");
    let io = io::raise(&p, native).expect("io");
    let was = lower::TEST_HOST_WAVE.replace(Some(host_wave));
    let result = lower::lower(&lower::Parts {
        native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    });
    lower::TEST_HOST_WAVE.set(was);
    let result = result?;
    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: result.dxil,
        user_data: result.user_data,
        samplers: result.samplers,
        static_samplers: Vec::new(),
        root_cbvs: result.root_cbvs,
        root_srvs: result.root_srvs,
        root_uavs: result.root_uavs,
        root_indexed_views: res.root_indexed_views,
        half_views: result.half_views.clone(),
    };
    match validator::Validator::load(validator::Validator::default_path().as_deref()) {
        Ok(mut v) => {
            let mut copy = shader.dxil.clone();
            v.validate(&mut copy).expect("DXIL validation");
            assert_eq!(copy[4..20], shader.dxil[4..20], "container hash");
        }
        Err(e) => eprintln!("DXIL validator unavailable: {e}"),
    }
    Ok(shader)
}


// A single four-thread group avoids the invalid cross-row WARP assumption.
// Remove only the test container's WaveSize metadata, not the lowering proof.
#[test]
#[ignore = "actual WARP quad EXEC baseline reproducer"]
fn dr19_dpp8_quad_exec_baseline() {
    let _one = super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let host = Host::new(true).expect("WARP");
    let mut options = windows::Win32::Graphics::Direct3D12::D3D12_FEATURE_DATA_D3D12_OPTIONS1::default();
    unsafe {
        host.device.CheckFeatureSupport(
            windows::Win32::Graphics::Direct3D12::D3D12_FEATURE_D3D12_OPTIONS1,
            (&raw mut options).cast(), size_of_val(&options) as u32,
        ).expect("wave capabilities");
    }
    assert!(options.WaveOps.as_bool() && options.WaveLaneCountMin >= 4);
    for fix in [false,true] {
    lower::TEST_DPP_EXEC_FIX.set(fix);
    let mut mismatches = 0;
    for (fi,branched) in [(false,false),(true,false),(false,true)] {
        let old = lower::TEST_DPP_QUAD_PORTABLE.replace(true);
        let shader = lowered(&native(fi,branched),32);
        lower::TEST_DPP_QUAD_PORTABLE.set(old);
        let shader = shader.expect("lower quad");
        let (root,pso) = host.compute_pipeline(&shader).expect("quad pipeline");
        for mask in [u32::MAX, 0x5, 0xA, 0x7, 0] {
            let constants = [0,0,mask,0];
            let mut ud = vec![0; shader.user_data_dwords() as usize];
            for u in &shader.user_data {
                if u.root == RootType::Constants { ud[u.index as usize] = constants[u.dword as usize]; }
            }
            let out = host.dispatch(&root,&pso,&Dispatch {
                roots: vec![(0,Root::Constants(ud))], views: &[View::RawUav(THREADS)],
                samplers: &[], groups: [1,1,1],
            }).expect("dispatch quad");
            let want: Vec<u32> = (0..THREADS).map(|t| {
                let src = t ^ 1;
                if mask >> t & 1 == 0 { OLD }
                else if fi || mask >> src & 1 != 0 { BASE + src }
                else { 0 }
            }).collect();
            // The nondivergent full-EXEC and no-write controls must work
            // before a divergent mismatch can count as a baseline failure.
            if mask == u32::MAX || mask == 0 {
                assert_eq!(out,vec![want],"quad control fi={fi} branched={branched} mask={mask:x}");
            } else if out != vec![want.clone()] {
                mismatches += 1;
                println!("DR19_DPP8_EXEC_MISMATCH fi={fi} branched={branched} mask={mask:x} actual={out:?} expected={want:?}");
            } else {
                println!("DR19_DPP8_EXEC_EXACT fi={fi} branched={branched} mask={mask:x}");
            }
        }
    }
    assert_eq!(mismatches,if fix {0}else{6},"DPP8 EXEC discrepancies fix={fix}");
    println!("DR19_DPP8_MODE fix={fix} mismatches={mismatches}");
    }
    lower::TEST_DPP_EXEC_FIX.set(true);
}

#[test]
#[ignore = "export physical Wave32 DPP8 pairs"]
fn dr19_dpp8_aco_export() {
    let dir = std::path::PathBuf::from(std::env::var_os("VICTORY_DPP_EXPORT").expect("export path"));
    std::fs::create_dir_all(&dir).unwrap();
    for (case,(fi,branched)) in [(false,false),(true,false),(false,true)].into_iter().enumerate() {
        let mut n=native(fi,branched);
        let StageIo::Cs(cs)=&mut n.io else { unreachable!() };
        cs.threads=[32,1,1];
        for mode in [0,1] {
            lower::TEST_DPP_EXEC_FIX.set(mode==1);
            let shader=lowered(&n,32).unwrap();
            let stem=dir.join(format!("dpp-quad-{}-{mode}",case+3));
            std::fs::write(stem.with_extension("dxil"),&shader.dxil).unwrap();
            std::fs::write(stem.with_extension("words"),shader.user_data_dwords().to_string()).unwrap();
            println!("DR19_DPP8_EXPORT case={case} mode={mode}");
        }
    }
    lower::TEST_DPP_EXEC_FIX.set(true);
}
