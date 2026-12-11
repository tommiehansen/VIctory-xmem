//! Shared decoded wide SMEM native and preflight fixtures.
use crate::native::{ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource};

pub(super) const CASES: [(&str,u32,u32,u32);7]=[
        ("aligned8",0x1000u32,8u32,0u32),
        ("aligned16",0x1000,16,0),
        ("last8",65504,8,0),
        ("cross8",65520,8,0),
        ("cross16",65504,16,0),
        ("missing16",0x20000,16,0),
        ("cross_missing8",0x1fff0,8,0),
    ];

pub(super) fn program(wave64:bool,addr:u32,count:u32)->NativeProgram {
    let lanes=if wave64 {64u32} else {32u32};
        let mut words=vec![
            0xBE85_0380u32,0xF408_0202,0xFA00_0000, // UAV at s[8:11]
            0x8706_FF03, 0xffff_0000, // s6=s3&0xffff0000, dynamic page-aligned base
            0x8006_FF06,addr,0xBE87_0384, // add low offset, high=4
        ];
        let op=match count {8=>0xF40C_0303,16=>0xF410_0303,_=>unreachable!()};
        words.extend([op,0xFA00_0000]);
        words.push(0xBF8C_0070);
        words.push(0x3404_0082); // v2=lane*4
        for word in 0..count {
            words.extend([0x7E02_0200 | (12+word),0xE070_1000 | (word*lanes*4),0x8002_0102]);
        }
        // Separate sentinel proves output descriptor/store execution even on a fault.
        // use scalar byte offset for the sentinel, including the 4096-byte case.
        words.extend([0xBE86_03FF,count*lanes*4,0x7E02_02FF,0x1234_5678,0xE070_1000,0x0602_0102]);
        words.push(0xBF81_0000);
        NativeProgram{
            stage:HwStage::Cs,wave64,vgprs:16,
            layout:vec![
                RootParam{root:RootType::Constants,table_offset_dwords:0,sgprs:4,base_register:0,user_data:0,slot:0},
                RootParam{root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:4,slot:1},
            ],
            used:vec![UsedResource{kind:ResourceType::Uav,root:RootType::Table,table_offset_dwords:0,lower_bound:0,stride:0,dwords:4,user_data:4,slot:1}],
            io:StageIo::Cs(ComputeIo{rsrc2:5<<1,threads:[lanes,1,1]}),
            code:words.iter().flat_map(|w|w.to_le_bytes()).collect(),
        }
}

#[test]
fn actual_tracked_smem_activation() {
    use crate::{io,ir,resource,structure};
    use super::{lower,TEST_CLUSTER_GUEST_LOADS};
    assert!(!super::uniform_guest_loads());
    for wave64 in [false,true] {
        for (name,addr,count,_) in CASES {
            let native=program(wave64,addr,count);
            let p=ir::build(&native.code,wave64,16).expect("IR");
            assert!(p.blocks.iter().flat_map(|b| &b.insts).any(|i| i.name()=="s_and_b32"));
            let st=structure::structure(&p).expect("structure");
            let io=io::raise(&p,&native).expect("IO");
            let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
            assert_eq!(res.scalar.iter().filter(|(_,a)| a.param==resource::MEMORY).count(),1,"{name}: guest load must be tracked");
            let [(a,ad),(b,bd)]=[false,true].map(|enabled| {
                TEST_CLUSTER_GUEST_LOADS.set(Some(enabled));
                let l=lower::lower(&lower::Parts{native:&native,p:&p,st:&st,res:&res,io:&io,inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0});
                TEST_CLUSTER_GUEST_LOADS.set(None);
                let l=l.expect("lower");
                (l.nonuniform_handles,l.dxil)
            });
            let shared=addr%65536+count*4<=65536;
            assert_eq!(a,count.div_ceil(4));
            if shared { assert_eq!(b,1,"{name} activation"); } else { assert_eq!(a,b); assert_eq!(ad,bd); }
            println!("SMEM_TRACKED_ACTIVATION case={name} wave64={wave64} shared={shared} handles={a}->{b}");
        }
    }
}
