
#[cfg(all(test,windows))]
mod batch11_barrier_timing {
    use super::*;
    #[test]
    fn batch11_barrier_independent_timing() {
        let host=crate::host::host().expect("D3D12 host");
        let uav=crate::resource::dr20_test_uav_texture();
        let ([a,b],_heap)=crate::resource::dr20_test_alias_pair();
        let depth=crate::resource::dr20_test_barrier_texture(40,6);
        let twin=crate::resource::twin(depth).expect("ordinary depth twin");
        let kept=[uav,a,b,depth].map(|r|crate::resource::host_copy(r).unwrap());
        for (kind,one) in [
            ("global",UAV_BARRIER),
            ("uav",Barrier{kind:2,flags:0,first:uav,second:0,last:0}),
            ("alias",Barrier{kind:1,flags:0,first:a,second:b as u64,last:0}),
            ("twin",Barrier{kind:2,flags:0,first:depth,second:0,last:0}),
        ] {
            for count in [1usize,32] {
                let mut barriers=vec![one;count];
                if kind=="alias" {
                    for i in (1..count).step_by(2) {
                        barriers[i]=Barrier{kind:1,flags:0,first:b,second:a as u64,last:0};
                    }
                }
                for sample in 0..9 {
                    let mut record_ns=0u128;
                    let mut total_ns=0u128;
                    for _ in 0..32 {
                        let started=std::time::Instant::now();
                        let mut recorded=boxed(0,std::ptr::null(),false);
                        let this:This=std::ptr::from_mut(&mut *recorded).cast();
                        assert_eq!(barrier(this,count as u32,barriers.as_ptr()),0);
                        close(this);
                        record_ns+=started.elapsed().as_nanos();
                        host.execute(&[host_list(this).unwrap()]);
                        drop(recorded);
                        total_ns+=started.elapsed().as_nanos();
                    }
                    assert!(unsafe{host.device.GetDeviceRemovedReason()}.is_ok());
                    println!("BATCH11_BARRIER_TIMING kind={kind} count={count} sample={sample} record_ns={record_ns} total_ns={total_ns} exact");
                }
            }
        }
        drop(kept);
        drop(twin);
        for resource in [uav,a,b,depth] {
            assert_eq!(crate::object::slot::<extern "system" fn(This)->u32>(resource,0x10)(resource),0);
        }
    }
}
