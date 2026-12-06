//! Byte and half loads through a root SRV, including a half at byte 3.

use super::host::{Dispatch, Host, Root, View};
use super::{HostShader, lower, validator};
use crate::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};
use crate::{io, ir, resource, structure};

/// Each lane reads at its lane number. The result is written to its own
/// dword in a raw UAV. The root SRV supplies bytes with both signs.
fn shader(op: u32, wave64: bool) -> HostShader {
    let words = [
        0xBE85_0380, // s_mov_b32 s5, 0: the output table at s4
        0xF408_0202,
        0xFA00_0000, // s_load_dwordx4 s[8:11], s[4:5], 0
        0x3404_0082, // v_lshlrev_b32 v2, 2, v0: output byte
        0xDC00_8000 | op << 18,
        0x0106_0000, // global_load_* v1, v0, s[6:7]
        0xBF8C_0070, // s_waitcnt vmcnt(0) lgkmcnt(0)
        0xE070_1000,
        0x8002_0102, // buffer_store_dword v1, v2, s[8:11], 0 offen
        0xBF81_0000, // s_endpgm
    ];
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64,
        vgprs: 3,
        layout: vec![
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
            RootParam {
                root: RootType::Descriptor,
                table_offset_dwords: 0,
                sgprs: 2,
                base_register: 0,
                user_data: 6,
                slot: 2,
            },
        ],
        used: vec![
            UsedResource {
                kind: ResourceType::Uav,
                root: RootType::Table,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 0,
                dwords: 4,
                user_data: 4,
                slot: 1,
            },
            UsedResource {
                kind: ResourceType::Srv,
                root: RootType::Descriptor,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 1,
                dwords: 4,
                user_data: 6,
                slot: 2,
            },
        ],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 8 << 1,
            threads: [if wave64 { 64 } else { 32 }, 1, 1],
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("IR");
    let st = structure::structure(&p).expect("structure");
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resources");
    let io = io::raise(&p, &native).expect("IO");
    let l = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .expect("lower");
    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: l.dxil,
        user_data: l.user_data,
        samplers: l.samplers,
        static_samplers: Vec::new(),
        root_cbvs: l.root_cbvs,
        root_srvs: l.root_srvs,
        root_uavs: l.root_uavs,
        root_indexed_views: res.root_indexed_views,
        half_views: l.half_views,
    };
    // The root SRV in slot 2, and at most the slot-stride table beside it
    // (`SLOT_STRIDES`: the runtime stride a raw view's dword 1 is read from
    // since shortcut 3 went behind VICTORY_ASSUME_DESCRIPTOR_STRIDE); never
    // a title-memory lookup.
    assert!(
        shader.root_srvs.contains(&2)
            && shader
                .root_srvs
                .iter()
                .all(|&s| s == 2 || s == super::shader::SLOT_STRIDES),
        "exercise the root SRV, not a title-memory lookup: {:?}",
        shader.root_srvs
    );
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        v.validate(&mut shader.dxil.clone())
            .expect("DXIL validation");
    }
    shader
}

#[test]
fn global_subdword_loads_read_all_bytes_and_extend_the_sign() {
    let _one = super::valu_tests::ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    // Distinct bytes, including negative signed bytes and halves. Enough
    // padding for the last lane's second byte in either wave size.
    let bytes: Vec<u8> = (0..128).map(|i| (i * 37 + 131) as u8).collect();
    let data: Vec<u32> = bytes
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    let mut ran = 0;
    for (label, warp) in [("hardware", false), ("warp", true)] {
        let Ok(host) = Host::new(warp) else { continue };
        // DXVK can answer a WARP request with a hardware adapter. Record
        // the actual device rather than calling that software validation.
        println!("{label} request uses {:?}", host.adapter_name());
        for wave64 in [false, true] {
            let lanes = if wave64 { 64 } else { 32 };
            for (op, width, signed) in
                [(8, 8, false), (9, 8, true), (10, 16, false), (11, 16, true)]
            {
                let shader = shader(op, wave64);
                let (root, pso) = host.compute_pipeline(&shader).expect("pipeline");
                let ud = vec![0u32; shader.user_data_dwords() as usize];
                let out = host
                    .dispatch(
                        &root,
                        &pso,
                        &Dispatch {
                            roots: vec![
                                (0, Root::Constants(ud)),
                                (
                                    1,
                                    Root::View {
                                        srv: true,
                                        data: data.clone(),
                                    },
                                ),
                            ],
                            views: &[View::RawUav(lanes)],
                            samplers: &[],
                            groups: [1, 1, 1],
                        },
                    )
                    .expect("dispatch");
                let want: Vec<u32> = (0..lanes as usize)
                    .map(|i| match (width, signed) {
                        (8, false) => u32::from(bytes[i]),
                        (8, true) => (bytes[i] as i8 as i32) as u32,
                        (16, false) => u32::from(u16::from_le_bytes([bytes[i], bytes[i + 1]])),
                        (16, true) => {
                            i32::from(i16::from_le_bytes([bytes[i], bytes[i + 1]])) as u32
                        }
                        _ => unreachable!(),
                    })
                    .collect();
                assert_eq!(
                    out[0], want,
                    "{label}, wave64={wave64}, width={width}, signed={signed}"
                );
                println!(
                    "{label}: wave64={wave64}, width={width}, signed={signed}: {lanes} lanes passed"
                );
                ran += 1;
            }
        }
    }
    assert!(
        ran >= 8,
        "neither hardware nor WARP exercised all load forms"
    );
}


