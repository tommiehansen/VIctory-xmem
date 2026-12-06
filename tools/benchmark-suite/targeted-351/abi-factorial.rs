
#[test]
#[ignore="isolated actual guest-load cluster semantics and export"]
fn prc_same_shader_abi_factorial_exact() {
    use super::shader::{MEMORY_FAULTS,MEMORY_PAGES,MEMORY_READ_ONLY,SLOT_FAULTS,SLOT_MEMORY,SLOT_STRIDES,USER_MEMORY_BASE};
    use super::{TEST_CLUSTER_GUEST_LOADS,TEST_UNIFORM_GUEST_LOADS,TEST_REUSE_GUEST_PAGES};
    use super::shader::{RECORDS_HERE,RECORDS_CHUNKS,RECORDS_SPACE,RECORD_TAG,CARRY_RANGES_HERE,record_range_words};
    use super::host::Stride;
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let arm=std::env::var("PRC_ARM").unwrap();
    let selected=std::env::var("PRC_CBV_INDEX").ok().map(|v|v.parse::<u32>().unwrap());
    assert!(selected.is_none_or(|i|i<2));
    let dynamic=selected.is_some();
    let selected=selected.unwrap_or(0);
    let native_kind=if dynamic{super::USER_NATIVE_DYNAMIC_CBV}else{super::USER_NATIVE_RAW_SRV};
    let (abi,enabled)=match arm.as_str() {"base"=>(false,false),"abi"=>(true,false),"shader"=>(false,true),"both"=>(true,true),_=>panic!("invalid arm")};
    RECORDS_HERE.set(Some(1)); CARRY_RANGES_HERE.set(Some(true));
    let dir=std::env::var_os("PRC_EXPORT").map(std::path::PathBuf::from);
    if let Some(dir)=&dir{std::fs::create_dir_all(dir).unwrap();}
    let physical=std::env::var("PRC_SHADER_AMD").as_deref()==Ok("1");
    let host=Some(Host::new(!physical).expect("qualification adapter"));
    if physical {assert_eq!(host.as_ref().unwrap().translation_caps(),Some((64,true)),"AMD RDNA required");}
    let block=std::env::var("PRC_BLOCK").unwrap_or_else(|_|"0".into());
    let pos=std::env::var("PRC_POS").unwrap_or_else(|_|"0".into());
    if let Some(h)=&host {println!("SHADER_FAMILY_ADAPTER {:?}",h.adapter_name());}
    let page=0x40000usize;
    let a:Vec<u32>=(0..16388u32).map(|i|0xa1000000^i.wrapping_mul(37)).collect();
    let b:Vec<u32>=(0..16392u32).map(|i|0xb2000000^i.wrapping_mul(73)).collect();
    let zero=vec![0u32;16384];
    let mut directory=vec![0u32;MEMORY_PAGES as usize*2];
    directory[page*2]=1|MEMORY_READ_ONLY;directory[page*2+1]=16;
    directory[(page+1)*2]=2|MEMORY_READ_ONLY;directory[(page+1)*2+1]=32;
    for (name,base,scalar_base) in [("aligned",0x1000u32,0x1000u32),("cross",65532,65520),("missing",0x20000,0x20000)] {
        let mut words=vec![0xBE85_0380u32,0xF408_0202,0xFA00_0000,
            0xBE87_0380, // s7=0, CBV table at s6
            0xF408_0603,0xFA00_0000, // CBV record s24:27
            0xBF8CC07F,0xF428_070C,0xFA00_0000, // CBV s28:31
            0xBF8CC07F];
        if dynamic {
            words[5]=0x2C00_0000; // descriptor byte offset s22
            words.insert(4,0x8F16_8500); // s_lshl_b32 s22,s0,5
        }
        words.extend([0x3404_0084,0x7E08_02FF,base,0x7E06_0284,0x4A04_0504]);
        for k in 0..4u32 {
            words.extend([0xDC30_8000|(4*k),((12+k)<<24)|0x007D_0002]);
        }
        words.push(0xBF8C_0070);
        words.push(0x3404_0082);
        for k in 0..4u32{words.extend([0xE070_1000|(k*128),0x8002_0002|((12+k)<<8)]);}
        words.extend([0x8F06_9003,0x8006_FF06,scalar_base,0xBE87_0384,0xF40C_0303,0xFA00_0000,0xBF8C_0070]);
        for k in 0..8u32 {
            words.extend([0x7E02_0200|(12+k),0xE070_1000|((4+k)*128),0x8002_0102]);
        }
        words.extend([0x7E02_02FF,0x1234_5678,0xE070_1000|1536,0x8002_0102]);
        for k in 0..4u32 {
            words.extend([0x7E02_0200|(28+k),0xE070_1000|((13+k)*128),0x8002_0102]);
        }
        words.push(0xBF81_0000);
        let mut native=NativeProgram{stage:HwStage::Cs,wave64:false,vgprs:16,
            layout:vec![RootParam{root:RootType::Constants,table_offset_dwords:0,sgprs:4,base_register:0,user_data:0,slot:0},RootParam{root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:4,slot:1},RootParam{root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:6,slot:2}],
            used:vec![UsedResource{kind:ResourceType::Uav,root:RootType::Table,table_offset_dwords:0,lower_bound:0,stride:0,dwords:4,user_data:4,slot:1},UsedResource{kind:ResourceType::Cbv,root:RootType::Table,table_offset_dwords:0,lower_bound:0,stride:0,dwords:4,user_data:6,slot:2}],
            io:StageIo::Cs(ComputeIo{rsrc2:7<<1,threads:[32,1,1]}),code:words.iter().flat_map(|w|w.to_le_bytes()).collect()};
        if dynamic{native.used.push(UsedResource{table_offset_dwords:8,..native.used[1]});}
        let p=ir::build(&native.code,false,16).expect("IR");
        let st=structure::structure(&p).expect("structure");
        let io=io::raise(&p,&native).expect("IO");
        let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
        assert_eq!(res.scalar.iter().filter(|(_,a)|a.param==resource::MEMORY).count(),5,"all guest loads must track");
        TEST_CLUSTER_GUEST_LOADS.set(Some(enabled));
        TEST_UNIFORM_GUEST_LOADS.set(Some(enabled));
        TEST_REUSE_GUEST_PAGES.set(Some(enabled));
        let translate=||lower::lower(&lower::Parts{native:&native,p:&p,st:&st,res:&res,io:&io,inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0});
        let l=if abi {lower::with_native_fixed(translate)} else {translate()};
        TEST_CLUSTER_GUEST_LOADS.set(None); TEST_UNIFORM_GUEST_LOADS.set(None); TEST_REUSE_GUEST_PAGES.set(None);
        let l=l.expect("lower");
        let handles=l.nonuniform_handles;
        let shader=HostShader{stage:HwStage::Cs,dxil:l.dxil,user_data:l.user_data,samplers:l.samplers,static_samplers:vec![],root_cbvs:l.root_cbvs,root_srvs:l.root_srvs,root_uavs:l.root_uavs,root_indexed_views:res.root_indexed_views.clone(),half_views:l.half_views};
        assert_eq!(shader.user_data.iter().any(|u|u.root==RootType::Other(native_kind)&&u.slot==2),abi,"native CBV must actually activate");
        assert!(shader.root_srvs.contains(&SLOT_MEMORY));
        assert!(shader.root_uavs.contains(&SLOT_FAULTS));
        println!("PRC_ABI_FACTORIAL_ACTIVATION case={name} arm={arm} dynamic={} selected={selected} handles={handles} words={}",u8::from(dynamic),shader.user_data_dwords());
        if let Some(dir)=&dir{
            std::fs::write(dir.join(format!("{name}-{arm}.dxil")),&shader.dxil).unwrap();
            std::fs::write(dir.join(format!("{name}-{arm}.words")),shader.user_data_dwords().max(1).to_string()).unwrap();
        }
        let mut ud=vec![0;shader.user_data_dwords().max(1) as usize];
        for u in &shader.user_data{ud[u.index as usize]=match u.root{RootType::Other(k) if k==USER_MEMORY_BASE=>2+RECORDS_CHUNKS,RootType::Other(k) if k==native_kind=>0,RootType::Table=>if u.slot==1{if dynamic{64}else{32}}else{0},RootType::Constants=>if dynamic&&u.slot==0&&u.dword==0{selected}else{0},_=>panic!("unexpected binding {u:?}")};}
        let mut roots=vec![(0,Root::Constants(ud))];
        let mut slots:Vec<_>=shader.root_srvs.iter().map(|&s|(s,1)).chain(shader.root_uavs.iter().map(|&s|(s,2))).collect();slots.sort_unstable();
        assert!(shader.root_cbvs.is_empty());
        for (i,(s,k)) in slots.into_iter().enumerate(){let arg=match(s,k){(SLOT_MEMORY,1)=>Root::View{srv:true,data:directory.clone()},(SLOT_FAULTS,2)=>Root::RawUav(MEMORY_FAULTS),(SLOT_STRIDES,1)=>{let mut strides=vec![0u32;4];strides[0]=4;Root::View{srv:true,data:strides}},_=>panic!("root {s}/{k}")};roots.push((i as u32+1,arg));}
        let first=[0x12345678u32,0xdeadbeef,0x0fedcba9,0x76543210];
        let second=first.map(|v|!v);
        let cbv=if selected==0{first}else{second};
        let output=if dynamic{16}else{8};
        let data=output+8;
        let mut records=vec![0u32;data+8];
        for i in 0..if dynamic{2}else{1} {
            let at=i*8;
            let address=u64::from(RECORDS_SPACE)+(data+i*4) as u64*4;
            records[at..at+4].copy_from_slice(&[RECORD_TAG,address as u32,(1<<30)|(16<<15)|(address>>32) as u32,1<<31]);
        }
        let (tail,high)=record_range_words(7,11,u64::from(RECORDS_SPACE),544*4);
        records[output..output+4].copy_from_slice(&[RECORD_TAG,7,11,(1<<31)|high]);
        records[output+4..output+8].copy_from_slice(&tail);
        records[data..data+4].copy_from_slice(&first);
        records[data+4..data+8].copy_from_slice(&second);
        let mut expected=Vec::new();let mut faults=vec![0u32;MEMORY_FAULTS as usize];
        for k in 0..4u32 {for lane in 0..32u32 {let at=base+lane*16+4*k;let within=(at&65535) as usize/4;let pg=page+(at>>16) as usize;
            expected.push(match pg-page{0=>a[within+4],1=>b[within+8],_=>{faults[pg%(MEMORY_FAULTS as usize-1)+1]=pg as u32;0}});
        }}
        for k in 0..8u32 {
            let at=scalar_base+4*k;
            let within=(at&65535) as usize/4;
            let pg=page+(at>>16) as usize;
            let value=match pg-page {0=>a[within+4],1=>b[within+8],_=>{faults[pg%(MEMORY_FAULTS as usize-1)+1]=pg as u32;0}};
            expected.extend(std::iter::repeat_n(value,32));
        }
        expected.extend(std::iter::repeat_n(0x1234_5678,32));
        for value in cbv {expected.extend(std::iter::repeat_n(value,32));}
        let h=host.as_ref().unwrap();
        let mut dxil=shader.dxil.clone();
        if let Ok(mut v)=validator::Validator::load(validator::Validator::default_path().as_deref()){v.validate(&mut dxil).expect("DXIL validation");}
        let (root,pso)=h.compute_pipeline(&shader).expect("pipeline");
        let mut views:Vec<_>=(0..5+RECORDS_CHUNKS).map(|_|View::NullTexture).collect();
        views[0]=View::Buffer{data:&cbv,stride:Stride::Raw};
        views[1]=View::Buffer{data:&records,stride:Stride::Raw};
        views[(1+RECORDS_CHUNKS) as usize]=View::RawUav(544);
        views[(2+RECORDS_CHUNKS) as usize]=View::RawUavData(&zero);
        views[(3+RECORDS_CHUNKS) as usize]=View::RawUavData(&a);
        views[(4+RECORDS_CHUNKS) as usize]=View::RawUavData(&b);
        let dispatch=Dispatch{roots,views:&views,samplers:&[],groups:[1,1,1]};
        for sample in 0..5{
        let begin=std::time::Instant::now();
        let (out,gpu_ns)=h.dispatch_measured(&root,&pso,&dispatch,true).expect("dispatch");
        let elapsed_ns=begin.elapsed().as_nanos();
        assert_eq!(out.len(),5);
        assert_eq!(out[0],expected,"{name}/{arm}");assert_eq!(out[1],zero);assert_eq!(out[2],a);assert_eq!(out[3],b);assert_eq!(out[4],faults);
        println!("PRC_ABI_FACTORIAL_EXACT case={name} arm={arm} dynamic={} selected={selected} words={} handles={handles} elapsed_ns={elapsed_ns} gpu_ns={gpu_ns} physical={physical} block={block} pos={pos} sample={sample} oracle=exact",u8::from(dynamic),expected.len());
        }
    }
    RECORDS_HERE.set(None); CARRY_RANGES_HERE.set(None);
}
