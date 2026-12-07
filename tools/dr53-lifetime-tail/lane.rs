
#[cfg(all(test,windows))]
mod dr53_causal_tail {
    use super::*;
    use crate::object::{S_OK,slot};

    #[test]
    fn lane() {
        let host=crate::host::host().expect("WARP host");
        let mut f:This=std::ptr::null();
        assert_eq!(crate::fence::create(std::ptr::null(),0,0,&crate::fence::FENCE_IIDS[0],&mut f),S_OK);
        for kind in ["single","ready","mixed","blocked","gpu"] {
            for sample in 0..144 {
                let lane=Lane::<Job>::new();
                crate::fence::set(f,0);
                let count=if kind=="single" {1} else if kind=="gpu" {8} else {64};
                let mut expected=0;
                if kind=="mixed" || kind=="blocked" {lane.push(1,[Job::Wait(f as usize,1)]);}
                for i in 0..count {
                    if kind=="gpu" {
                        let (lists,order)=crate::list::dr23_test_barrier_recording();
                        assert_eq!(order.len(),1);
                        QUEUED.fetch_add(1,Relaxed);
                        lane.push(1+i%3,[Job::Run(1+i%3,lists,order)]);
                    } else {
                        let queue=if kind=="blocked" {1} else {2+i%4};
                        lane.push(queue,[Job::Signal(f as usize,(i+1) as u64)]);
                        expected=(i+1) as u64;
                    }
                }
                let limit=lane.lock().next;
                let began=std::time::Instant::now();
                lane.look(limit);
                if kind=="blocked" {
                    assert_eq!(crate::fence::completed(f),0);
                    crate::fence::set(f,1);
                    lane.look(limit);
                }
                let submit=began.elapsed().as_nanos();
                let landing=std::time::Instant::now();
                if kind=="gpu" {
                    crate::host::settle_for_fence();
                    assert_eq!(QUEUED.load(Relaxed),0);
                }
                let land=landing.elapsed().as_nanos();
                let total=began.elapsed().as_nanos();
                assert_eq!(crate::fence::completed(f),expected);
                let state=lane.lock();
                assert!(state.items.is_empty() && state.running.is_none());
                assert_eq!((state.runs,state.presents),(0,0));
                if sample>=16 {println!("DR53_SAMPLE lane {kind} {submit} {land} {total}");}
            }
        }
        assert!(unsafe {host.device.GetDeviceRemovedReason()}.is_ok());
        assert_eq!(slot::<extern "system" fn(This)->u32>(f,0x10)(f),0);
    }
}
