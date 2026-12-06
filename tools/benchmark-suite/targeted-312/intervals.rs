
use std::{sync::{Mutex,Condvar},hint::black_box,time::Instant};
fn waited<T>(_:usize,f:impl FnOnce()->T)->T{f()}
mod original {
    use super::*;
static ASKING: (Mutex<Vec<(usize, usize)>>, Condvar) = (Mutex::new(Vec::new()), Condvar::new());

/// Pages `[first, last)` held in [`ASKING`] until dropped.
struct Asking(usize, usize);

impl Asking {
    fn hold(first: usize, last: usize) -> Asking {
        let mut held = ASKING.0.lock().unwrap_or_else(|e| e.into_inner());
        if held.iter().any(|&(a, b)| a < last && first < b) {
            held = waited(0, || {
                let mut held = held;
                while held.iter().any(|&(a, b)| a < last && first < b) {
                    held = ASKING.1.wait(held).unwrap_or_else(|e| e.into_inner());
                }
                held
            });
        }
        held.push((first, last));
        Asking(first, last)
    }

    /// Everything: an asking for a whole submission.
    fn hold_all() -> Asking {
        Asking::hold(0, usize::MAX)
    }
}

impl Drop for Asking {
    fn drop(&mut self) {
        let mut held = ASKING.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = held.iter().position(|&r| r == (self.0, self.1)) {
            held.swap_remove(i);
        }
        drop(held);
        ASKING.1.notify_all();
    }
}


    pub fn hold(a:usize,b:usize)->impl Drop {Asking::hold(a,b)}
    pub fn overlaps(a:usize,b:usize)->bool {ASKING.0.lock().unwrap().iter().any(|&(x,y)|x<b&&a<y)}
}
mod candidate {
 use super::*;
 use crate::asking_ranges::AskingRanges;
static ASKING: (Mutex<AskingRanges>, Condvar) = (Mutex::new(AskingRanges::new()), Condvar::new());

/// Pages `[first, last)` held in [`ASKING`] until dropped.
struct Asking(usize, usize);

impl Asking {
    fn hold(first: usize, last: usize) -> Asking {
        let mut held = ASKING.0.lock().unwrap_or_else(|e| e.into_inner());
        if held.overlaps_range(first, last) {
            held = waited(0, || {
                let mut held = held;
                while held.overlaps_range(first, last) {
                    held = ASKING.1.wait(held).unwrap_or_else(|e| e.into_inner());
                }
                held
            });
        }
        held.insert_range(first, last);
        Asking(first, last)
    }

    /// Everything: an asking for a whole submission.
    fn hold_all() -> Asking {
        Asking::hold(0, usize::MAX)
    }
}

impl Drop for Asking {
    fn drop(&mut self) {
        let mut held = ASKING.0.lock().unwrap_or_else(|e| e.into_inner());
        held.remove_range(self.0, self.1);
        drop(held);
        ASKING.1.notify_all();
    }
}


 pub fn hold(a:usize,b:usize)->impl Drop {Asking::hold(a,b)}
 pub fn overlaps(a:usize,b:usize)->bool {ASKING.0.lock().unwrap().overlaps_range(a,b)}
}
#[path="asking_ranges.rs"] mod asking_ranges;
fn main(){
    for size in [0usize,16,256,1024] {
        for case in ["append","middle","overlap"] {
            if size==0 && case=="overlap"{continue;}
            for block in 0..8 {
                let order=if block%2==0{[0,1,1,0]}else{[1,0,0,1]};
                for (pos,arm) in order.into_iter().enumerate(){
                    macro_rules! run{($m:ident)=>{{
                        let guards:Vec<_>=(0..size).map(|i|$m::hold(i*4,i*4+1)).collect();
                        let count=32768;
                        let t=Instant::now();
                        let mut seen=0;
                        for i in 0..count {
                            let p=match case{"append"=>size*4+4,"middle"=>if size>0{(i%size)*4+2}else{2},_=>((size-1)*4)};
                            if case=="overlap"{seen+=usize::from(black_box($m::overlaps(p,p+1)));}else{drop(black_box($m::hold(p,p+1)));}
                        }
                        let ns=t.elapsed().as_nanos();
                        assert_eq!(seen,if case=="overlap"{count}else{0});
                        for i in 0..size{assert!($m::overlaps(i*4,i*4+1));assert!(!$m::overlaps(i*4+1,i*4+2));}
                        drop(guards);
                        assert!(!$m::overlaps(0,usize::MAX));
                        println!("INTERVAL312 size={size} case={case} block={block} pos={pos} arm={arm} calls={count} ns={ns} oracle=exact");
                    }}}
                    if arm==0{run!(original)}else{run!(candidate)}
                }
            }
        }
    }
}
