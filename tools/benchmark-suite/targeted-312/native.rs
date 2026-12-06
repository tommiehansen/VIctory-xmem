
#[cfg(test)]
mod prc_native_ahead_bench {
    use super::*;
    use std::{hint::black_box,time::Instant};
    use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,MEM_COMMIT,MEM_RESERVE,MEM_RELEASE,PAGE_READWRITE};

    #[test]
    #[ignore = "isolated real write-watch benchmark"]
    fn native_ahead_lifecycle() {
        let pages=256usize;
        let size=pages*PAGE;
        let at=unsafe {VirtualAlloc(std::ptr::null(),size,MEM_COMMIT|MEM_RESERVE|0x20_0000,PAGE_READWRITE)} as usize;
        assert!(at!=0 && at.is_multiple_of(PAGE));
        let arm=std::env::var("PRC_312_ARM").unwrap();
        let block=std::env::var("PRC_312_BLOCK").unwrap();
        let pos=std::env::var("PRC_312_POS").unwrap();
        let reps=64usize;
        for (case,n,dirty_stride,workers) in [("small",2,4,0),("sparse",16,4,0),("dense",64,1,0),("disjoint",64,4,3),("overlap",64,4,3)] {
            let ranges:Vec<_>=(0..n).map(|p|(at+p*2*PAGE,at+(p*2+1)*PAGE)).collect();
            let other:Vec<_>=(0..workers).map(|w|if case=="overlap" {w*2+2}else{192+w}).collect();
            let mut total=0u128;
            let mut count=0usize;
            for k in 0..reps {
                ask_ahead_done();
                let (_,prior)=writes(at,at+size,false).expect("native allocation");
                let previous:std::collections::BTreeMap<_,_>=prior.into_iter().collect();
                let touched:Vec<_>=(0..n).filter(|p|(p+k)%dirty_stride==0).map(|p|p*2).collect();
                for &p in touched.iter().chain(other.iter()) {
                    unsafe {((at+p*PAGE+8) as *mut u8).write_volatile((k+1) as u8);}
                }
                let gate=std::sync::Barrier::new(workers+1);
                let answers=std::thread::scope(|s| {
                    let gate=&gate;
                    let jobs:Vec<_>=other.iter().map(|&p|s.spawn(move|| {
                        gate.wait();
                        writes(at+p*PAGE,at+(p+1)*PAGE,false).expect("worker native write-watch")
                    })).collect();
                    let timed=Instant::now();
                    gate.wait();
                    ask_ahead(black_box(&ranges));
                    let covered=journal().ahead.holds(at/PAGE,(at/PAGE)+(n-1)*2+1);
                    assert!(covered,"actual ahead publication");
                    let mut answers=Vec::new();
                    for &(start,end) in &ranges {
                        answers.extend(writes(start,end,false).expect("ahead answer").1);
                    }
                    for job in jobs {answers.extend(job.join().unwrap().1);}
                    ask_ahead_done();
                    (timed.elapsed().as_nanos(),answers)
                });
                total+=answers.0;
                let found:std::collections::BTreeSet<_>=answers.1.into_iter().filter(|(p,v)|*v>previous.get(p).copied().unwrap_or(0)).map(|(p,_)|p-at/PAGE).collect();
                let expected:std::collections::BTreeSet<_>=touched.into_iter().chain(other.iter().copied()).collect();
                assert_eq!(found,expected,"{case} iteration {k}");
                count+=expected.len();
            }
            println!("NATIVE312 case={case} arm={arm} block={block} pos={pos} reps={reps} ns={total} dirty={count} oracle=exact");
        }
        title_memory_unmapping(at,size);
        unsafe {VirtualFree(at as _,0,MEM_RELEASE);}
    }
}
