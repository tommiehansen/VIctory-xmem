
#[cfg(all(test,windows))]
mod dr53_causal_tail {
    use super::*;
    use crate::object::{This,S_OK,slot};

    #[test]
    fn relay() {
        let host=host().expect("WARP host");
        host.settle(WHY_SYNC);
        let gate:ID3D12Fence=unsafe {host.device.CreateFence(0,D3D12_FENCE_FLAG_NONE).unwrap()};
        let mut title:This=std::ptr::null();
        assert_eq!(crate::fence::create(std::ptr::null(),0,0,&crate::fence::FENCE_IIDS[0],&mut title),S_OK);
        let mut gate_value=0;
        let mut value=0;
        for (kind,signals) in [("single",1),("burst",64)] {
            let list=host.new_list().unwrap();
            let observed=std::cell::UnsafeCell::new(0u64);
            list.defer_write(observed.get().cast(),crate::queue::Written::Value(0x12345678),8);
            list.close();
            for sample in 0..144 {
                // The preceding settle has finished every relay write.
                unsafe {observed.get().write(0); }
                gate_value+=1;
                unsafe {host.queue.Wait(&gate,gate_value).unwrap();}
                let began=std::time::Instant::now();
                assert!(host.execute_own(&list)>0);
                for _ in 0..signals {
                    value+=1;
                    assert!(late_signal(title as usize,value));
                }
                let submit=began.elapsed().as_nanos();
                let landing=std::time::Instant::now();
                unsafe {gate.Signal(gate_value).unwrap();}
                host.settle(WHY_SYNC);
                let land=landing.elapsed().as_nanos();
                let total=began.elapsed().as_nanos();
                assert_eq!(crate::fence::completed(title),value);
                assert_eq!(unsafe {observed.get().read()},0x12345678);
                assert_eq!(unsafe {&*title}.owners(),1);
                if sample>=16 {println!("DR53_SAMPLE relay {kind} {submit} {land} {total}");}
            }
        }
        assert!(unsafe {host.device.GetDeviceRemovedReason()}.is_ok());
        assert_eq!(slot::<extern "system" fn(This)->u32>(title,0x10)(title),0);
    }
}
