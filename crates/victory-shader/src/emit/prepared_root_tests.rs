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


// Exercise the actual production scalar CBV lowering, not a replacement
// shader. The third arm deliberately supplies the fallback sentinel.
fn direct_cbv_shader(enabled: bool, offset: u32) -> HostShader {
    use super::shader::{RECORDS_HERE,CARRY_PLACES_HERE,CARRY_RANGES_HERE};
    RECORDS_HERE.set(Some(1));
    CARRY_PLACES_HERE.set(Some(0));
    CARRY_RANGES_HERE.set(Some(false));
    let old_chunk = super::TEST_PREPARED_ROOT_CHUNKS.replace(Some(true));
    let old_direct = super::TEST_NATIVE_ROOT_SRV.replace(Some(enabled));
    let words = [
        0x8801_FF0B,0x0010_0000, // s1 = s11 | descriptor bits
        0xBE80_030A, // s0 = s10
        0xBE82_03C1, // s2 = -1
        0xBE83_03FF,0x1101_4FAC, // s3 = raw format
        0xF430_0400,0xFA00_0000 | offset, // s_buffer_load_dwordx16 s[16:31], s[0:3]
        0xBF8C_0070,
        0x3404_0082, // v2 = local x * 4
        0xBE86_03C1,0xBE87_03FF,0x1101_4FAC, // output descriptor s[4:7]
        0x7E02_0210, // v1 = s16
        0xE070_1000,0x8001_0102, // store first dword
        0x7E02_021F, // v1 = s31
        0xE070_1080,0x8001_0102, // store last dword at +128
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
        layout:vec![root(1,4),root(2,10)],
        used:vec![used(ResourceType::Uav,1,4),used(ResourceType::Cbv,2,10)],
        io:StageIo::Cs(ComputeIo {rsrc2:12<<1,threads:[32,1,1]}),
        code:words.iter().flat_map(|w|w.to_le_bytes()).collect(),
    };
    let p=ir::build(&native.code,native.wave64,native.vgprs).expect("IR");
    let st=structure::structure(&p).expect("structure");
    let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
    let io=io::raise(&p,&native).expect("IO");
    let l=lower::lower(&lower::Parts {
        native:&native,p:&p,st:&st,io:&io,res:&res,inputs:Vec::new(),outputs:Vec::new(),prims:Vec::new(),mesh_stride:0,
    }).expect("lower");
    super::TEST_PREPARED_ROOT_CHUNKS.set(old_chunk);
    super::TEST_NATIVE_ROOT_SRV.set(old_direct);
    RECORDS_HERE.set(None);CARRY_PLACES_HERE.set(None);CARRY_RANGES_HERE.set(None);
    HostShader {
        stage:HwStage::Cs,dxil:l.dxil,user_data:l.user_data,samplers:l.samplers,
        static_samplers:Vec::new(),root_cbvs:l.root_cbvs,root_srvs:l.root_srvs,
        root_uavs:l.root_uavs,root_indexed_views:res.root_indexed_views,half_views:l.half_views,
    }
}

#[test]
fn native_root_srv_production_admission() {
    use super::shader::USER_NATIVE_ROOT_SRV;
    for (enabled,offset,expected) in [(false,0,0),(true,0,2),(true,4096,0)] {
        let s=direct_cbv_shader(enabled,offset);
        assert_eq!(s.user_data.iter().filter(|u|u.root==RootType::Other(USER_NATIVE_ROOT_SRV) && u.slot==2).count(),expected);
    }
}

