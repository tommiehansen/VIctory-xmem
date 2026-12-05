//! Exercise the real record-mode root-view lowering with separate chunk views.
//! The heap fixture models the shader-visible ABI, not a physical UM mapping.
use super::{HostShader, lower};
use crate::native::{ComputeIo,HwStage,NativeProgram,ResourceType,RootParam,RootType,StageIo,UsedResource};
use crate::{io,ir,resource,structure};

fn shader(prepared: bool) -> HostShader {
    use super::shader::{RECORDS_HERE,CARRY_PLACES_HERE,CARRY_RANGES_HERE};
    RECORDS_HERE.set(Some(1));
    CARRY_PLACES_HERE.set(Some(0));
    CARRY_RANGES_HERE.set(Some(false));
    let old = super::TEST_PREPARED_ROOT_CHUNKS.replace(Some(prepared));
    let words: [u32;10] = [
        0x3404_0082, // v2 = local x * 4
        0xDC30_8000, 0x0108_0002, // global_load_dword v1, v2, s[8:9]
        0xBF8C_0070, // wait for load
        0xBE86_03C1, // s_mov_b32 s6, -1 (raw descriptor size)
        0xBE87_03FF, 0x1101_4FAC, // s_mov_b32 s7, raw descriptor format
        0xE070_1000, 0x8001_0102, // buffer_store_dword v1, v2, s[4:7], 0 offen
        0xBF81_0000,
    ];
    let root = |slot,user_data| RootParam {
        root:RootType::Descriptor, table_offset_dwords:0,sgprs:2,base_register:0,user_data,slot,
    };
    let used = |kind,slot,user_data| UsedResource {
        kind, root:RootType::Descriptor,table_offset_dwords:0,lower_bound:0,stride:1,dwords:4,user_data,slot,
    };
    let native=NativeProgram {
        stage:HwStage::Cs,wave64:false,vgprs:3,
        layout:vec![root(1,4),root(2,8)],
        used:vec![used(ResourceType::Uav,1,4),used(ResourceType::Srv,2,8)],
        io:StageIo::Cs(ComputeIo {rsrc2:10<<1,threads:[32,1,1]}),
        code:words.iter().flat_map(|w|w.to_le_bytes()).collect(),
    };
    let p=ir::build(&native.code,native.wave64,native.vgprs).expect("IR");
    let st=structure::structure(&p).expect("structure");
    let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
    let io=io::raise(&p,&native).expect("IO");
    let l=lower::lower(&lower::Parts {
        native:&native,p:&p,st:&st,io:&io,res:&res,inputs:Vec::new(),outputs:Vec::new(),prims:Vec::new(),mesh_stride:0,
    }).expect("lower");
    super::TEST_PREPARED_ROOT_CHUNKS.set(old);
    RECORDS_HERE.set(None);CARRY_PLACES_HERE.set(None);CARRY_RANGES_HERE.set(None);
    HostShader {
        stage:HwStage::Cs,dxil:l.dxil,user_data:l.user_data,samplers:l.samplers,
        static_samplers:Vec::new(),root_cbvs:l.root_cbvs,root_srvs:l.root_srvs,root_uavs:l.root_uavs,
        root_indexed_views:res.root_indexed_views,half_views:l.half_views,
    }
}

#[test]
fn prepared_root_chunk_production_lowering() {
    use super::shader::{USER_ROOT_ADDRESS,USER_ROOT_CHUNK};
    for prepared in [false,true] {
        let s=shader(prepared);
        for slot in [1,2] {
            let got:Vec<_>=s.user_data.iter().filter(|u|u.slot==slot).map(|u|(u.root,u.dword)).collect();
            for pair in if prepared {[(RootType::Other(USER_ROOT_CHUNK),0),(RootType::Other(USER_ROOT_CHUNK),1)]} else {
                [(RootType::Other(USER_ROOT_ADDRESS),0),(RootType::Other(USER_ROOT_ADDRESS+1),0)]
            } { assert!(got.contains(&pair), "{prepared} slot {slot}: {got:?}"); }
            assert_eq!(got.len(),2,"root-view ABI keeps two words");
        }
        assert!(s.root_srvs.is_empty() && s.root_uavs.is_empty(),"must use record-mode mirror views");
    }
}