/// Exercise production guest-directory lowering with actual GPU-visible page
/// mappings and an independent CPU byte oracle. Every loaded word is observable.
#[test]
fn wide_smem_guest_directory_semantic_exact() {
    use super::shader::{MEMORY_FAULTS, MEMORY_PAGES, MEMORY_READ_ONLY, SLOT_FAULTS, SLOT_MEMORY, SLOT_STRIDES, USER_MEMORY_BASE};
    use super::{TEST_CLUSTER_GUEST_LOADS, TEST_UNIFORM_GUEST_LOADS};
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let physical=std::env::var("VICTORY_FIRSTLANE_PHYSICAL").as_deref()==Ok("1");
    let host=Host::new(!physical).expect("requested adapter with SM 6.6");
    if physical {assert!(host.translation_caps().is_some_and(|(_,amd)|amd),"physical RDNA required");}
    println!("SMEM_SEMANTIC_ADAPTER {:?}",host.adapter_name());
    // Copy slots 2 and 3 use different patterns and different base offsets.
    let page=0x40000usize;
    let a:Vec<u32>=(0..16388u32).map(|i|0xa1000000 ^ i.wrapping_mul(37)).collect();
    let b:Vec<u32>=(0..16392u32).map(|i|0xb2000000 ^ i.wrapping_mul(73)).collect();
    let zero=vec![0u32;16384];
    let mut directory=vec![0u32;MEMORY_PAGES as usize*2];
    directory[page*2]=1 | MEMORY_READ_ONLY;
    directory[page*2+1]=16;
    directory[(page+1)*2]=2;
    directory[(page+1)*2+1]=32;
    let cases=[
        ("aligned8",0x1000u32,8u32,0u32),
        ("aligned16",0x1000,16,0),
        ("last8",65504,8,0),
        ("cross8",65520,8,0),
        ("cross16",65504,16,0),
        ("missing16",0x20000,16,0),
        ("cross_missing8",0x1fff0,8,0),
        ("shift_uniform",0x1000,1,1),
        ("shift_firstlane",0x1000,1,2),
    ];
    let export=std::env::var_os("VICTORY_SMEM_EXPORT_ONLY").map(std::path::PathBuf::from);
    if let Some(dir)=&export {std::fs::create_dir_all(dir).unwrap();}
    let first_only=std::env::var("VICTORY_FIRSTLANE_ONLY").as_deref()==Ok("1");
    let mut completed=0;
    let mut guest_failures=0;
    for (name,addr,count,shift) in cases {
        if first_only && shift!=2 {continue;}
        if export.is_some() && shift==2 {continue;}
        let mut firstlane_outputs=Vec::new();
        let mut words=vec![
            0xBE85_0380u32,0xF408_0202,0xFA00_0000, // UAV at s[8:11]
            0x8F06_9003, // s6=s3<<16, dynamic page-aligned base
            0x8006_FF06,addr,0xBE87_0384, // add low offset, high=4
        ];
        if shift==1 { words.push(0x8F02_8400); } // s2=s0<<4
        if shift==2 { words.extend([0x7E04_0500,0x8F02_8402]); } // first lane
        let op=match count {1=>0xF400_0303,8=>0xF40C_0303,16=>0xF410_0303,_=>unreachable!()};
        words.extend([op,if shift==0 {0xFA00_0000}else{0x0400_0000}]);
        words.push(0xBF8C_0070);
        words.push(0x3404_0082); // v2=lane*4
        for word in 0..count {
            words.extend([0x7E02_0200 | (12+word),0xE070_1000 | (word*128),0x8002_0102]);
        }
        // Separate sentinel proves output descriptor/store execution even on a fault.
        words.extend([0x7E02_02FF,0x1234_5678,0xE070_1000|(count*128),0x8002_0102]);
        words.push(0xBF81_0000);
        let native=NativeProgram{
            stage:HwStage::Cs,wave64:false,vgprs:16,
            layout:vec![
                RootParam{root:RootType::Constants,table_offset_dwords:0,sgprs:4,base_register:0,user_data:0,slot:0},
                RootParam{root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:4,slot:1},
            ],
            used:vec![UsedResource{kind:ResourceType::Uav,root:RootType::Table,table_offset_dwords:0,lower_bound:0,stride:0,dwords:4,user_data:4,slot:1}],
            io:StageIo::Cs(ComputeIo{rsrc2:5<<1,threads:[32,1,1]}),
            code:words.iter().flat_map(|w|w.to_le_bytes()).collect(),
        };
        let p=ir::build(&native.code,false,16).expect("IR");
        let st=structure::structure(&p).expect("structure");
        let io=io::raise(&p,&native).expect("IO");
        let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
        assert_eq!(res.scalar.iter().filter(|(_,a)|a.param==resource::MEMORY).count(),1,"{name}: guest load must be tracked");
        let mut handles=Vec::new();
        let mut binaries=Vec::new();
        let effective=addr+if shift==1{48}else{0};
        let mut expected=Vec::new();
        let mut faults=vec![0u32;MEMORY_FAULTS as usize];
        for i in 0..count {
            let at=effective+4*i;
            let within=(at&65535) as usize/4;
            let pg=page+(at>>16) as usize;
            let value=match pg-page {
                0=>a[within+4],
                1=>b[within+8],
                _=>{faults[pg%(MEMORY_FAULTS as usize-1)+1]=pg as u32;0}
            };
            expected.extend(std::iter::repeat_n(value,32));
        }
        expected.extend(std::iter::repeat_n(0x1234_5678,32));
        for enabled in [false,true] {
            TEST_UNIFORM_GUEST_LOADS.set(Some(enabled && shift!=0));
            TEST_CLUSTER_GUEST_LOADS.set(Some(enabled && shift==0));
            let l=lower::lower(&lower::Parts{native:&native,p:&p,st:&st,res:&res,io:&io,inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0});
            TEST_UNIFORM_GUEST_LOADS.set(None);
            TEST_CLUSTER_GUEST_LOADS.set(None);
            let l=l.expect("lower");
            println!("SMEM_WAVE_METADATA case={name} enabled={enabled} wave_size={:?}",l.wave_size);
            handles.push(l.nonuniform_handles);
            binaries.push(l.dxil.clone());
            let shader=HostShader{
                stage:HwStage::Cs,dxil:l.dxil,user_data:l.user_data,samplers:l.samplers,
                static_samplers:vec![],root_cbvs:l.root_cbvs,root_srvs:l.root_srvs,
                root_uavs:l.root_uavs,root_indexed_views:res.root_indexed_views.clone(),half_views:l.half_views,
            };
            if let Some(dir)=&export {
                let arm=u32::from(enabled);
                std::fs::write(dir.join(format!("{name}-{arm}.dxil")),&shader.dxil).unwrap();
                std::fs::write(dir.join(format!("{name}-{arm}.words")),shader.user_data_dwords().max(1).to_string()).unwrap();
                println!("SMEM_EXPORT case={name} arm={arm} nonuniform={} words={}",handles.last().unwrap(),shader.user_data_dwords());
                completed+=1;
                continue;
            }
            assert!(shader.root_srvs.contains(&SLOT_MEMORY));
            assert!(shader.root_uavs.contains(&SLOT_FAULTS));
            let mut ud=vec![0;shader.user_data_dwords().max(1) as usize];
            for u in &shader.user_data {
                ud[u.index as usize]=match u.root {
                    RootType::Other(k) if k==USER_MEMORY_BASE=>1,
                    RootType::Constants if u.slot==0 && u.dword==0=>3,
                    RootType::Table=>0,
                    RootType::Constants=>0,
                    _=>panic!("unexpected user binding: {u:?}"),
                };
            }
            let mut roots=vec![(0,Root::Constants(ud))];
            let mut slots:Vec<_>=shader.root_srvs.iter().map(|&s|(s,1)).chain(shader.root_uavs.iter().map(|&s|(s,2))).collect();
            slots.sort_unstable();
            assert!(shader.root_cbvs.is_empty());
            for (i,(s,k)) in slots.into_iter().enumerate() {
                let arg=match (s,k) {
                    (SLOT_MEMORY,1)=>Root::View{srv:true,data:directory.clone()},
                    (SLOT_FAULTS,2)=>Root::RawUav(MEMORY_FAULTS),
                    (SLOT_STRIDES,1)=>{let mut strides=vec![0u32;4];strides[0]=4;Root::View{srv:true,data:strides}},
                    _=>panic!("unexpected root {s}/{k}"),
                };
                roots.push((i as u32+1,arg));
            }
            println!("SMEM_BINDINGS case={name} enabled={enabled} user={:?} srv={:?} uav={:?}",shader.user_data,shader.root_srvs,shader.root_uavs);
            let mut dxil=shader.dxil.clone();
            if let Ok(mut validator)=validator::Validator::load(validator::Validator::default_path().as_deref()) {
                validator.validate(&mut dxil).expect("DXIL validation");
            }
            let (root,pso)=host.compute_pipeline(&shader).expect("pipeline");
            let out=host.dispatch(&root,&pso,&Dispatch{roots,views:&[View::RawUav((count+1)*32),View::RawUavData(&zero),View::RawUavData(&a),View::RawUavData(&b)],samplers:&[],groups:[1,1,1]}).expect("dispatch");
            assert_eq!(out.len(),5);
            assert_eq!(out[1],zero,"null view modified");
            assert_eq!(out[2],a,"mapped page A modified");
            assert_eq!(out[3],b,"mapped page B modified");
            println!("SMEM_ORACLE case={name} enabled={enabled} sentinel={:?} actual_words={:?} fault_pages={:?}",&out[0][(count*32) as usize..],out[0].chunks(32).map(|w|w[0]).collect::<Vec<_>>(),out[4].iter().copied().filter(|&x|x!=0).collect::<Vec<_>>());
            assert!(out[0][(count*32) as usize..].iter().all(|&x|x==0x1234_5678),"output binding or store failed");
            if shift==2 {
                let guest_exact=out[0]==expected;
                guest_failures+=usize::from(!guest_exact);
                println!("SMEM_FIRSTLANE case={name} enabled={enabled} guest_exact={guest_exact} actual={:?}",&out[0][..32]);
                firstlane_outputs.push(out[0].clone());
            } else {assert_eq!(out[0],expected,"{name} output enabled={enabled}");}
            assert_eq!(out[4],faults,"{name} fault output enabled={enabled}");
            if out[0]==expected {println!("SMEM_SEMANTIC_EXACT case={name} enabled={enabled} words={} faults={} oracle=exact",expected.len(),faults.iter().filter(|&&x|x!=0).count());}
            completed+=1;
        }
        // Uniform proof and clustering can both reduce the nonuniform count.
        if shift==1 || (count>4 && effective%65536+count*4<=65536) {
            assert!(handles[1]<handles[0],"{name}: expected activation {handles:?}");
        }
        if shift==2 {assert_eq!(firstlane_outputs[0],firstlane_outputs[1],"candidate fallback output differs"); println!("SMEM_FIRSTLANE_FALLBACK_PAIR exact=true");}
        if shift==2 || (count>4 && effective%65536+count*4>65536) {
            assert_eq!(handles[0],handles[1],"{name}: fallback");
            assert_eq!(binaries[0],binaries[1]);
        }
    }
    assert_eq!(completed,if export.is_some(){16}else if first_only {2}else{18});
    assert_eq!(guest_failures,0,"strict guest wave32 first-lane oracle");
}
