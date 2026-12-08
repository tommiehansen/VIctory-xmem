
#[cfg(test)]
mod b10_wrapper_qualification {
    use super::*;
    use std::{sync::atomic::{AtomicBool, Ordering::{Acquire, Release, Relaxed}}, time::Instant};
    use victory_formats::texture::{Layout, Desc, Dimension, Swizzle};
    use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC};

    struct Item {
        tiled: Vec<u8>,
        expected: Vec<u8>,
        staging: Arc<Staging>,
        upload: PreludeUpload,
        readback: ID3D12Resource,
        fp: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
        rows: u32,
        pitch: usize,
        width: u32,
        bytes: u64,
    }

    fn item(host: &crate::host::Host, width:u32, height:u32, seed:u8) -> Item {
        let layout = Layout::new(&Desc {
            dimension: Dimension::Tex2d,width,height,depth:1,mips:1,element_bytes:4,
            block:1,samples:1,swizzle:Swizzle::SW_64KB_S,
        }).unwrap();
        let d = D3D12_RESOURCE_DESC {
            Dimension:D3D12_RESOURCE_DIMENSION_TEXTURE2D,Width:width.into(),Height:height,
            DepthOrArraySize:1,MipLevels:1,Format:DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc:DXGI_SAMPLE_DESC{Count:1,Quality:0},Layout:D3D12_TEXTURE_LAYOUT_UNKNOWN,
            ..Default::default()
        };
        let heap=D3D12_HEAP_PROPERTIES{Type:D3D12_HEAP_TYPE_DEFAULT,..Default::default()};
        let mut tex:Option<ID3D12Resource>=None;
        unsafe{host.device.CreateCommittedResource(&heap,D3D12_HEAP_FLAG_NONE,&d,
            D3D12_RESOURCE_STATE_COPY_DEST,None,&mut tex).unwrap();}
        let copy=Arc::new(crate::resource::HostTexture::b10_test_texture(tex.unwrap()));
        let mut fp=Default::default(); let mut rows=0; let mut bytes=0;
        unsafe{host.device.GetCopyableFootprints(&d,0,1,0,Some(&mut fp),Some(&mut rows),None,Some(&mut bytes));}
        let pitch=fp.Footprint.RowPitch as usize;
        let mut tiled=vec![0u8;layout.size as usize];
        for(i,b)in tiled.iter_mut().enumerate(){*b=(i.wrapping_mul(131)^(i>>7))as u8^seed;}
        let mut expected=vec![0u8;pitch*rows as usize];
        layout.detile(&tiled,0,0,&mut expected,pitch,pitch*rows as usize).unwrap();
        let (buffer,data)=host.texture_staging(bytes).unwrap();
        STAGED[0].fetch_add(1,Relaxed);STAGED[1].fetch_add(bytes,Relaxed);
        let staging=Arc::new(Staging{
            buffer,base:0,_piece:None,data, CANDIDATE_STAGING
            from_recheck:Default::default(),footprints:vec![fp],rows:vec![rows],
            mips:1,first:0,level0:0,partly_first:Default::default(),valid_first:Default::default(),
            read:layout.size as usize,serial:copy.serial,holds:copy.holds.clone(),
            once:Default::default(),bytes,shape:[width,height,1,1],memory:tiled.as_ptr(),
            layout,last:Default::default(),dirty:AtomicBool::new(false),
            dirty_levels:Default::default(),uploaded:Default::default(),staged:Default::default(),
            used:Default::default(),expected:Default::default(),
        });
        let upload=PreludeUpload{staging:staging.clone(),copy,_placed:None,spared:0,valid:0,CANDIDATE_UPLOAD};
        Item{tiled,expected,staging,upload,readback:host.read_back_buffer(bytes).unwrap(),fp,rows,pitch,width,bytes}
    }

    fn run_burst(host:&crate::host::Host, shapes:&[(u32,u32)], seed:u8, physical:bool) -> (u128,u128,u64,u64,u32) {
        let mut items:Vec<_>=shapes.iter().map(|&(w,h)|item(host,w,h,seed)).collect();
        let list=host.new_list().unwrap();
        let mut heap:Option<ID3D12QueryHeap>=None;
        unsafe{host.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC{Type:D3D12_QUERY_HEAP_TYPE_TIMESTAMP,Count:2,NodeMask:0},&mut heap).unwrap();}
        let heap=heap.unwrap();
        let timestamps=host.read_back_buffer(16).unwrap();
        let hz=host.b10_detile_frequency_and_completion();
        let start=Instant::now();
        let mut levels=Vec::with_capacity(items.len());
        let mut activated=0u32;
        for x in &mut items {
            x.staging.detile_nonblank(&x.tiled,false);
            x.staging.staged.store(true,Release);
            let (_,n)=x.upload.finish_refresh().expect("new dirty staging must upload");
            CANDIDATE_ACTIVATION
            levels.push(n);
        }
        let prep=start.elapsed().as_nanos();
        unsafe{list.list.EndQuery(&heap,D3D12_QUERY_TYPE_TIMESTAMP,0);}
        for(x,&n)in items.iter().zip(&levels){
            CANDIDATE_KEEP
            x.upload.record(&list.list,n);
        }
        unsafe{
            list.list.EndQuery(&heap,D3D12_QUERY_TYPE_TIMESTAMP,1);
            list.list.ResolveQueryData(&heap,D3D12_QUERY_TYPE_TIMESTAMP,0,2,&timestamps,0);
        }
        list.close();
        let submitted_at=Instant::now();
        host.execute(&[&list]);
        let total=start.elapsed().as_nanos();
        let submit=submitted_at.elapsed().as_nanos();
        let readback_start=Instant::now();
        assert_eq!(host.b10_detile_frequency_and_completion(),hz);
        let gpu=unsafe{
            let mut p=std::ptr::null_mut();timestamps.Map(0,None,Some(&mut p)).unwrap();
            let a=std::ptr::read_volatile(p.cast::<u64>());let b=std::ptr::read_volatile(p.cast::<u64>().add(1));
            timestamps.Unmap(0,None);assert!(a>0&&b>a);((b-a)as u128*1_000_000_000/hz as u128)as u64
        };
        list.reset();
        // Full readback is a separate submission, outside all reported times.
        let rb=host.new_list().unwrap();
        let mut exact_bytes=0u64;
        for x in &mut items {
            assert!(x.upload.finish_refresh().is_none(),"clean repeat must skip");
            let tex=&x.upload.copy.texture;
            unsafe{
                let barrier=D3D12_RESOURCE_BARRIER{
                    Type:D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
                    Flags:D3D12_RESOURCE_BARRIER_FLAG_NONE,
                    Anonymous:D3D12_RESOURCE_BARRIER_0{Transition:std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER{
                        pResource:std::mem::transmute_copy(tex),
                        Subresource:D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                        StateBefore:D3D12_RESOURCE_STATE_COPY_DEST,StateAfter:D3D12_RESOURCE_STATE_COPY_SOURCE,
                    })}
                };
                rb.list.ResourceBarrier(&[barrier]);
                let to=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::transmute_copy(&x.readback),Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:x.fp}};
                let from=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::transmute_copy(tex),Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:0}};
                rb.list.CopyTextureRegion(&to,0,0,0,&from,None);
            }
        }
        rb.close();host.execute(&[&rb]);assert_eq!(host.b10_detile_frequency_and_completion(),hz);
        for x in &items {
            unsafe{
                let mut p=std::ptr::null_mut();x.readback.Map(0,None,Some(&mut p)).unwrap();
                let cached=std::slice::from_raw_parts(p.cast::<u8>(),x.bytes as usize).to_vec();
                x.readback.Unmap(0,None);
                for y in 0..x.rows as usize{
                    let off=y*x.pitch;let len=x.width as usize*4;
                    assert_eq!(&cached[off..off+len],&x.expected[off..off+len]);
                    exact_bytes+=len as u64;
                }
            }
        }
        rb.reset();
        unsafe{host.device.GetDeviceRemovedReason().unwrap();}
        let readback=readback_start.elapsed().as_nanos();
        let release_start=Instant::now();
        drop(items);
        let release=release_start.elapsed().as_nanos();
        if std::env::var_os("DEV2_PHASE_DIAGNOSTIC").is_some(){
            println!("DEV2_PHASE prep={prep} record={} submit={submit} readback={readback} release={release} gpu={gpu} exact_bytes={exact_bytes}",total.saturating_sub(prep+submit));
        }
        (prep,total,gpu,exact_bytes,activated)
    }

    #[test]
    #[ignore="explicit independent wrapper qualification"]
    fn b10_detile_wrapper_mixed() {
        let physical=std::env::var("VICTORY_GPU_DETILE_TEST_AMD").as_deref()==Ok("1");
        let host=host().unwrap();
        if physical {assert_eq!(&host.adapter_id()[..2], &[2,16]);}
        let shapes=[(1024,800),(1024,1792),(2048,1760),(2560,2560),(128,128)];
        let fallback=[(128,128)];
        let seed=std::env::var("DEV2_SEED").unwrap_or_else(|_|"19".into()).parse::<u8>().unwrap();
        let (p,t,g,b,a)=run_burst(host,&shapes,seed,physical);
        println!("DEV2_WRAPPER mixed prep={p} total={t} gpu={g} exact_bytes={b} activated={a} physical={physical}");
        let(p,t,g,b,a)=run_burst(host,&fallback,seed^0x55,physical);
        println!("DEV2_WRAPPER fallback prep={p} total={t} gpu={g} exact_bytes={b} activated={a} physical={physical}");
    }

    #[test]
    #[ignore="explicit phase diagnosis on separate process"]
    fn b10_detile_wrapper_phase_diagnostic() {
        let physical=std::env::var("VICTORY_GPU_DETILE_TEST_AMD").as_deref()==Ok("1");
        let host=host().unwrap();
        if physical {assert_eq!(&host.adapter_id()[..2], &[2,16]);}
        let shapes=[(1024,800),(1024,1792),(2048,1760),(2560,2560),(128,128)];
        let fallback=[(128,128)];
        let seed=std::env::var("DEV2_SEED").unwrap_or_else(|_|"19".into()).parse::<u8>().unwrap();
        let init=Instant::now();
        let list=host.new_list().unwrap();
        list.close();host.execute(&[&list]);list.reset();
        println!("DEV2_PHASE_WARM_INIT ns={}",init.elapsed().as_nanos());
        for (name,shape) in [("before",&fallback[..]),("mixed-first",&shapes[..]),("after-first",&fallback[..]),("mixed-repeat",&shapes[..]),("after-repeat",&fallback[..])] {
            let(p,t,g,b,a)=run_burst(host,shape,seed,physical);
            println!("DEV2_PHASE_CASE {name} prep={p} total={t} gpu={g} exact_bytes={b} activated={a} physical={physical}");
        }
        println!("DEV2_PHASE_PROBE_COMPLETE");
    }
}
