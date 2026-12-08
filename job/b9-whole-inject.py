from pathlib import Path
import sys
root=Path(sys.argv[1])
p=root/'crates/victory-gpu/src/draw.rs'
p.write_text(p.read_text()+'''
#[cfg(test)]
pub(crate) fn b9_whole_control(p: &HostPipeline, mode:u32, n:u32) -> u128 {
    use std::{hint::black_box,time::Instant};
    let mut state=State::default();
    let all=(1u64<<p.samples)-1;
    let mask=all*0x0001_0001_0001_0001;
    if mode!=0 {state.set_quad_mask(mask);}
    let run=|state:&mut State,count| {
        let start=Instant::now();
        for _ in 0..count {
            if mode==2 {state.set_quad_mask(black_box(mask));}
            let q=state.quad_pipeline(black_box(p));
            assert!(std::ptr::eq(q,p));
            black_box(q);
        }
        start.elapsed().as_nanos()
    };
    run(&mut state,100_000);
    run(&mut state,n)
}
''')
p=root/'crates/victory-gpu/src/pipeline/host.rs'
s=p.read_text()
test='''
    #[test]
    #[ignore="explicit independent unaffected sample-mask timing"]
    fn b9_whole_mask_controls() {
        let host=host().expect("WARP host");
        let dxc=dxc().expect("SDK dxc");
        let dir=tempfile::tempdir().unwrap();
        let vs=compile(&dxc,dir.path(),VS,"vs_6_6");
        let ps=compile(&dxc,dir.path(),"float main():SV_Target {return 1.0;}","ps_6_6");
        let stage=|name,stage,dxil| Arc::new(Shader {
            stage:name,hash:format!("b9-control-{name}"),material_fields:None,
            container:Vec::new(),ambient:None,probe:None,bake:false,
            translated:std::sync::OnceLock::from(Some(Translated {
                host:victory_shader::emit::HostShader {
                    stage,dxil,user_data:Vec::new(),samplers:Vec::new(),static_samplers:Vec::new(),
                    root_cbvs:Vec::new(),root_srvs:Vec::new(),root_uavs:Vec::new(),
                    root_indexed_views:Vec::new(),half_views:Vec::new(),
                },
                ray_queries:Default::default(),threads:None,used:Vec::new(),tables:crate::draw::TablePlan::new(&[],&[]),
                stores:false,writes_uav:false,stores_by_address:false,
            })),quad:std::sync::OnceLock::new(),
            COVERAGE_INIT
        });
        let shaders=[stage("vertex",victory_shader::HwStage::Vs,vs),stage("pixel",victory_shader::HwStage::Ps,ps)];
        let mut g=GraphicsState::default();
        g.depth.DepthEnable=false.into();
        g.topology=D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
        g.targets.NumRenderTargets=1;
        g.targets.RTFormats[0]=DXGI_FORMAT_R32_FLOAT;
        g.sample_mask=u32::MAX;
        for samples in [1u32,4,8] {
            g.samples=DXGI_SAMPLE_DESC{Count:samples,Quality:0};
            let p=HostPipeline::new(&shaders,Some(&g),false).expect("control PSO");
            for mode in 0..3 {
                let n=2_000_000;
                let ns=crate::draw::b9_whole_control(&p,mode,n);
                assert!(ns>0);
                println!("B9_WHOLE_CONTROL samples={samples} mode={mode} n={n} ns={ns} exact=1");
            }
        }
        unsafe {host.device.GetDeviceRemovedReason().unwrap();}
    }
'''
# Only the constructor shape differs; all timed logic is identical.
test=test.replace('COVERAGE_INIT','coverage:std::sync::OnceLock::new(),' if sys.argv[2]=='candidate' else '')
assert s.rstrip().endswith('}')
p.write_text(s.rstrip()[:-1]+test+'\n}\n')
