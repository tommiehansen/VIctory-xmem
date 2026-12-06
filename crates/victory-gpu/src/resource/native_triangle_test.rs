use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::core::Interface;

#[test]
#[ignore = "records draws and reads the pixels back from a D3D12 device"]
fn native_triangle_selects_its_target_variant_on_each_draw() {
    use victory_shader::native::{header, primitive_header as prim};
    victory_core::logging::init("warn");
    let cache = tempfile::tempdir().unwrap();
    crate::pipeline::use_pipeline_cache(cache.path().into());
    let host = crate::host::host().expect("a D3D12 device");
    let mut regs = [0u32; 128];
    regs[prim::VS_OUT_CONFIG / 4] = 0x80;
    regs[prim::POS_FORMAT / 4] = 4;
    regs[prim::COL_FORMAT / 4] = 9;
    regs[(header::SHADER_MASK + prim::STATE_SHIFT) / 4] = 15;
    regs[(header::CB_COLOR_CONTROL + prim::STATE_SHIFT) / 4] = 0xcc0010;
    regs[(header::CB_TARGET_MASK + prim::STATE_SHIFT) / 4] = 15;
    // GFX10 merged-stage procedural triangle, one primitive indexing
    // vertices 0,1,2. Derive a full-screen triangle from the vertex ID.
    let primitive: &[u32] = &[
        0xbefc03ff, 0x1003, 0xbf900009, // m0 = 3 vertices + 1 primitive, alloc
        0x36040a81, 0x36060a82, // v2 = v5 & 1, v3 = v5 & 2
        0x7e040d02, 0x7e060d03, // convert to float
        0x100804ff, 0x40800000, 0x060808f3, // x = 4 * x - 1
        0x100a06ff, 0x40000000, 0x060a0af3, // y = 2 * y - 1
        0x7e0c02f0, 0x7e0e02f2, // z = .5, w = 1
        0x7e1202ff, 0x00200400, // v9 = triangle indices
        0xf8000941, 9, 0xf80008cf, 0x07060504, 0xbf810000,
    ];
    let pixel: &[u32] = &[0x7e0002f2, 0xf800180f, 0, 0xbf810000]; // white
    let meta = |n: usize| {
        let mut words = [0u32; 12];
        words[..5].copy_from_slice(&[2, 36, n as u32, 0x440, 0x43]);
        words
    };
    let (vs_meta, ps_meta) = (meta(primitive.len()), meta(pixel.len()));
    let mut desc = [0usize; 17];
    desc[1..3].copy_from_slice(&[regs.as_ptr() as usize, size_of_val(&regs)]);
    desc[5..9].copy_from_slice(&[
        pixel.as_ptr() as usize,
        size_of_val(pixel),
        ps_meta.as_ptr() as usize,
        size_of_val(&ps_meta),
    ]);
    desc[13..17].copy_from_slice(&[
        primitive.as_ptr() as usize,
        size_of_val(primitive),
        vs_meta.as_ptr() as usize,
        size_of_val(&vs_meta),
    ]);
    let null = std::ptr::null();
    let mut pipeline = null;
    assert_eq!(
        crate::device::native_graphics(
            desc.as_ptr() as usize,
            123,
            &crate::object::IUNKNOWN,
            &mut pipeline
        ),
        S_OK
    );
    let list = host.new_list().unwrap();
    let mut state = crate::draw::State::default();
    // The title normally binds its visible sampler heap before drawing.
    // The extended heap description carries a null placement address.
    let heap_desc = [1u64 | (1 << 32), 1, 0, 0];
    let mut heap = null;
    assert_eq!(
        crate::descriptor::create_heap(
            null,
            heap_desc.as_ptr().cast(),
            &crate::object::IUNKNOWN,
            &mut heap
        ),
        S_OK
    );
    state.set_heaps(&[heap]);
    state.set_pipeline(pipeline);
    state.set_topology(&list, 4);
    state.set_viewports(
        &list,
        &[D3D12_VIEWPORT {
            Width: 4.0,
            Height: 4.0,
            MaxDepth: 1.0,
            ..Default::default()
        }],
    );
    state.set_scissors(
        &list,
        &[RECT {
            left: 0,
            top: 0,
            right: 4,
            bottom: 4,
        }],
    );
    let readback = host.read_back_buffer(4096).unwrap();
    let mut resources = Vec::new();
    let mut descriptor_slot = [0u64; 16];
    let handle = descriptor_slot.as_mut_ptr() as u64;
    let mut variants = Vec::new();
    // Insert an incompatible topology between two valid uses.
    for (i, format) in [28u32, 61, 28, 28].into_iter().enumerate() {
        let mut desc = texture(4, 4, format, 1);
        desc.flags |= 1;
        let mut resource = null;
        assert_eq!(
            create_committed(
                null,
                &PROPERTIES,
                0,
                &desc,
                4,
                null.cast(),
                &RESOURCE_IIDS[0],
                &mut resource
            ),
            S_OK
        );
        resources.push(resource);
        crate::descriptor::create_rtv(null, resource, std::ptr::null(), handle);
        state.set_targets(&list, &[handle], 0);
        if i == 1 {
            // Changing the title descriptor after OMSetRenderTargets must not
            // change this draw's bound target or pipeline format.
            crate::descriptor::create_rtv(null, resources[0], std::ptr::null(), handle);
        }
        let target = host_resource(resource).unwrap();
        let rtv = host.rtv(Some(target), None);
        // SAFETY: target and its RTV are live and in RENDER_TARGET state.
        unsafe { list.list.ClearRenderTargetView(rtv, &[0.0; 4], None) };
        let bound = |topology| crate::pipeline::host::Bound {
            targets: vec![DXGI_FORMAT(format as i32)],
            depth: DXGI_FORMAT(0),
            samples: 1,
            topology,
        };
        if i == 2 {
            let bad = bound(0);
            assert!(crate::pipeline::host_pipeline_for_draw(pipeline, &bad).is_none());
        }
        let good = bound(4);
        let variant = crate::pipeline::host_pipeline_for_draw(pipeline, &good)
            .expect("native target pipeline");
        variants.push(variant.pso.as_raw());
        state.draw(&list, if i == 2 { 6 } else { 3 }, 1, 0, 0);
        let src = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::ManuallyDrop::new(Some(target.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            ..Default::default()
        };
        let dst = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::ManuallyDrop::new(Some(readback.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: (i * 1024) as u64,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: DXGI_FORMAT(format as i32),
                        Width: 4,
                        Height: 4,
                        Depth: 1,
                        RowPitch: 256,
                    },
                },
            },
        };
        // SAFETY: the source is a live render target, and each aligned
        // footprint fits in a distinct 1024-byte portion of the readback.
        unsafe {
            list.list.ResourceBarrier(&[crate::host::transition(
                target,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )]);
            list.list.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
        }
        let (mut src, mut dst) = (src, dst);
        // SAFETY: release exactly the temporary COM clones above.
        unsafe {
            std::mem::ManuallyDrop::drop(&mut src.pResource);
            std::mem::ManuallyDrop::drop(&mut dst.pResource);
        }
    }
    list.close();
    host.execute(&[&list]);
    assert_ne!(variants[0], variants[1]);
    assert_eq!(variants[0], variants[2]);
    assert_eq!(variants[0], variants[3]);
    let mut mapped = std::ptr::null_mut();
    // SAFETY: execute waits for the readback fence; only initialized pixels are inspected.
    unsafe {
        readback.Map(0, None, Some(&mut mapped)).unwrap();
        for (i, stride) in [4, 1, 4, 4].into_iter().enumerate() {
            for y in 0..4 {
                for x in 0..4 {
                    assert_eq!(
                        *mapped.cast::<u8>().add(i * 1024 + y * 256 + x * stride),
                        if i == 2 { 0 } else { 255 },
                        "draw {i}, pixel {x},{y}"
                    );
                }
            }
        }
        readback.Unmap(0, None);
    }
    drop(list);
    for resource in resources {
        slot::<Release>(resource, 0x10)(resource);
    }
    slot::<Release>(heap, 0x10)(heap);
    slot::<Release>(pipeline, 0x10)(pipeline);
}


