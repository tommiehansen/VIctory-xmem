
#[cfg(test)]
mod prc_stream_lifecycle {
    use super::*;
    use std::time::Instant;
    #[test]
    #[ignore="isolated queue and real texture refresh lifecycle"]
    fn prc_native_stream_lifecycle(){
        let h=crate::host::host().expect("WARP host");
        let arm=std::env::var("PRC_ARM").unwrap();let block=std::env::var("PRC_BLOCK").unwrap();let pos=std::env::var("PRC_POS").unwrap();
        for (case,n,future,pressure) in [("sparse",64u32,4096u32,false),("burst",1024,4096,false),("pressure",128,4096,true)] {
            let start_frame=if case=="sparse"{10000}else if case=="burst"{20000}else{30000};
            let heap=crate::descriptor::host::HostHeap::new(false,n+future+32).expect("host heap");
            let mut fixtures:Vec<_>=(0..n).map(|i|crate::texture::PrcStreamStage::new((i%251+1) as u8)).collect();
            let begin=Instant::now();
            let mut stamps=Vec::new();
            for i in 0..n{stamps.push(heap.prc_stream_write(i,start_frame,start_frame));}
            for i in n..n+future{heap.prc_stream_write(i,start_frame,start_frame+10000);}
            if pressure{for i in 0..16{heap.texture_slot_held(i,stamps[i as usize]);}}
            let seed_ns=begin.elapsed().as_nanos();
            let mut frame=start_frame;let mut selected=0usize;let mut copied=0usize;let mut aged=0u64;let mut max_frame_ns=0u128;
            let mut prepare_ns=0u128;let mut submit_ns=0u128;let mut scan_ns=0u128;let mut refresh_ns=0u128;let mut limits=Vec::new();
            let mut finished=vec![false;n as usize];let mut frame_ns=Vec::new();let mut admitted_frames=0usize;
            // Process a rewritten pending generation and reject completion of its old write.
            let idx=n-1;
            let old=stamps[idx as usize];
            fixtures[idx as usize].rewrite(0xE7);
            stamps[idx as usize]=heap.prc_stream_write(idx,frame,frame);
            heap.texture_slot_done(idx,old,None);
            assert_eq!(heap.prc_stream_pending(n),n as usize);
            // current, stale, future and missing material references
            let mut wanted: Vec<(u32,u64)> = (0..idx).step_by(2).take(64)
                .map(|slot| (slot, stamps[slot as usize])).collect();
            wanted.push((idx,old));
            wanted.extend((n..n+64).map(|slot| (slot,u64::MAX)));
            wanted.extend((n+future..n+future+16).map(|slot| (slot,u64::MAX)));
            while heap.prc_stream_pending(n)>0 {
                assert!(frame-start_frame<512,"starvation");
                let room=!pressure||frame>=start_frame+3;
                let list=h.new_list().unwrap();
                let t=Instant::now();
                heap.wake_texture_stream(frame,room,&wanted);
                let enabled=adaptive_texture_stream();
                if enabled {texture_stream_present(std::time::Duration::from_micros(if frame%2==0{16_667}else{33_333}));}
                let before=Instant::now();
                let admitted=if enabled && room {let (due,stats)=heap.texture_stream_priority(frame,&wanted);admit_stream_pass(&stats,room).then_some((due,stats))}else{None};
                let (due,stats)=match admitted{Some((due,stats))=>(due,Some(stats)),None=>(heap.texture_slots_wanted(frame,4096,&wanted).0,None)};
                let on=stats.is_some();
                if pressure || case=="sparse"{assert!(!on,"unprofitable queue admitted");}
                if on {admitted_frames+=1;}
                scan_ns+=before.elapsed().as_nanos();
                let mut due=due.into_iter();
                let mut pass=stats.and_then(|s|TextureStreamPass::start(frame,s,room));
                let span=if heap.prc_stream_pending(n)>=1024{750u64}else{250};
                limits.push(pass.as_ref().map_or(span*1000,|p|p.limit));
                let mut completed=Vec::new();
                loop {
                    let before=Instant::now();let next=if on{due.next().or_else(||pass.as_mut().and_then(|p|p.next(&heap,frame,&wanted)))}else if t.elapsed().as_millis()<span as u128{due.next()}else{None};scan_ns+=before.elapsed().as_nanos();
                    let Some((slot,stamp))=next else{break;};
                    assert!(slot<n,"future slot selected");
                    let Some(lease)=heap.lease_texture(frame,slot,stamp) else{continue;};
                    assert_eq!(stamp,stamps[slot as usize]);
                    assert!(!finished[slot as usize],"duplicate refresh");
                    let before=Instant::now();
                    copied+=fixtures[slot as usize].refresh_record(&list);
                    refresh_ns+=before.elapsed().as_nanos();
                    // Completion is acknowledged after the real upload fence.
                    completed.push((slot,stamp,lease));
                    aged=aged.max(frame-start_frame);
                    selected+=1;
                }
                drop(pass);
                list.close();
                let prep=t.elapsed().as_nanos();prepare_ns+=prep;max_frame_ns=max_frame_ns.max(prep);frame_ns.push(prep);
                let before=Instant::now();
                if !completed.is_empty(){h.execute(&[&list]);}
                submit_ns+=before.elapsed().as_nanos();
                for (slot,stamp,lease) in completed {
                    fixtures[slot as usize].verify();
                    heap.texture_slot_done(slot,stamp,None);
                    drop(lease);
                    finished[slot as usize]=true;
                }
                assert_eq!(heap.prc_stream_pending(n),(n as usize)-finished.iter().filter(|&&x|x).count());
                frame+=1;
            }
            assert!(finished.iter().all(|&x|x));assert_eq!(selected,n as usize);
            assert_eq!(heap.prc_stream_pending(n+future),future as usize);
            println!("STREAM313 arm={arm} block={block} pos={pos} case={case} wanted={} selected={selected} frames={} max_age={aged} seed_ns={seed_ns} prepare_ns={prepare_ns} scan_ns={scan_ns} refresh_ns={refresh_ns} max_frame_ns={max_frame_ns} submit_ns={submit_ns} bytes={copied} budget_min={} budget_max={} admitted_frames={admitted_frames} frame_ns={frame_ns:?} oracle=exact",wanted.len(),frame-start_frame,limits.iter().min().copied().unwrap_or(0),limits.iter().max().copied().unwrap_or(0));
        }
    }
}
