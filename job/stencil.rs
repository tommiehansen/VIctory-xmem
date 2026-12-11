
    #[cfg(windows)]
    #[test]
    fn dev3_stencil_roundtrip() {
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
        use std::time::Instant;
        let host=crate::host::host().expect("required D3D12 device");
        let null=std::ptr::null();
        let source=D3D12_RESOURCE_STATE_COPY_SOURCE;
        let dest=D3D12_RESOURCE_STATE_COPY_DEST;
        let written=D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let tested=D3D12_RESOURCE_STATE_DEPTH_WRITE;
        let moved=crate::host::transition;
        let whole=|texture:&ID3D12Resource,index:u32| D3D12_TEXTURE_COPY_LOCATION {
            pResource:unsafe{std::mem::transmute_copy(texture)},
            Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:index},
        };
        let placed=|buffer:&ID3D12Resource,row:D3D12_PLACED_SUBRESOURCE_FOOTPRINT| D3D12_TEXTURE_COPY_LOCATION {
            pResource:unsafe{std::mem::transmute_copy(buffer)},
            Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:row},
        };
        for (format,family) in [(45,44),(20,19)] {
            for (mips,layers) in [(1u16,1u16),(3,2)] {
                let desc=ResourceDesc{flags:6,depth_or_array_size:layers,..texture(16,8,format,mips)};
                let mut depth=null;
                assert_eq!(create_committed(null,&PROPERTIES,0,&desc,0x10,null.cast(),&RESOURCE_IIDS[0],&mut depth),S_OK);
                let d=host_resource(depth).expect("depth");
                let twin=twin(depth).expect("stencil twin");
                let t=&twin.colour.texture;
                let (dd,td)=unsafe{(d.GetDesc(),t.GetDesc())};
                assert_eq!(dd.Format.0,family);
                assert_eq!(td.Format.0,60);
                let count=u32::from(mips)*u32::from(layers);
                let mut rows=vec![D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();count as usize];
                let mut bytes=0u64;
                unsafe{host.device.GetCopyableFootprints(&td,0,count,0,Some(rows.as_mut_ptr()),None,None,Some(&mut bytes));}
                assert!(bytes>0 && bytes<1048576);
                let (upload,data)=host.upload_buffer(bytes*2+512).unwrap();
                let zero_base=(bytes+511)&!511;
                unsafe{std::ptr::write_bytes(data,0,(bytes*2+512) as usize);}
                let expected=|i:usize,y:usize,x:usize| ((i*53+y*17+x*7)%255+1) as u8;
                for (i,r) in rows.iter().enumerate(){
                    for y in 0..r.Footprint.Height as usize {
                        for x in 0..r.Footprint.Width as usize{
                            unsafe{*data.add(r.Offset as usize+y*r.Footprint.RowPitch as usize+x)=expected(i,y,x);}
                        }
                    }
                }
                let heap=D3D12_HEAP_PROPERTIES{Type:D3D12_HEAP_TYPE_READBACK,..Default::default()};
                let rb_desc=D3D12_RESOURCE_DESC{Dimension:D3D12_RESOURCE_DIMENSION_BUFFER,Width:bytes,Height:1,DepthOrArraySize:1,MipLevels:1,SampleDesc:DXGI_SAMPLE_DESC{Count:1,Quality:0},Layout:D3D12_TEXTURE_LAYOUT_ROW_MAJOR,..Default::default()};
                let mut rb:Option<ID3D12Resource>=None;
                unsafe{host.device.CreateCommittedResource(&heap,D3D12_HEAP_FLAG_NONE,&rb_desc,dest,None,&mut rb).unwrap();}
                let rb=rb.unwrap();
                let list=host.new_list().unwrap();
                let l=&list.list;
                unsafe{
                    l.ResourceBarrier(&[moved(t,written,dest)]);
                    for (i,r) in rows.iter().enumerate(){l.CopyTextureRegion(&whole(t,i as u32),0,0,0,&placed(&upload,*r),None);}
                    l.ResourceBarrier(&[moved(t,dest,source),moved(d,tested,dest)]);
                }
                crate::host::dev3_record_stencil(l,d,&twin,false);
                unsafe{
                    l.ResourceBarrier(&[moved(t,source,dest),moved(d,dest,source)]);
                    for (i,r) in rows.iter().enumerate(){
                        let mut zero=*r;
                        zero.Offset+=zero_base;
                        l.CopyTextureRegion(&whole(t,i as u32),0,0,0,&placed(&upload,zero),None);
                    }
                }
                crate::host::dev3_record_stencil(l,d,&twin,true);
                unsafe{l.ResourceBarrier(&[moved(t,dest,source),moved(d,source,dest)]);}
                let reps=128;
                let start=Instant::now();
                for _ in 0..reps{
                    crate::host::dev3_record_stencil(l,d,&twin,false);
                    unsafe{l.ResourceBarrier(&[moved(t,source,dest),moved(d,dest,source)]);}
                    crate::host::dev3_record_stencil(l,d,&twin,true);
                    unsafe{l.ResourceBarrier(&[moved(t,dest,source),moved(d,source,dest)]);}
                }
                let ns=start.elapsed().as_nanos();
                unsafe{
                    for (i,r) in rows.iter().enumerate(){l.CopyTextureRegion(&placed(&rb,*r),0,0,0,&whole(t,i as u32),None);}
                    l.ResourceBarrier(&[moved(t,source,written),moved(d,dest,tested)]);
                }
                list.close();
                host.execute(&[&list]);
                let mut ptr=std::ptr::null_mut();
                unsafe{rb.Map(0,Some(&D3D12_RANGE{Begin:0,End:bytes as usize}),Some(&mut ptr)).unwrap();}
                let got=unsafe{std::slice::from_raw_parts(ptr.cast::<u8>(),bytes as usize)};
                for (i,r) in rows.iter().enumerate(){
                    for y in 0..r.Footprint.Height as usize {
                        for x in 0..r.Footprint.Width as usize{
                            assert_eq!(got[r.Offset as usize+y*r.Footprint.RowPitch as usize+x],expected(i,y,x),"format={format} subresource={i} x={x} y={y}");
                        }
                    }
                }
                unsafe{rb.Unmap(0,None);}
                println!("DEV3_STENCIL_EXACT format={format} mips={mips} layers={layers} subresources={count} reps={reps} ns={ns}");
            }
        }
    }
