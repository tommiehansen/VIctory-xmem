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

fn native(fi: bool, bc: bool, swizzle: bool, guarded: bool) -> NativeProgram {
    let mov = |dst: u32, src: u32| 0x7E00_0200 | dst << 17 | src;
    let smov = |dst: u32, src: u32| 0xBE80_0300 | dst << 16 | src;
    let mut words = vec![
        smov(5, 128),
        0x3D << 26 | 0x02 << 18 | 8 << 6 | 2,
        125 << 25,
        0x340E_0082,
        0x4A0A_00FF, BASE,
        mov(6, 128 + OLD),
    ];
    if guarded { words.extend([0xBEFE_0402, 0xBF88_0002]); }
    // quad permutation [1,0,3,2], all rows and banks
    if swizzle {
        words.extend([0x36 << 26 | 0x35 << 18 | 0x80B1, 6 << 24 | 5]);
    } else {
        words.extend([
            0x7E00_0000 | 6 << 17 | 1 << 9 | 0xFA,
            0xFF00_0000 | u32::from(bc) << 19 | u32::from(fi) << 18 | 0xB1 << 8 | 5,
        ]);
    }
    if guarded { words.push(0xBEFE_04C1); }
    words.extend([
        0x38 << 26 | 0x1C << 18 | 1 << 12,
        0x80 << 24 | 2 << 16 | 6 << 8 | 7,
        0xBF81_0000,
    ]);
    NativeProgram {
        stage: HwStage::Cs,
        wave64: true,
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
    let mut cross_lane = 0;
    for (b, block) in p.blocks.iter().enumerate() {
        for (i, inst) in block.insts.iter().enumerate() {
            if matches!(&inst.fields, crate::gfx10::Fields::Valu(v) if v.dpp.is_some())
                || inst.name() == "ds_swizzle_b32"
            {
                cross_lane += 1;
                assert!(st.guards[b][i].is_none(), "fixture must be structurised as host branch");
            }
        }
    }
    assert_eq!(cross_lane,1);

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
#[ignore = "Wave64 native/physical32 split translation differential"]
fn dr19_dpp_wave64_differential() {
    // The correction is guest-Wave32 only. Both native and split wave64
    // must continue to produce exactly their original DXIL.
    for host_wave in [64,32] {
        for (fi,bc,swizzle) in [(false,false,false),(false,true,false),(true,false,false),(true,true,false),(false,true,true)] {
            let guarded=host_wave==32 || fi;
            let n=native(fi,bc,swizzle,guarded);
            lower::TEST_DPP_EXEC_FIX.set(false);
            let old=lowered(&n,host_wave).unwrap();
            lower::TEST_DPP_EXEC_FIX.set(true);
            let new=lowered(&n,host_wave).unwrap();
            assert_eq!(old.dxil,new.dxil,"host_wave={host_wave} fi={fi} bc={bc} swizzle={swizzle}");
            assert_eq!(old.user_data_dwords(),new.user_data_dwords());
            println!("DR19_WAVE64_UNCHANGED host={host_wave} fi={fi} bc={bc} swizzle={swizzle}");
        }
    }
}

#[test]
#[ignore = "portable native-Wave64 four-lane subgroup baseline"]
fn dr19_dpp_wave64_portable_baseline() {
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let host=Host::new(true).expect("WARP");
    for fix in [false,true] {
    let mut failures=0;
    for (fi,bc,swizzle) in [(false,false,false),(false,true,false),(false,true,true)] {
        lower::TEST_DPP_EXEC_FIX.set(fix);
        lower::TEST_DPP_QUAD_PORTABLE.set(true);
        lower::TEST_DPP_SOURCE_BIT_HITS.set(0);
        let shader=lowered(&native(fi,bc,swizzle,true),64).unwrap();
        assert_eq!(lower::TEST_DPP_SOURCE_BIT_HITS.get(),u32::from(fix),"portable activation bc={bc} swizzle={swizzle}");
        lower::TEST_DPP_QUAD_PORTABLE.set(false);
        lower::TEST_DPP_EXEC_FIX.set(true);
        let (root,pso)=host.compute_pipeline(&shader).unwrap();
        for mask in [u32::MAX,0,0x5,0xa,0x7] {
            let constants=[0,0,mask,mask];
            let mut ud=vec![0;shader.user_data_dwords() as usize];
            for u in &shader.user_data {
                if u.root==RootType::Constants {ud[u.index as usize]=constants[u.dword as usize];}
            }
            let out=host.dispatch(&root,&pso,&Dispatch {
                roots:vec![(0,Root::Constants(ud))],views:&[View::RawUav(THREADS)],
                samplers:&[],groups:[1,1,1],
            }).unwrap();
            let want:Vec<_>=(0..THREADS).map(|t| {
                let src=t^1;
                if mask>>t&1==0 {OLD}
                else if fi || mask>>src&1!=0 {BASE+src}
                else if bc || swizzle {0}
                else {OLD}
            }).collect();
            if mask==u32::MAX || mask==0 {
                assert_eq!(out,vec![want],"Wave64 portable control");
            } else if out != vec![want.clone()] {
                failures+=1;
                println!("DR19_WAVE64_MISMATCH fi={fi} bc={bc} swizzle={swizzle} mask={mask:x} actual={out:?} expected={want:?}");
            }
        }
    }
    assert_eq!(failures,if fix {0}else{9},"portable Wave64 subgroup mismatches fix={fix}");
    println!("DR19_WAVE64_MODE fix={fix} mismatches={failures}");
    }
}

#[test]
#[ignore = "native physical Wave64 branch and swizzle compile exports"]
fn dr19_dpp_wave64_export() {
    let dir=std::path::PathBuf::from(std::env::var_os("VICTORY_DPP_EXPORT").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    for (case,(fi,bc,swizzle)) in [(false,false,false),(false,true,false),(false,true,true),(true,false,false)].into_iter().enumerate() {
        let mut n=native(fi,bc,swizzle,true);
        let StageIo::Cs(cs)=&mut n.io else {unreachable!()};
        cs.threads=[64,1,1];
        for mode in [0,1] {
            lower::TEST_DPP_EXEC_FIX.set(mode==1);
            lower::TEST_DPP_SOURCE_BIT_HITS.set(0);
            super::bitcode::TEST_QUAD_IF_CONVERSION_HITS.set(0);
            let shader=lowered(&n,64).unwrap();
            let converted=super::bitcode::TEST_QUAD_IF_CONVERSION_HITS.get();
            assert_eq!(converted,u32::from(mode==1 && case<3),"native quad if conversion");
            let hits=lower::TEST_DPP_SOURCE_BIT_HITS.get();
            println!("DR21_DPP_SOURCE_BIT case={case} mode={mode} hits={hits}");
            assert_eq!(hits, u32::from(mode==1 && case<3), "physical Wave64 activation");
            let stem=dir.join(format!("dpp-quad-{case}-{mode}"));
            std::fs::write(stem.with_extension("dxil"),&shader.dxil).unwrap();
            std::fs::write(stem.with_extension("words"),shader.user_data_dwords().to_string()).unwrap();
            println!("DR19_WAVE64_EXPORT case={case} mode={mode}");
        }
    }
    lower::TEST_DPP_EXEC_FIX.set(true);
}