#[cfg(windows)]
#[test]
#[ignore = "strict actual D3D12 execution on selected adapter"]
fn native_root_srv_exact() {
    use super::host::{Host,Root,View,Stride,Dispatch};
    use super::shader::{RECORDS_SPACE,RECORDS_CHUNKS,USER_ROOT_CHUNK,USER_NATIVE_ROOT_SRV,root_chunk_words};
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let host=Host::new(std::env::var("VICTORY_ROOT_CHUNK_WARP").as_deref()==Ok("1")).expect("selected D3D12 adapter");
    let shaders=[false,true].map(|enabled| {
        let mut s=direct_cbv_shader(enabled,0);
        super::validator::Validator::load(super::validator::Validator::default_path().as_deref()).expect("DXIL validator").validate(&mut s.dxil).expect("strict DXIL");
        s
    });
    let pipelines=shaders.each_ref().map(|s|host.compute_pipeline(s).expect("PSO"));
    let data:Vec<u32>=(0..1088u32).map(|i|i.wrapping_mul(2654435761)^0x12345678).collect();
    let direct_index=1+2*RECORDS_CHUNKS;
    for (src_chunk,dst_chunk) in [(0u32,1u32),(1,0),(2,63),(63,2)] {
        for src_offset in [0u32,16,128] {
            let addresses=[u64::from(RECORDS_SPACE)+(u64::from(dst_chunk)<<31),
                u64::from(RECORDS_SPACE)+(u64::from(src_chunk)<<31)+u64::from(src_offset)];
            let base=src_offset as usize/4;
            let views:Vec<_>=(0..=direct_index).map(|i| {
                if i==1+src_chunk {View::Buffer{data:&data,stride:Stride::Raw}}
                else if i==direct_index {View::Buffer{data:&data[base..base+1024],stride:Stride::Raw}}
                else if i==1+RECORDS_CHUNKS+dst_chunk {View::RawUav(64)}
                else {View::NullTexture}
            }).collect();
            for (arm,slot) in [(0,0),(1,direct_index),(1,0)] {
                let shader=&shaders[arm];
                let mut ud=vec![0;shader.user_data_dwords().max(1) as usize];
                for u in &shader.user_data {
                    let address=addresses[usize::from(u.slot)-1];
                    ud[u.index as usize]=match u.root {
                        RootType::Other(USER_ROOT_CHUNK)=>root_chunk_words(address)[u.dword as usize],
                        RootType::Other(USER_NATIVE_ROOT_SRV)=> {
                            let [chunk, base] = root_chunk_words(address);
                            let words = if slot != 0 {[slot, 0]} else {[1 + chunk, base]};
                            words[u.dword as usize]
                        },
                        _=>panic!("unexpected ABI {u:?}"),
                    };
                }
                let (root,pso)=&pipelines[arm];
                let out=host.dispatch(root,pso,&Dispatch {roots:vec![(0,Root::Constants(ud))],views:&views,samplers:&[],groups:[1,1,1]}).expect("dispatch");
                let mut expected=vec![data[base];32];
                expected.extend([data[base+15];32]);
                assert_eq!(out.as_slice(),&[expected],"arm={arm} slot={slot} chunk={src_chunk} offset={src_offset}");
                println!("NATIVE_ROOT_SRV_EXACT arm={arm} slot={slot} chunk={src_chunk} offset={src_offset}");
            }
        }
    }
}

#[test]
fn direct_root_va_production_admission() {
    use super::{DIRECT_ROOT_VA_FIRST, USER_DIRECT_ROOT_VA};
    let old = super::TEST_DIRECT_ROOT_VA.replace(Some(true));
    let s = direct_cbv_shader(true, 0);
    assert!(s.root_srvs.contains(&(DIRECT_ROOT_VA_FIRST + 2)));
    assert!(s.user_data.iter().any(|u| u.root == RootType::Other(USER_DIRECT_ROOT_VA) && u.slot == 2));
    let rejected = direct_cbv_shader(true, 4096);
    assert!(!rejected.root_srvs.contains(&(DIRECT_ROOT_VA_FIRST + 2)));
    super::TEST_DIRECT_ROOT_VA.set(old);
}

