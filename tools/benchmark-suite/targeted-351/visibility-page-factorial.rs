
#[test]
#[ignore="eight-resource visibility and guest page four-arm qualification"]
fn prc_visibility_page_factorial_exact(){
    use super::{TEST_CLUSTER_GUEST_LOADS,TEST_UNIFORM_GUEST_LOADS,TEST_REUSE_GUEST_PAGES,USER_NATIVE_RAW_SRV};
    use super::shader::{RECORDS_HERE,CARRY_RANGES_HERE,RECORDS_SPACE,RECORDS_CHUNKS,RECORD_TAG,record_range_words,
        MEMORY_PAGES,MEMORY_READ_ONLY,MEMORY_FAULTS,SLOT_MEMORY,SLOT_FAULTS,SLOT_STRIDES,USER_MEMORY_BASE};
    use super::host::Stride;
    let _one=super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
    let arm=std::env::var("PRC_ARM").unwrap();
    let (abi,enabled)=match arm.as_str(){"base"=>(false,false),"abi"=>(true,false),"shader"=>(false,true),"both"=>(true,true),_=>panic!("arm")};
    let physical=std::env::var("PRC_SHADER_AMD").as_deref()==Ok("1");
    let host=Host::new(!physical).expect("qualification adapter");
    if physical{assert_eq!(host.translation_caps(),Some((64,true)));}
    let export=std::env::var_os("PRC_EXPORT").map(std::path::PathBuf::from);
    if let Some(dir)=&export{std::fs::create_dir_all(dir).unwrap();}
    let block=std::env::var("PRC_BLOCK").unwrap_or_else(|_|"0".into());
    let pos=std::env::var("PRC_POS").unwrap_or_else(|_|"0".into());
    const LANES:u32=32;const SOURCES:u32=8;const FIELDS:u32=12;const OUT:u32=16;
    let first_view=2+RECORDS_CHUNKS;
    let memory_base=first_view+SOURCES;
    let page=0x40000usize;
    let a:Vec<u32>=(0..16388u32).map(|i|0xa1000000^i.wrapping_mul(37)).collect();
    let b:Vec<u32>=(0..16392u32).map(|i|0xb2000000^i.wrapping_mul(73)).collect();
    let zero=vec![0u32;16384];
    let mut directory=vec![0u32;MEMORY_PAGES as usize*2];
    directory[page*2]=1|MEMORY_READ_ONLY;directory[page*2+1]=16;
    directory[(page+1)*2]=2|MEMORY_READ_ONLY;directory[(page+1)*2+1]=32;
    RECORDS_HERE.set(Some(1));CARRY_RANGES_HERE.set(Some(true));
    for (case,base) in [("visibility_aligned",0x1000u32),("visibility_cross",65532),("visibility_missing",0x20000)]{
        // Reuse BTD's exact eight-SRV visibility workload, consuming all 96 fields.
        let mut words=vec![0xBE820300,0xBE830380,0xBE840301,0xBE850380];
        for i in 0..SOURCES{words.extend([0xF408_0201+(i<<8),0xFA00_0000+i*32]);}
        words.extend([0xF408_0A02,0xFA00_0000,0xBF8C_C07F]);
        for i in 0..SOURCES{for field in 0..FIELDS{
            let dst=4+i*FIELDS+field;
            words.extend([0xE030_2000+field*4,0x8002_0000+(i<<16)+(dst<<8)]);
        }}
        words.push(0xBF8C_0F70);
        for field in 0..FIELDS{let dst=4+field;for i in 1..SOURCES{
            let src=4+i*FIELDS+field;words.push((0x1D<<25)|(dst<<17)|(src<<9)|(256+dst));
        }}
        words.push(0x3406_0086);
        for field in 0..FIELDS{words.extend([0xE070_1000+field*4,0x800A_0003+((4+field)<<8)]);}
        // Additional real GFX10 guest-address loads, after all SRV results are consumed.
        words.extend([0x3404_0084,0x7E08_02FF,base,0x7E06_0284,0x4A04_0504]);
        for k in 0..4u32{words.extend([0xDC30_8000|4*k,((12+k)<<24)|0x007D_0002]);}
        words.extend([0xBF8C_0070,0x3406_0086]);
        for k in 0..4u32{words.extend([0xE070_1000+(FIELDS+k)*4,0x800A_0003+((12+k)<<8)]);}
        words.push(0xBF81_0000);
        let layout=(0..2u8).map(|slot|RootParam{root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:slot,slot}).collect();
        let mut used:Vec<_>=(0..SOURCES).map(|i|UsedResource{kind:ResourceType::Srv,root:RootType::Table,table_offset_dwords:i*8,lower_bound:0,stride:FIELDS*4,dwords:4,user_data:0,slot:0}).collect();
        used.push(UsedResource{kind:ResourceType::Uav,root:RootType::Table,table_offset_dwords:0,lower_bound:0,stride:1,dwords:4,user_data:1,slot:1});
        let native=NativeProgram{stage:HwStage::Cs,wave64:false,vgprs:128,layout,used,io:StageIo::Cs(ComputeIo{rsrc2:2<<1,threads:[LANES,1,1]}),code:words.iter().flat_map(|w|w.to_le_bytes()).collect()};
        let p=ir::build(&native.code,false,128).expect("IR");
        let st=structure::structure(&p).expect("structure");
        let io=io::raise(&p,&native).expect("IO");
        let res=resource::track(&p,&native.layout,native.stage,Some(&st)).expect("resources");
        assert_eq!(res.scalar.iter().filter(|(_,a)|a.param==resource::MEMORY).count(),4);
        TEST_CLUSTER_GUEST_LOADS.set(Some(enabled));TEST_UNIFORM_GUEST_LOADS.set(Some(enabled));TEST_REUSE_GUEST_PAGES.set(Some(enabled));
        let translate=||lower::lower(&lower::Parts{native:&native,p:&p,st:&st,res:&res,io:&io,inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0});
        let l=if abi{lower::with_native_fixed(translate)}else{translate()}.expect("lower");
        TEST_CLUSTER_GUEST_LOADS.set(None);TEST_UNIFORM_GUEST_LOADS.set(None);TEST_REUSE_GUEST_PAGES.set(None);
        let handles=l.nonuniform_handles;
        let mut shader=HostShader{stage:HwStage::Cs,dxil:l.dxil,user_data:l.user_data,samplers:l.samplers,static_samplers:vec![],root_cbvs:l.root_cbvs,root_srvs:l.root_srvs,root_uavs:l.root_uavs,root_indexed_views:res.root_indexed_views.clone(),half_views:l.half_views};
        assert_eq!(shader.user_data.iter().filter(|u|u.root==RootType::Other(USER_NATIVE_RAW_SRV)).count(),if abi{8}else{0});
        assert!(shader.root_srvs.contains(&SLOT_MEMORY)&&shader.root_uavs.contains(&SLOT_FAULTS));
        if let Ok(mut v)=validator::Validator::load(validator::Validator::default_path().as_deref()){v.validate(&mut shader.dxil).expect("DXIL validation");}
        if let Some(dir)=&export{
            std::fs::write(dir.join(format!("{case}-{arm}.dxil")),&shader.dxil).unwrap();
            std::fs::write(dir.join(format!("{case}-{arm}.words")),shader.user_data_dwords().max(1).to_string()).unwrap();
        }
        let (root,pso)=host.compute_pipeline(&shader).expect("pipeline");
        let data:Vec<Vec<u32>>=(0..SOURCES).map(|i|(0..LANES*FIELDS).map(|j|0x1234_5678u32.wrapping_add(i.wrapping_mul(0x9e37_79b9)).rotate_left((j+i)%32)^j.wrapping_mul(65599)).collect()).collect();
        let mut records=vec![0u32;((SOURCES+1)*8) as usize];
        for i in 0..SOURCES{
            let at=records.len();let bytes=LANES*FIELDS*4;
            let (tail,high)=record_range_words(7+i,11,u64::from(RECORDS_SPACE)+at as u64*4,bytes);
            let rec=i as usize*8;
            records[rec..rec+4].copy_from_slice(&[RECORD_TAG,7+i,11,(1<<31)|high]);records[rec+4..rec+8].copy_from_slice(&tail);
            records.extend_from_slice(&data[i as usize]);
        }
        let (tail,high)=record_range_words(23,11,u64::from(RECORDS_SPACE),LANES*OUT*4);
        let rec=SOURCES as usize*8;
        records[rec..rec+4].copy_from_slice(&[RECORD_TAG,23,11,(1<<31)|high]);records[rec+4..rec+8].copy_from_slice(&tail);
        let mut ud=vec![0;shader.user_data_dwords().max(1) as usize];
        for u in &shader.user_data{ud[u.index as usize]=match (u.root,u.slot){
            (RootType::Table,0)=>0,(RootType::Table,1)=>SOURCES*32,
            (RootType::Other(k),0) if k==USER_NATIVE_RAW_SRV=>first_view+u.dword/8,
            (RootType::Other(k),_) if k==USER_MEMORY_BASE=>memory_base,
            _=>panic!("unexpected root {u:?}"),
        };}
        let mut roots=vec![(0,Root::Constants(ud))];let mut slots:Vec<_>=shader.root_srvs.iter().map(|&s|(s,1)).chain(shader.root_uavs.iter().map(|&s|(s,2))).collect();slots.sort_unstable();
        assert!(shader.root_cbvs.is_empty());
        for (i,(s,k)) in slots.into_iter().enumerate(){let arg=match(s,k){
            (SLOT_MEMORY,1)=>Root::View{srv:true,data:directory.clone()},(SLOT_FAULTS,2)=>Root::RawUav(MEMORY_FAULTS),
            (SLOT_STRIDES,1)=>Root::View{srv:true,data:vec![FIELDS*4;32]},_=>panic!("root {s}/{k}")};roots.push((i as u32+1,arg));}
        let mut views:Vec<_>=(0..memory_base+3).map(|_|View::NullTexture).collect();
        views[1]=View::Buffer{data:&records,stride:Stride::Raw};
        views[(1+RECORDS_CHUNKS) as usize]=View::RawUav(LANES*OUT);
        for i in 0..SOURCES{views[(first_view+i) as usize]=View::Buffer{data:&data[i as usize],stride:Stride::Raw};}
        views[memory_base as usize]=View::RawUavData(&zero);views[(memory_base+1) as usize]=View::RawUavData(&a);views[(memory_base+2) as usize]=View::RawUavData(&b);
        let mut expected=vec![0u32;(LANES*OUT) as usize];let mut faults=vec![0u32;MEMORY_FAULTS as usize];
        for lane in 0..LANES{
            for field in 0..FIELDS{expected[(lane*OUT+field) as usize]=data.iter().map(|v|v[(lane*FIELDS+field) as usize]).fold(0,|a,b|a^b);}
            for k in 0..4u32{
                let at=base+lane*16+4*k;let within=(at&65535) as usize/4;let pg=page+(at>>16) as usize;
                expected[(lane*OUT+FIELDS+k) as usize]=match pg-page{0=>a[within+4],1=>b[within+8],_=>{faults[pg%(MEMORY_FAULTS as usize-1)+1]=pg as u32;0}};
            }
        }
        let dispatch=Dispatch{roots,views:&views,samplers:&[],groups:[1,1,1]};
        for sample in 0..5{
            let begin=std::time::Instant::now();
            let (out,gpu_ns)=host.dispatch_measured(&root,&pso,&dispatch,true).expect("dispatch");
            let elapsed_ns=begin.elapsed().as_nanos();
            assert_eq!(out.len(),5);
            assert_eq!(out[0],expected,"{case}/{arm}");assert_eq!(out[1],zero);assert_eq!(out[2],a);assert_eq!(out[3],b);assert_eq!(out[4],faults);
            println!("PRC_VISIBILITY_PAGE_EXACT case={case} arm={arm} words={} handles={handles} elapsed_ns={elapsed_ns} gpu_ns={gpu_ns} physical={physical} block={block} pos={pos} sample={sample} oracle=exact",expected.len());
        }
    }
    RECORDS_HERE.set(None);CARRY_RANGES_HERE.set(None);
}