/// Synthetic guest command/resource stream through the actual eager list
/// translation path. Not a captured title frame or a physical RT benchmark.
#[test]
#[ignore = "guest workload replay requires a D3D12 adapter"]
fn prc_guest_geometry_stream_replay() {
    use victory_shader::native::{header, primitive_header as prim};
    victory_core::logging::init("warn");
    let cache = tempfile::tempdir().unwrap();
    crate::pipeline::use_pipeline_cache(cache.path().into());
    let host = crate::host::host().expect("a D3D12 device");
    let mut regs = [0u32; 128];
    regs[prim::VS_OUT_CONFIG / 4] = 0x80;
    regs[prim::POS_FORMAT / 4] = 4;
    regs[prim::COL_FORMAT / 4] = 9;
    regs[(header::SHADER_MASK + prim::STATE_SHIFT) / 4] = 15;
    regs[(header::CB_COLOR_CONTROL + prim::STATE_SHIFT) / 4] = 0xcc0010;
    regs[(header::CB_TARGET_MASK + prim::STATE_SHIFT) / 4] = 15;
    // GFX10 merged-stage procedural triangle, one primitive indexing
    // vertices 0,1,2. Derive a full-screen triangle from the vertex ID.
    let primitive: &[u32] = &[
        0xbefc03ff, 0x1003, 0xbf900009, // m0 = 3 vertices + 1 primitive, alloc
        0x36040a81, 0x36060a82, // v2 = v5 & 1, v3 = v5 & 2
        0x7e040d02, 0x7e060d03, // convert to float
        0x100804ff, 0x40800000, 0x060808f3, // x = 4 * x - 1
        0x100a06ff, 0x40000000, 0x060a0af3, // y = 2 * y - 1
        0x7e0c02f0, 0x7e0e02f2, // z = .5, w = 1
        0x7e1202ff, 0x00200400, // v9 = triangle indices
        0xf8000941, 9, 0xf80008cf, 0x07060504, 0xbf810000,
    ];
    let pixel: &[u32] = &[0x7e0002f2, 0xf800180f, 0, 0xbf810000]; // white
    let meta = |n: usize| {
        let mut words = [0u32; 12];
        words[..5].copy_from_slice(&[2, 36, n as u32, 0x440, 0x43]);
        words
    };
    let (vs_meta, ps_meta) = (meta(primitive.len()), meta(pixel.len()));
    let mut desc = [0usize; 17];
    desc[1..3].copy_from_slice(&[regs.as_ptr() as usize, size_of_val(&regs)]);
    desc[5..9].copy_from_slice(&[
        pixel.as_ptr() as usize,
        size_of_val(pixel),
        ps_meta.as_ptr() as usize,
        size_of_val(&ps_meta),
    ]);
    desc[13..17].copy_from_slice(&[
        primitive.as_ptr() as usize,
        size_of_val(primitive),
        vs_meta.as_ptr() as usize,
        size_of_val(&vs_meta),
    ]);
    let null = std::ptr::null();
    let mut pipeline = null;
    assert_eq!(
        crate::device::native_graphics(
            desc.as_ptr() as usize,
            123,
            &crate::object::IUNKNOWN,
            &mut pipeline
        ),
        S_OK
    );

    let thin=std::env::var("PRC_REPLAY_THIN").as_deref()==Ok("1");
    let mode=if thin{"thin"}else{"eager"};
    let mut allocator=null;let mut queue=null;let mut fence=null;
    if thin {
        assert_eq!(crate::list::create_allocator(null,0,&crate::object::IUNKNOWN,&mut allocator),S_OK);
        let desc=[0u32;4];
        assert_eq!(crate::queue::create(null,desc.as_ptr().cast(),&crate::object::IUNKNOWN,&mut queue),S_OK);
        assert_eq!(crate::fence::create(null,0,0,&crate::object::IUNKNOWN,&mut fence),S_OK);
    }
    let mut fence_value=0u64;
    let physical=std::env::var("PRC_REPLAY_AMD").as_deref()==Ok("1");
    let adapter=host.adapter_id();
    if physical { assert_eq!(u32::from_le_bytes(adapter[..4].try_into().unwrap()),0x1002); }
    else { assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1")); }
    let frequency=host.prc_replay_timestamp_frequency();
    assert!(frequency>0);
    let heap_desc = [1u64 | (1 << 32), 1, 0, 0];
    let mut heap = null;
    assert_eq!(crate::descriptor::create_heap(null,heap_desc.as_ptr().cast(),&crate::object::IUNKNOWN,&mut heap),S_OK);
    const WIDTH:u32=128;
    const ROW:u32=WIDTH*4;
    const IMAGE:u64=(ROW*WIDTH) as u64;
    const PAGE:usize=65536;
    let backend=if physical{"amd"}else{"warp"};
    println!("PRC_GUEST_ADAPTER backend={backend} adapter={adapter:?} driver={} timestamp_hz={frequency}",host.driver());
    let card_replay=std::env::var("PRC_CARD_REPLAY").as_deref()==Ok("1");
    assert!(!card_replay || thin);
    let card_resources:usize=std::env::var("PRC_CARD_RESOURCES").ok().map(|x|x.parse().unwrap()).unwrap_or(2);
    let blocks:usize=std::env::var("PRC_REPLAY_BLOCKS").ok().map(|x|x.parse().unwrap()).unwrap_or(10);
    assert!((2..=32).contains(&card_resources)&&card_resources%2==0);
    assert!((2..=10).contains(&blocks));
    let card_bytes=card_resources as u64*4096;
    let only_case=std::env::var("PRC_REPLAY_CASE").ok();
    for (case,tiles,pages) in [("dense_geometry",32u32,0usize),("world_streaming",8,16)] {
        if only_case.as_deref().is_some_and(|c|c!=case){continue;}
        for block in 0..blocks {
            let begin=std::time::Instant::now();
            let make_texture=|| {
                let mut desc=texture(u64::from(WIDTH),WIDTH,28,1);
                desc.flags|=1;
                let mut resource=null;
                assert_eq!(create_committed(null,&PROPERTIES,0,&desc,4,null.cast(),&RESOURCE_IIDS[0],&mut resource),S_OK);
                resource
            };
            let source=make_texture();
            let dest=make_texture();
            let src_buf=crate::resource::test_buffer((pages.max(1)*PAGE) as u64);
            let dst_buf=crate::resource::test_buffer((pages.max(1)*PAGE) as u64);
            let (src_ptr,_)=crate::resource::buffer_bytes(src_buf).unwrap();
            let (dst_ptr,_)=crate::resource::buffer_bytes(dst_buf).unwrap();
            unsafe {
                for i in 0..pages*PAGE {src_ptr.add(i).write((i.wrapping_mul(13).wrapping_add(i/PAGE+block)) as u8);}
                std::ptr::write_bytes(dst_ptr,0xa5,pages*PAGE);
            }
            let mut slot_record=[0u64;16];
            let handle=slot_record.as_mut_ptr() as u64;
            crate::descriptor::create_rtv(null,source,std::ptr::null(),handle);
            let card=if card_replay && pages!=0 {
                let initial=host.shared_buffer(4096).unwrap();
                unsafe{std::ptr::write_bytes(initial.1,0x55,4096);}
                let list=host.new_list().unwrap();
                let mut shadows=Vec::new();
                for i in 0..card_resources{
                    let ranges=if i%2==0{vec![(128usize,384usize)]}else{vec![(16,80),(128,384),(512,1024),(1025,1031)]};
                    let shadow=crate::shadow::by_address(0x10000000+(i as u64)*65536,4096).unwrap();
                    unsafe{list.list.CopyBufferRegion(&shadow.buffer,0,&initial.0,0,4096);}
                    let mut data=vec![0u8;4096];
                    for (n,b) in data.iter_mut().enumerate(){*b=(n*17+block+3+i*31) as u8;}
                    let mut expected=vec![0x55u8;4096];
                    for &(a,b) in &ranges{expected[a..b].copy_from_slice(&data[a..b]);}
                    shadows.push((shadow,expected,ranges,data));
                }
                // Initialize before publishing dirty bytes: Host::execute itself drains card_dirty.
                list.close();host.execute(&[&list]);
                Some(shadows.into_iter().map(|(shadow,expected,ranges,data)|{
                    shadow.prc_test_card_write(&ranges,&data);
                    (shadow,expected)
                }).collect::<Vec<_>>())
            }else{None};
            let readback=host.read_back_buffer(IMAGE+32+if card.is_some(){card_bytes}else{0}).unwrap();
            let mut queries:Option<ID3D12QueryHeap>=None;
            unsafe {host.device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC{Type:D3D12_QUERY_HEAP_TYPE_TIMESTAMP,Count:4,NodeMask:0},&mut queries).unwrap();}
            let queries=queries.unwrap();
            let guest=if thin{
                let mut guest=null;
                assert_eq!(crate::list::create_list(null,0,0,allocator,pipeline,&crate::object::IUNKNOWN,&mut guest),S_OK);
                assert!(crate::list::host_list(guest).is_none(),"must use normal thin front");
                guest
            }else{crate::list::prc_replay_eager_list(pipeline)};
            let stamp=|index|{
                let query=queries.clone();
                assert!(crate::list::external(guest,Box::new(move |list,_|{
                    unsafe{list.list.EndQuery(&query,D3D12_QUERY_TYPE_TIMESTAMP,index);}
                    false
                })));
            };
            let prepare_ns=begin.elapsed().as_nanos();
            let begin=std::time::Instant::now();
            slot::<extern "system" fn(This,u32,*const This)>(guest,0x100)(guest,1,&heap);
            slot::<extern "system" fn(This,u32)>(guest,0xa0)(guest,4);
            slot::<extern "system" fn(This,u32,*const u64,i32,*const u64)>(guest,0x190)(guest,1,&handle,0,null.cast());
            slot::<extern "system" fn(This,u64,*const [f32;4],u32,*const RECT)>(guest,0x1a0)(guest,handle,&[0.;4],0,null.cast());
            stamp(0);
            let drawn=crate::draw::drawn();
            for y in 0..tiles {
                for x in 0..tiles {
                    let viewport=D3D12_VIEWPORT{TopLeftX:(x*4) as f32,TopLeftY:(y*4) as f32,Width:4.,Height:4.,MaxDepth:1.,..Default::default()};
                    let rect=RECT{left:(x*4) as i32,top:(y*4) as i32,right:(x*4+4) as i32,bottom:(y*4+4) as i32};
                    slot::<extern "system" fn(This,u32,*const D3D12_VIEWPORT)>(guest,0xa8)(guest,1,&viewport);
                    slot::<extern "system" fn(This,u32,*const RECT)>(guest,0xb0)(guest,1,&rect);
                    slot::<extern "system" fn(This,u32,u32,u32,u32)>(guest,0x60)(guest,3,1,0,0);
                }
            }

            stamp(1);
            for i in 0..pages {
                let offset=(i*PAGE) as u64;
                slot::<extern "system" fn(This,This,u64,This,u64,u64)>(guest,0x78)(guest,dst_buf,offset,src_buf,offset,PAGE as u64);
            }
            stamp(2);
            slot::<extern "system" fn(This,This,This)>(guest,0x88)(guest,dest,source);
            stamp(3);
            let dest_id=dest as usize;
            let card_buffers=card.as_ref().map(|shadows|shadows.iter().map(|(s,_)|s.buffer.clone()).collect::<Vec<_>>()).unwrap_or_default();
            let readback_copy=readback.clone();let queries_copy=queries.clone();
            assert!(crate::list::external(guest,Box::new(move |list,_|{
            let dest=dest_id as This;
            let readback=readback_copy;let queries=queries_copy;
            crate::list::ensure_state(list,dest,D3D12_RESOURCE_STATE_COPY_SOURCE.0 as u32);
            let target=host_resource(dest).expect("copied render target");
            let mut from=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::ManuallyDrop::new(Some(target.clone())),Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,..Default::default()};
            let mut to=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::ManuallyDrop::new(Some(readback.clone())),Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:D3D12_PLACED_SUBRESOURCE_FOOTPRINT{Offset:0,Footprint:D3D12_SUBRESOURCE_FOOTPRINT{Format:DXGI_FORMAT(28),Width:WIDTH,Height:WIDTH,Depth:1,RowPitch:ROW}}}};
            unsafe {
                list.list.CopyTextureRegion(&to,0,0,0,&from,None);
                list.list.ResolveQueryData(&queries,D3D12_QUERY_TYPE_TIMESTAMP,0,4,&readback,IMAGE);
                for (i,buffer) in card_buffers.iter().enumerate(){
                    list.list.CopyBufferRegion(&readback,IMAGE+32+i as u64*4096,buffer,0,4096);
                }
                std::mem::ManuallyDrop::drop(&mut from.pResource);std::mem::ManuallyDrop::drop(&mut to.pResource);
            }
            false
            })));
            assert_eq!(slot::<extern "system" fn(This)->HRESULT>(guest,0x48)(guest),S_OK);
            let record_ns=begin.elapsed().as_nanos();
            let begin=std::time::Instant::now();
            if thin{
                slot::<extern "system" fn(This,u32,*const This)>(queue,0x50)(queue,1,&guest);
                fence_value+=1;
                let signal_slot=if crate::device::newer(){0x80}else{0x70};
                assert_eq!(slot::<extern "system" fn(This,This,u64)->HRESULT>(queue,signal_slot)(queue,fence,fence_value),S_OK);
            }
            let enqueue_ns=begin.elapsed().as_nanos();
            if thin{
                crate::queue::before_sync();
                crate::host::settle_for_fence();
                assert_eq!(crate::fence::completed(fence),fence_value);
            }else{host.execute(&[crate::list::host_list(guest).unwrap()]);}
            let submit_wait_ns=begin.elapsed().as_nanos();
            assert_eq!(crate::draw::drawn()-drawn,u64::from(tiles*tiles),"actual host draw activation");
            let mut mapped=std::ptr::null_mut();
            let (draw_ticks,copy_ticks,span_ticks)=unsafe {
                readback.Map(0,None,Some(&mut mapped)).unwrap();
                for y in 0..WIDTH as usize {for x in 0..WIDTH as usize {
                    let expect=if x<(tiles*4) as usize && y<(tiles*4) as usize {255}else{0};
                    assert_eq!(*mapped.cast::<u8>().add(y*ROW as usize+x*4),expect,"{case} pixel {x},{y}");
                }}
                let t=std::slice::from_raw_parts(mapped.cast::<u8>().add(IMAGE as usize).cast::<u64>(),4);
                assert!(t.windows(2).all(|p|p[1]>=p[0])&&t[3]>t[0],"ordered timestamps");
                let out=(t[1]-t[0],t[3]-t[2],t[3]-t[0]);
                if let Some(shadows)=&card {
                    for (i,(_,expected)) in shadows.iter().enumerate(){
                        assert_eq!(std::slice::from_raw_parts(mapped.cast::<u8>().add(IMAGE as usize+32+i*4096),4096),expected.as_slice(),"actual card prelude bytes including untouched gaps");
                    }
                    println!("PRC_CARD_REPLAY_EXACT block={block} resources={card_resources} bytes={card_bytes}");
                }
                readback.Unmap(0,None);
                assert_eq!(std::slice::from_raw_parts(src_ptr,pages*PAGE),std::slice::from_raw_parts(dst_ptr,pages*PAGE),"streamed bytes");
                out
            };
            let begin=std::time::Instant::now();
            slot::<Release>(guest,0x10)(guest);
            for resource in [source,dest,src_buf,dst_buf] {slot::<Release>(resource,0x10)(resource);}
            drop(readback);drop(queries);
            let retire_ns=begin.elapsed().as_nanos();
            let ns=|ticks|u128::from(ticks)*1_000_000_000/u128::from(frequency);
            println!("PRC_GUEST_REPLAY backend={backend} mode={mode} case={case} block={block} draws={} copied_bytes={} prepare_ns={prepare_ns} record_ns={record_ns} enqueue_ns={enqueue_ns} submit_wait_ns={submit_wait_ns} retire_ns={retire_ns} gpu_draw_ns={} gpu_copy_ns={} gpu_span_ns={} oracle=exact",tiles*tiles,pages*PAGE,ns(draw_ticks),ns(copy_ticks),ns(span_ticks));
            if let Ok(round)=std::env::var("PRC_REPLAY_ROUND"){
                assert!(card.is_some()&&case=="world_streaming");
                let variant=std::env::var("PRC_REPLAY_VARIANT").unwrap();
                let position=std::env::var("PRC_REPLAY_POSITION").unwrap();
                let critical_ns=record_ns+submit_wait_ns;
                let total_ns=prepare_ns+critical_ns+retire_ns;
                println!("PRC_PAIRED_FRAME resources={card_resources} round={round} pos={position} variant={variant} block={block} critical_ns={critical_ns} total_ns={total_ns} submit_ns={submit_wait_ns} gpu_span_ns={} oracle=exact",ns(span_ticks));
            }
        }
    }
    if thin{for object in [fence,queue,allocator]{slot::<Release>(object,0x10)(object);}}
    slot::<Release>(heap,0x10)(heap);slot::<Release>(pipeline,0x10)(pipeline);
}