#[cfg(windows)]
#[test]
#[ignore = "strict D3D12 root VA execution"]
fn direct_root_va_exact() {
    use super::host::{Host,Root,View,Stride,Dispatch};
    use super::shader::{RECORDS_SPACE,RECORDS_CHUNKS,USER_ROOT_CHUNK,USER_DIRECT_ROOT_VA,root_chunk_words};
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let host=Host::new(std::env::var("VICTORY_ROOT_CHUNK_WARP").as_deref()==Ok("1")).expect("selected D3D12 adapter");
    let shaders=[false,true].map(|enabled| {
        let old=super::TEST_DIRECT_ROOT_VA.replace(Some(enabled));
        let mut s=direct_cbv_shader(false,0);
        super::TEST_DIRECT_ROOT_VA.set(old);
        super::validator::Validator::load(super::validator::Validator::default_path().as_deref()).expect("DXIL validator").validate(&mut s.dxil).expect("strict DXIL");
        s
    });
    let pipelines=shaders.each_ref().map(|s|host.compute_pipeline(s).expect("PSO"));
    let data:Vec<u32>=(0..1088u32).map(|i|i.wrapping_mul(2654435761)^0x12345678).collect();
    let direct_index=1+2*RECORDS_CHUNKS;
    for (src_chunk,dst_chunk) in [(0u32,1u32),(1,0),(2,63),(63,2)] {
        for src_offset in [0u32,16,128] {
            let addresses=[u64::from(RECORDS_SPACE)+(u64::from(dst_chunk)<<31),
                u64::from(RECORDS_SPACE)+(u64::from(src_chunk)<<31)+u64::from(src_offset)];
            let base=src_offset as usize/4;
            let views:Vec<_>=(0..=direct_index).map(|i| {
                if i==1+src_chunk {View::Buffer{data:&data,stride:Stride::Raw}}
                else if i==direct_index {View::Buffer{data:&data[base..base+1024],stride:Stride::Raw}}
                else if i==1+RECORDS_CHUNKS+dst_chunk {View::RawUav(64)}
                else {View::NullTexture}
            }).collect();
            let benchmark = std::env::var("VICTORY_DIRECT_ROOT_VA_BENCH").as_deref() == Ok("1");
            let mut cases = vec![(0, 0, 0, 0)];
            cases.extend([(0, 1, 1, 1), (0, 2, 1, 0)]);
            if benchmark {
                for block in 1..=8 {
                    for admitted in [0, 1] {
                        let order = if block % 2 == 1 { [0, 1, 1, 0] } else { [1, 0, 0, 1] };
                        for (order_index, arm) in order.into_iter().enumerate() {
                            cases.push((block, 3 + admitted * 4 + order_index, arm, if arm == 1 { admitted } else { 0 }));
                        }
                    }
                }
            }
            for (block, order_index, arm, slot) in cases {
                let started = std::time::Instant::now();
                let shader=&shaders[arm];
                let mut ud=vec![0;shader.user_data_dwords().max(1) as usize];
                for u in &shader.user_data {
                    let address=addresses[usize::from(u.slot)-1];
                    ud[u.index as usize]=match u.root {
                        RootType::Other(USER_ROOT_CHUNK)=>root_chunk_words(address)[u.dword as usize],
                        RootType::Other(USER_DIRECT_ROOT_VA)=>slot as u32,
                        _=>panic!("unexpected ABI {u:?}"),
                    };
                }
                let (root,pso)=&pipelines[arm];
                let mut roots=vec![(0,Root::Constants(ud))];
                if arm==1 {roots.push((1,Root::View{srv:true,data:if slot==1 {data[base..base+1024].to_vec()} else {vec![0;1024]}}));}
                let out=host.dispatch(root,pso,&Dispatch {roots,views:&views,samplers:&[],groups:[1,1,1]}).expect("dispatch");
                let elapsed_ns = started.elapsed().as_nanos();
                let mut expected=vec![data[base];32];
                expected.extend([data[base+15];32]);
                assert_eq!(out.as_slice(),&[expected],"arm={arm} slot={slot} chunk={src_chunk} offset={src_offset}");
                if block == 0 {
                    println!("DIRECT_ROOT_VA_EXACT arm={arm} slot={slot} chunk={src_chunk} offset={src_offset}");
                } else {
                    println!("DIRECT_ROOT_VA_BENCH block={block} order={order_index} arm={arm} slot={slot} chunk={src_chunk} offset={src_offset} elapsed_ns={elapsed_ns} exact=true");
                }
            }
        }
    }
}
