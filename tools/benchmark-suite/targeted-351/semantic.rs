
#[test]
#[ignore="isolated actual guest-load cluster semantics and export"]
fn mixed_vector_scalar_directory_exact() {
    use super::shader::{MEMORY_FAULTS,MEMORY_PAGES,MEMORY_READ_ONLY,SLOT_FAULTS,SLOT_MEMORY,SLOT_STRIDES,USER_MEMORY_BASE};
    use super::TEST_CLUSTER_GUEST_LOADS;
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let arm=std::env::var("PRC_ARM").unwrap();
    let enabled=arm!="off";
    let dir=std::env::var_os("PRC_EXPORT").map(std::path::PathBuf::from);
    if let Some(dir)=&dir{std::fs::create_dir_all(dir).unwrap();}
    let physical = std::env::var("PRC_SHADER_AMD").as_deref()==Ok("1");
    let host=if dir.is_none(){Some(Host::new(!physical).expect("requested host"))}else{None};
    if let Some(h)=&host {
        if physical {assert!(h.translation_caps().is_some_and(|(_,amd)|amd) && h.runs_wave32(),"physical RDNA required");}
        println!("SHADER_FAMILY_ADAPTER physical={physical} name={:?}",h.adapter_name());
    }
    let page=0x40000usize;
    let a:Vec<u32>=(0..16388u32).map(|i|0xa1000000^i.wrapping_mul(37)).collect();
    let b:Vec<u32>=(0..16392u32).map(|i|0xb2000000^i.wrapping_mul(73)).collect();
    let zero=vec![0u32;16384];
    let mut directory=vec![0u32;MEMORY_PAGES as usize*2];
    directory[page*2]=1|MEMORY_READ_ONLY;directory[page*2+1]=16;
    directory[(page+1)*2]=2|MEMORY_READ_ONLY;directory[(page+1)*2+1]=32;
    for (name,base,scalar_base) in [("aligned",0x1000u32,0x1000u32),("cross",65532,65520),("missing",0x20000,0x20000),("end_page",65024,65504),("second_page",0x11000,0x11000),("cross_missing",131068,131056)] {
        let mut words=vec![0xBE85_0380u32,0xF408_0202,0xFA00_0000];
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
        words.extend([0x7E02_02FF,0x1234_5678,0xE070_1000|1536,0x8002_0102,0xBF81_0000]);
        let native=NativeProgram{stage:HwStage::Cs,wave64:false,vgprs:16,
            layout:vec![RootParam{root:RootType::Constants,table_offset_dwords:0,sgprs:4,base_register:0,user_data:0,slot:0},RootParam{root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:4,slot:1}],
            used:vec![UsedResource{kind:ResourceType::Uav,root:RootType::Table,table_offset_dwords:0,lower_bound:0,stride:0,dwords:4,user_data:4,slot:1}],
            io:StageIo::Cs(ComputeIo{rsrc2:5<<1,threads:[32,1,1]}),code:words.iter().flat_map(|w|w.to_le_bytes()).collect()};
        let p=ir::build(&native.code,false,16).expect("IR");
        let st=structure::structure(&p).expect("structure");
        let io=io::raise(&p,&native).expect("IO");
        let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
        assert_eq!(res.scalar.iter().filter(|(_,a)|a.param==resource::MEMORY).count(),5,"all guest loads must track");
        TEST_CLUSTER_GUEST_LOADS.set(Some(enabled));
        let l=lower::lower(&lower::Parts{native:&native,p:&p,st:&st,res:&res,io:&io,inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0});
        TEST_CLUSTER_GUEST_LOADS.set(None);
        let l=l.expect("lower");
        let handles=l.nonuniform_handles;
        let shader=HostShader{stage:HwStage::Cs,dxil:l.dxil,user_data:l.user_data,samplers:l.samplers,static_samplers:vec![],root_cbvs:l.root_cbvs,root_srvs:l.root_srvs,root_uavs:l.root_uavs,root_indexed_views:res.root_indexed_views.clone(),half_views:l.half_views};
        assert!(shader.root_srvs.contains(&SLOT_MEMORY));
        assert!(shader.root_uavs.contains(&SLOT_FAULTS));
        println!("SHADER_FAMILY_ACTIVATION case={name} arm={arm} handles={handles} words={}",shader.user_data_dwords());
        if let Some(dir)=&dir{
            std::fs::write(dir.join(format!("{name}-{arm}.dxil")),&shader.dxil).unwrap();
            std::fs::write(dir.join(format!("{name}-{arm}.words")),shader.user_data_dwords().max(1).to_string()).unwrap();
            continue;
        }
        let mut ud=vec![0;shader.user_data_dwords().max(1) as usize];
        for u in &shader.user_data{ud[u.index as usize]=match u.root{RootType::Other(k) if k==USER_MEMORY_BASE=>1,RootType::Table=>0,RootType::Constants=>0,_=>panic!("unexpected binding {u:?}")};}
        let mut roots=vec![(0,Root::Constants(ud))];
        let mut slots:Vec<_>=shader.root_srvs.iter().map(|&s|(s,1)).chain(shader.root_uavs.iter().map(|&s|(s,2))).collect();slots.sort_unstable();
        assert!(shader.root_cbvs.is_empty());
        for (i,(s,k)) in slots.into_iter().enumerate(){let arg=match(s,k){(SLOT_MEMORY,1)=>Root::View{srv:true,data:directory.clone()},(SLOT_FAULTS,2)=>Root::RawUav(MEMORY_FAULTS),(SLOT_STRIDES,1)=>{let mut strides=vec![0u32;4];strides[0]=4;Root::View{srv:true,data:strides}},_=>panic!("root {s}/{k}")};roots.push((i as u32+1,arg));}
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
        let h=host.as_ref().unwrap();
        let mut dxil=shader.dxil.clone();
        if let Ok(mut v)=validator::Validator::load(validator::Validator::default_path().as_deref()){v.validate(&mut dxil).expect("DXIL validation");}
        let (root,pso)=h.compute_pipeline(&shader).expect("pipeline");
        let began = std::time::Instant::now();
        let out=h.dispatch(&root,&pso,&Dispatch{roots,views:&[View::RawUav(416),View::RawUavData(&zero),View::RawUavData(&a),View::RawUavData(&b)],samplers:&[],groups:[1,1,1]}).expect("dispatch");
        let host_ns = began.elapsed().as_nanos();
        assert_eq!(out.len(),5);
        assert_eq!(out[0],expected,"{name}/{arm}");assert_eq!(out[1],zero);assert_eq!(out[2],a);assert_eq!(out[3],b);assert_eq!(out[4],faults);
        println!("SHADER_FAMILY_EXACT case={name} arm={arm} words={} handles={handles} host_ns={host_ns} physical={physical} block={} pos={} oracle=exact",expected.len(),std::env::var("PRC_BLOCK").unwrap_or_default(),std::env::var("PRC_POS").unwrap_or_default());
    }
}
