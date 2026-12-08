
#[cfg(test)]
mod prc_host_front_lifecycle {
    use super::*;
    use std::{sync::Arc,time::Instant};
    use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};

    fn alloc(size:usize,watched:bool)->*mut u8 {
        let p=unsafe{VirtualAlloc(std::ptr::null(),size,MEM_COMMIT|MEM_RESERVE|if watched{0x20_0000}else{0},PAGE_READWRITE)}.cast::<u8>();
        assert!(!p.is_null());
        p
    }
    #[test]
    #[ignore="isolated full production HostList lifecycle"]
    fn prc_native_front_lifecycle() {
        let h=host().expect("WARP host");
        let arm=std::env::var("PRC_ARM").unwrap();
        let block=std::env::var("PRC_BLOCK").unwrap();
        let pos=std::env::var("PRC_POS").unwrap();
        let page=64usize<<10;
        let mut shadows=Vec::new();
        for i in 0..8 {
            let at=alloc(page,true);
            let out=alloc(page,false);
            unsafe{std::ptr::write_bytes(at,0x21+i as u8,page);}
            shadows.push((crate::shadow::Shadow::unbacked(at as u64,out,page as u64),at,out));
        }
        let mut generation=0u8;
        for (case,n,steps,replays,mutate) in [("small",2usize,64usize,1usize,false),("wide_once",8,512,1,false),("wide_reuse",8,512,4,false),("wide_mutate",8,512,4,true)] {
            let mut record_ns=0u128;let mut close_ns=0u128;let mut reset_ns=0u128;let mut submit_ns=0u128;let mut prep_us=0u64;let mut invalidation_ns=0u128;
            let mut hits=0;let mut misses=0;
            let lists:Vec<_>=(0..n).map(|_|h.new_list().unwrap()).collect();
            let runs:Vec<_>=lists.iter().collect();
            let reps=4;
            for k in 0..reps {
                if k!=0 {let t=Instant::now();for l in &lists{l.reset();}reset_ns+=t.elapsed().as_nanos();}
                let t=Instant::now();
                for (i,l) in lists.iter().enumerate(){
                    for j in 0..steps{
                        let (s,at,_)=&shadows[(i+j)%8];
                        let off=j*64;
                        l.defer_refresh(s,*at as usize+off,32);
                    }
                }
                record_ns+=t.elapsed().as_nanos();
                let t=Instant::now();
                for l in &lists{l.close();}
                close_ns+=t.elapsed().as_nanos();
                for l in &lists {assert!(l.deferred().cached_refresh_front().is_none(),"no close-time cache");}
                for replay in 0..replays {
                    generation=generation.wrapping_add(1);
                    for (i,(_,at,_)) in shadows.iter().enumerate(){unsafe{std::ptr::write_bytes(*at,generation.wrapping_add(i as u8),page);}}
                    if mutate && replay==1 {
                        let t=Instant::now();
                        let (s,at,_)=&shadows[0];
                        lists[0].defer_refresh(s,*at as usize+page-32,32);
                        invalidation_ns+=t.elapsed().as_nanos();
                        if arm=="enabled" {assert!(lists[0].deferred().cached_refresh_front().is_none());misses+=1;}
                    }
                    let before=SUBMISSION_US[0].load(Ordering::Relaxed);
                    let t=Instant::now();
                    h.execute(&runs);
                    submit_ns+=t.elapsed().as_nanos();
                    prep_us+=SUBMISSION_US[0].load(Ordering::Relaxed)-before;
                    for (i,l) in lists.iter().enumerate() {
                        let cached=l.deferred().cached_refresh_front().is_some();
                        let expected=arm=="enabled" && n*steps>=WIDE_PLAN_STEPS && replay>=1 && !(mutate && i==0 && replay==1);
                        assert_eq!(cached,expected,"{case}/{arm}/{replay}/{i}");
                        if cached {hits+=1;}
                    }
                    assert!(unsafe{h.fence.GetCompletedValue()}>=*h.submitted.lock().unwrap_or_else(|e|e.into_inner()));
                    for i in 0..n{
                        for j in 0..steps{
                            let idx=(i+j)%8;
                            let (_,_,out)=&shadows[idx];
                            assert_eq!(unsafe{std::slice::from_raw_parts(out.add(j*64),32)},[generation.wrapping_add(idx as u8);32]);
                        }
                    }
                    if mutate&&replay>=1{assert_eq!(unsafe{std::slice::from_raw_parts(shadows[0].2.add(page-32),32)},[generation;32]);}
                }
            }
            println!("FRONT308 arm={arm} block={block} pos={pos} case={case} reps={reps} replays={replays} record_ns={record_ns} close_ns={close_ns} reset_ns={reset_ns} submit_ns={submit_ns} prep_us={prep_us} invalidation_ns={invalidation_ns} hits={hits} misses={misses} oracle=exact");
        }
    }
}