#[cfg(windows)]
#[test]
#[ignore = "strict actual D3D12 execution on selected adapter"]
fn prepared_root_chunk_native_exact() {
    use super::host::{Host,Root,View,Stride,Dispatch};
    use super::shader::{RECORDS_SPACE,RECORDS_CHUNKS,USER_ROOT_ADDRESS,USER_ROOT_CHUNK,root_chunk_words};
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let host=Host::new(std::env::var("VICTORY_ROOT_CHUNK_WARP").as_deref()==Ok("1")).expect("selected D3D12 adapter");
    println!("PREPARED_ROOT_CHUNK_DEVICE {:?}",host.adapter_name());
    let shaders=[false,true].map(|prepared| {
        let mut s=shader(prepared);
        super::validator::Validator::load(super::validator::Validator::default_path().as_deref()).expect("DXIL validator").validate(&mut s.dxil).expect("strict DXIL");
        s
    });
    let pipelines=shaders.each_ref().map(|s|host.compute_pipeline(s).expect("actual PSO"));
    let data:Vec<u32>=(0..128u32).map(|i|i.wrapping_mul(2654435761)^0x12345678).collect();
    for (src_chunk,dst_chunk) in [(0u32,1u32),(1,0),(2,63),(63,2)] {
        for (src_offset,dst_offset) in [(0u32,0u32),(16,32),(128,64)] {
            let addresses=[u64::from(RECORDS_SPACE)+(u64::from(dst_chunk)<<31)+u64::from(dst_offset),
                u64::from(RECORDS_SPACE)+(u64::from(src_chunk)<<31)+u64::from(src_offset)];
            let views:Vec<_>=(0..1+2*RECORDS_CHUNKS).map(|i| {
                if i==1+src_chunk {View::Buffer{data:&data,stride:Stride::Raw}}
                else if i==1+RECORDS_CHUNKS+dst_chunk {View::RawUav(128)}
                else {View::NullTexture}
            }).collect();
            let run=|arm:usize| {
                let shader=&shaders[arm];
                let mut ud=vec![0;shader.user_data_dwords().max(1) as usize];
                for u in &shader.user_data {
                    let address=addresses[usize::from(u.slot)-1];
                    ud[u.index as usize]=match u.root {
                        RootType::Other(USER_ROOT_CHUNK)=>root_chunk_words(address)[u.dword as usize],
                        RootType::Other(USER_ROOT_ADDRESS)=>address as u32,
                        RootType::Other(k) if k==USER_ROOT_ADDRESS+1=>(address>>32) as u32,
                        _=>panic!("unexpected ABI {u:?}"),
                    };
                }
                let (root,pso)=&pipelines[arm];
                let start=std::time::Instant::now();
                let out=host.dispatch(root,pso,&Dispatch {roots:vec![(0,Root::Constants(ud))],views:&views,samplers:&[],groups:[1,1,1]}).expect("actual dispatch");
                let ns=start.elapsed().as_nanos();
                assert_eq!(out.len(),1);
                let mut expected=vec![0u32;128];
                expected[dst_offset as usize/4..dst_offset as usize/4+32].copy_from_slice(&data[src_offset as usize/4..src_offset as usize/4+32]);
                assert_eq!(out[0],expected,"arm={arm} src={src_chunk}:{src_offset} dst={dst_chunk}:{dst_offset}");
                ns
            };
            run(0);run(1);
            for block in 0..4 {
                let order=if block%2==0 {[0,1,1,0]} else {[1,0,0,1]};
                let ns=order.map(run);
                println!("PREPARED_ROOT_CHUNK_EXACT src={src_chunk}:{src_offset} dst={dst_chunk}:{dst_offset} block={block} order={order:?} host_dispatch_ns={ns:?}");
            }
        }
    }
}
