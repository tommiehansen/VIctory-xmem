//! #537: causal production translator probe, not an optimization claim.
//! Two equivalent native programs differ only in how many scalar loads
//! precede consumption. The actual host compiler is free to reschedule.
use super::{HostShader, lower, host::{Dispatch,Host,Root,Stride,View}, validator};
use crate::{io,ir,resource,structure,ResourceType,RootParam,RootType,UsedResource};
use crate::native::{NativeProgram,HwStage,ComputeIo,StageIo};

fn shader(count:u32,chunk:u32,wave64:bool)->HostShader {
    assert!(count<=80 && count%4==0 && chunk%4==0);
    // s0: dynamic byte offset, s4: table, s5: high zero, s6: group id.
    let mut words=vec![0xBE85_0380u32,0xF408_0202,0xFA00_0000,0xF408_0302,0xFA00_0020,
        0x7E04_0206, // v_mov_b32 v2,s6
        0x3404_0489]; // v_lshlrev_b32 v2,9,v2
    for first in (0..count).step_by(chunk as usize) {
        let n=(count-first).min(chunk);
        for k in (0..n).step_by(4) {
            let dst=16+k;
            let at=4*(first+k);
            words.push(0xF428_0004 | (dst<<6)); // s_buffer_load_dwordx4
            words.push(at); // s0 + immediate byte offset
        }
        // Every word is externally observable; no algebraic checksum shortcut.
        for k in (0..n).rev() {
            words.push(0x7E00_0000 | 1<<17 | 1<<9 | (16+k));
            words.push(0xE070_1000 | 4*(first+k));
            words.push(0x8003_0102); // buffer_store_dword v1,v2,s[12:15],offen
        }
    }
    words.push(0xBF81_0000);
    let table=|kind,at|UsedResource{kind,root:RootType::Table,table_offset_dwords:at,
        lower_bound:0,stride:4,dwords:4,user_data:4,slot:1};
    let native=NativeProgram{stage:HwStage::Cs,wave64,vgprs:4,
        layout:vec![
            RootParam{root:RootType::Constants,table_offset_dwords:0,sgprs:4,base_register:0,user_data:0,slot:0},
            RootParam{root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:4,slot:1}],
        used:vec![table(ResourceType::Srv,0),table(ResourceType::Uav,8)],
        io:StageIo::Cs(ComputeIo{rsrc2:(6<<1)|(1<<7),threads:[1,1,1]}),
        code:words.into_iter().flat_map(u32::to_le_bytes).collect()};
    let p=ir::build(&native.code,wave64,native.vgprs).expect("native IR");
    let st=structure::structure(&p).expect("structure");
    let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
    let io=io::raise(&p,&native).expect("IO");
    let l=lower::lower(&lower::Parts{native:&native,p:&p,st:&st,io:&io,res:&res,
        inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0}).expect("production lowering");
    let mut dxil=l.dxil;
    if let Ok(mut v)=validator::Validator::load(validator::Validator::default_path().as_deref()){
        v.validate(&mut dxil).expect("DXIL validation");
    }
    HostShader{stage:HwStage::Cs,dxil,user_data:l.user_data,samplers:l.samplers,
        static_samplers:vec![],root_cbvs:l.root_cbvs,root_srvs:l.root_srvs,root_uavs:l.root_uavs,
        root_indexed_views:res.root_indexed_views,half_views:l.half_views}
}

#[test]
#[ignore="explicit translated pressure census, WARP and physical"]
fn b11_translated_scalar_pressure() {
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let physical=std::env::var("DEV2_PRESSURE_AMD").as_deref()==Ok("1");
    let host=Host::new(!physical).expect("required host adapter");
    let adapter=host.adapter_name().expect("adapter name");
    if physical {assert!(adapter.contains("9060"),"{adapter}");}
    println!("B11_PRESSURE_ADAPTER physical={physical} name={adapter}");
    let cases=if physical{vec![16,32,48,64,80]}else{vec![16,48,80]};
    let data:Vec<u32>=(0..128u32).map(|i|i.wrapping_mul(0xB529_7A4D)^0x1234_5678).collect();
    let mut exact=0;
    for wave64 in [false,true] {
      for count in cases.iter().copied() {
        for groups in [8u32,64] {
          let mut arms=Vec::new();
          for (name,chunk) in [("wide",count),("chunk",count.min(16))] {
            println!("B11_PRESSURE_PIPELINE_BEGIN values={count} groups={groups} wave64={wave64} arm={name}");
            let cs=shader(count,chunk,wave64);
            let (root,pso)=host.compute_pipeline(&cs).expect("translated pipeline");
            println!("B11_PRESSURE_PIPELINE_END values={count} groups={groups} wave64={wave64} arm={name} dxil={}",cs.dxil.len());
            arms.push((name,root,pso));
          }
          for (block,offset) in [0u32,4,4*(128-count/2),512].into_iter().enumerate() {
            let order=if block%2==0{[0,1,1,0]}else{[1,0,0,1]};
            for (position,arm) in order.into_iter().enumerate() {
                let (name,root,pso)=&arms[arm];
                println!("B11_PRESSURE_SAMPLE_BEGIN values={count} groups={groups} wave64={wave64} block={block} position={position} arm={name} offset={offset}");
                let out=host.dispatch(root,pso,&Dispatch{
                    roots:vec![(0,Root::Constants(vec![offset,0,0,0,0]))],
                    views:&[View::Buffer{data:&data,stride:Stride::Raw},View::RawUav(groups*128)],
                    samplers:&[],groups:[groups,1,1],
                }).expect("required native dispatch");
                for g in 0..groups as usize {
                    for i in 0..count as usize {
                        assert_eq!(out[0][g*128+i],data.get(offset as usize/4+i).copied().unwrap_or(0),
                            "values={count} group={g} word={i} wave64={wave64} arm={name} offset={offset}");
                        exact+=1;
                    }
                }
                println!("B11_PRESSURE_SAMPLE_EXACT values={count} groups={groups} wave64={wave64} block={block} position={position} arm={name} offset={offset}");
            }
          }
        }
      }
    }
    println!("B11_PRESSURE_COMPLETE exact_words={exact}");
}
