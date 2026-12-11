//! Shared decoded vector guest-cluster activation and native fixtures.
use crate::native::{ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource};

#[derive(Clone, Copy)]
pub(super) struct Case {
    pub name: &'static str,
    pub address: u32,
    pub form: u8,
    pub offsets: &'static [u32],
    pub expected: [u32;2],
}

pub(super) const CASES: [Case;6] = [
    Case { name:"shifted",address:0x10000,form:0,offsets:&[0,4,8,12],expected:[4,1] },
    Case { name:"multiply",address:0x10000,form:1,offsets:&[0,4,8,12],expected:[4,1] },
    Case { name:"shifted_missing",address:0x30000,form:0,offsets:&[0,4,8,12],expected:[4,1] },
    Case { name:"stride_cross",address:0x10000,form:0,offsets:&[12,16],expected:[2,2] },
    Case { name:"page_cross",address:0x1fffc,form:0,offsets:&[0,4],expected:[2,2] },
    Case { name:"insufficient_alignment",address:0x10000,form:2,offsets:&[0,4],expected:[2,2] },
];

pub(super) fn program(wave64:bool,case:Case)->NativeProgram {
    let lanes=if wave64 {64u32} else {32u32};
    let mut words=vec![0xBE85_0380u32,0xF408_0202,0xFA00_0000]; // output UAV at s[8:11]
    match case.form {
        0=>words.extend([0x3404_0084,0x7E08_02FF,case.address,0x4A04_0504]), // shift and add aligned base
        1=>words.extend([0xD569_0002,0x0001_2100,0x7E08_02FF,case.address,0x4A04_0504]), // multiply and add
        2=>words.extend([0x3404_0082,0x7E08_02FF,case.address,0x4A04_0504]), // four-byte lane stride, not enough for a pair
        _=>unreachable!(),
    }
    words.push(0x7E06_0284); // high dword = 4
    for (i,&offset) in case.offsets.iter().enumerate() {
        words.extend([0xDC30_8000|offset,((8+i as u32)<<24)|0x007D_0002]);
    }
    words.push(0xBF8C_0070);
    words.push(0x3404_0082); // output byte offset = lane*4
    for i in 0..case.offsets.len() as u32 {
        words.extend([0x7E02_0308+i,0xE070_1000|(i*lanes*4),0x8002_0102]);
    }
    words.extend([0xBE86_03FF,case.offsets.len() as u32*lanes*4,0x7E02_02FF,0x1234_5678,0xE070_1000,0x0602_0102,0xBF81_0000]);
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
fn actual_tracked_vector_activation() {
    use crate::{io,ir,resource,structure};
    use super::{lower,TEST_CLUSTER_GUEST_LOADS,TEST_VECTOR_GUEST_PROOF};
    assert!(!super::uniform_guest_loads());
    for wave64 in [false,true] {
        for case in CASES {
            let native=program(wave64,case);
            let p=ir::build(&native.code,wave64,16).expect("IR");
            let st=structure::structure(&p).expect("structure");
            let io=io::raise(&p,&native).expect("IO");
            let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
            assert_eq!(res.scalar.iter().filter(|(_,a)| a.param==resource::MEMORY).count(),case.offsets.len(),"{} guest loads must be tracked",case.name);
            let [(a,ad),(b,bd)]=[false,true].map(|enabled| {
                TEST_CLUSTER_GUEST_LOADS.set(Some(true));
                TEST_VECTOR_GUEST_PROOF.set(Some(enabled));
                let l=lower::lower(&lower::Parts{native:&native,p:&p,st:&st,res:&res,io:&io,inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0});
                TEST_VECTOR_GUEST_PROOF.set(None);
                TEST_CLUSTER_GUEST_LOADS.set(None);
                let l=l.expect("lower");
                (l.nonuniform_handles,l.dxil)
            });
            assert_eq!([a,b],case.expected,"{} activation",case.name);
            if a==b {assert_eq!(ad,bd,"{} unchanged fallback",case.name);}
            println!("VECTOR_TRACKED_ACTIVATION case={} wave64={wave64} handles={a}->{b}",case.name);
        }
    }
}
