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

fn native(fi: bool, bc: bool, perm: u32) -> NativeProgram {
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
    words.extend([
        0x7E00_0000 | 6 << 17 | 1 << 9 | 0xFA,
        0xFF00_0000 | u32::from(bc) << 19 | u32::from(fi) << 18 | perm << 8 | 5,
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



#[test]
#[ignore = "actual WARP full EXEC and FI affine DPP differential"]
fn dr19_dpp_affine_exact() {
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let host=Host::new(true).expect("WARP");
    for (case,perm) in [0xE4u32,0xB1,0x4E,0x1B,0x00,0x39].into_iter().enumerate() {
        for fix in [false,true] {
            lower::TEST_DPP_AFFINE.set(fix);
            lower::TEST_DPP_QUAD_PORTABLE.set(true);
            let shader=lowered(&native(true,true,perm),32).unwrap();
            lower::TEST_DPP_QUAD_PORTABLE.set(false);
            let (root,pso)=host.compute_pipeline(&shader).unwrap();
            for mask in [u32::MAX,0x5,0xA,0x7,0] {
                let mut ud=vec![0;shader.user_data_dwords() as usize];
                for u in &shader.user_data {
                    if u.root==RootType::Constants && u.dword==2 {ud[u.index as usize]=mask;}
                }
                let got=host.dispatch(&root,&pso,&Dispatch {
                    roots:vec![(0,Root::Constants(ud))],views:&[View::RawUav(THREADS)],
                    samplers:&[],groups:[1,1,1],
                }).unwrap();
                let want:Vec<_>=(0..THREADS).map(|t|
                    if mask>>t&1==0 {OLD}else{BASE+((perm>>(2*t))&3)}
                ).collect();
                assert_eq!(got,vec![want],"case={case} fix={fix} mask={mask:x}");
            }
            println!("DR19_AFFINE_EXACT case={case} fix={fix}");
        }
    }
    lower::TEST_DPP_AFFINE.set(true);
}

#[test]
#[ignore = "physical Wave32 affine DPP exports"]
fn dr19_dpp_affine_export() {
    let dir=std::path::PathBuf::from(std::env::var_os("VICTORY_DPP_EXPORT").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    for (case,perm) in [0xE4u32,0xB1,0x4E,0x1B,0x00,0x39].into_iter().enumerate() {
        let mut n=native(true,true,perm);
        let StageIo::Cs(cs)=&mut n.io else {unreachable!()};
        cs.threads=[32,1,1];
        for mode in [0,1] {
            lower::TEST_DPP_AFFINE.set(mode==1);
            let shader=lowered(&n,32).unwrap();
            let stem=dir.join(format!("dpp-quad-{case}-{mode}"));
            std::fs::write(stem.with_extension("dxil"),&shader.dxil).unwrap();
            std::fs::write(stem.with_extension("words"),shader.user_data_dwords().to_string()).unwrap();
            println!("DR19_AFFINE_EXPORT case={case} mode={mode}");
        }
    }
    lower::TEST_DPP_AFFINE.set(true);
}
