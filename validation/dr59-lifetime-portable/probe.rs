#![allow(dead_code,unused_imports)]
use std::time::Instant;
use std::sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}};
mod lane {
    /* LANE_SOURCE */
    pub(crate) fn fixture(gpu: bool, blocked: bool, count: usize) -> Vec<(usize,u64)> {
        use super::{Probe,Shared};
        let shared=std::sync::Arc::new(Shared::default());
        let gate=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(!blocked));
        let lane=Lane::<Probe>::new();
        if blocked { lane.push(1,[Probe::wait(shared.clone(),gate.clone())]); }
        for i in 0..count {
            lane.push(1+i%3,[Probe::run(shared.clone(),i,gpu)]);
        }
        let limit=lane.lock().next;
        lane.look(limit);
        if blocked {
            assert!(shared.0.lock().unwrap().iter().all(|(i,_)|i%3!=0));
            gate.store(true,std::sync::atomic::Ordering::Release);
            lane.look(limit);
        }
        let state=lane.lock();
        assert!(state.items.is_empty() && state.running.is_none());
        assert_eq!((state.runs,state.presents),(0,0));
        drop(state);
        let done=shared.0.lock().unwrap().clone();
        assert_eq!(done.len(),count);
        for q in 0..3 {
            assert_eq!(done.iter().filter(|(i,_)|i%3==q).map(|(i,_)|*i).collect::<Vec<_>>(),(q..count).step_by(3).collect::<Vec<_>>());
        }
        done
    }
}
mod relay {
    #[derive(Debug,PartialEq,Eq)]
    struct Flight { fence:u64, slot:usize, owners:Vec<Box<usize>>, order:Vec<usize>, ranges:Vec<(usize,usize)> }
    #[derive(Debug,PartialEq,Eq)]
    enum Late { Run(Flight), Write(usize,u64,usize), Signal(usize,u64) }
    #[derive(Default)]
    struct Line { line:Vec<Late>, in_hand:Vec<(usize,u64,usize)>, settling:bool }
    /* RELAY_SOURCE */
    pub(crate) fn exact_boundaries() {
        let flight=|slot,fence|Late::Run(Flight{fence,slot,owners:vec![Box::new(slot)],order:vec![slot],ranges:vec![]});
        let mut line=Line::default();
        let mut items=Vec::new();
        line.line.push(flight(0,1));
        assert_eq!(relay_take_into(&mut line,0,&mut items),Err(1));
        assert_eq!(relay_take_into(&mut line,1,&mut items),Ok(1));
        assert!(line.line.is_empty() && items.len()==1 && line.in_hand.is_empty());
        items.clear();line.settling=false;
        line.line.extend([flight(0,2),Late::Write(0,1,8),Late::Signal(0,2),flight(1,3)]);
        assert_eq!(relay_take_into(&mut line,2,&mut items),Ok(1));
        assert_eq!(items.len(),3);
        assert_eq!(line.in_hand,[(0,1,8)]);
        assert_eq!(line.line.len(),1);
        items.clear();line.settling=false;line.in_hand.clear();
        assert_eq!(relay_take_into(&mut line,3,&mut items),Ok(1));
        assert_eq!(items.len(),1);
        assert!(line.line.is_empty());
        println!("DR59_BOUNDARIES exact singleton/blocked/partial/full");
    }
    pub(crate) struct Batch { line:Line, items:Vec<Late>, count:usize }
    impl Batch {
        pub(crate) fn new(done:&[(usize,u64)])->Self {
            let mut line=Line::default();
            for &(slot,fence) in done {
                line.line.push(Late::Run(Flight{fence,slot,owners:vec![Box::new(slot)],order:vec![slot],ranges:vec![]}));
                line.line.push(Late::Write(slot,slot as u64+1,8));
                line.line.push(Late::Signal(slot,fence));
            }
            Self{line,items:vec![],count:done.len()}
        }
        pub(crate) fn land(&mut self, completed:u64)->usize {
            let n=match relay_take_into(&mut self.line,completed,&mut self.items) {
                Ok(n)=>n, Err(target)=>{assert!(target>completed);return 0}
            };
            assert!(self.line.settling);
            assert_eq!(self.items.len(),n*3);
            assert_eq!(self.line.in_hand.len(),n);
            for (i,triplet) in self.items.chunks_exact(3).enumerate() {
                let Late::Run(f)=&triplet[0] else {panic!("run order")};
                assert!(f.fence<=completed);
                assert_eq!(*f.owners[0],f.slot);
                assert_eq!(f.order,[f.slot]);
                assert_eq!(triplet[1],Late::Write(f.slot,f.slot as u64+1,8));
                assert_eq!(triplet[2],Late::Signal(f.slot,f.fence));
                assert_eq!(self.line.in_hand[i],(f.slot,f.slot as u64+1,8));
            }
            self.items.clear();
            self.line.in_hand.clear();
            self.line.settling=false;
            self.count-=n;
            n
        }
        pub(crate) fn remaining(&self)->usize {self.count}
    }
}
unsafe extern "C" {
    fn gpu_init();
    fn gpu_begin();
    fn gpu_submit(slot:usize)->u64;
    fn gpu_complete()->u64;
    fn gpu_wait(value:u64);
    fn gpu_exact(count:usize)->u64;
    fn gpu_end();
}
#[derive(Default)]
struct Shared(Mutex<Vec<(usize,u64)>>);
struct Probe { shared:Arc<Shared>, gate:Option<Arc<AtomicBool>>, slot:usize, gpu:bool, mark:u64 }
impl Probe {
    fn wait(shared:Arc<Shared>,gate:Arc<AtomicBool>)->Self {Self{shared,gate:Some(gate),slot:0,gpu:false,mark:0}}
    fn run(shared:Arc<Shared>,slot:usize,gpu:bool)->Self {Self{shared,gate:None,slot,gpu,mark:0}}
}
impl lane::Work for Probe {
    type Ask=Arc<AtomicBool>;
    fn ask(&self)->Option<Self::Ask>{self.gate.clone()}
    fn met(ask:&Self::Ask)->bool{ask.load(Ordering::Acquire)}
    fn shows(&self)->bool{false}
    fn runs(&self)->bool{self.gate.is_none()}
    fn mark_now()->u64{1}
    fn mark_later()->u64{2}
    fn marked(&mut self,mark:u64){self.mark=mark;}
    fn go(self,forced:bool){
        assert!(!forced);
        if let Some(gate)=self.gate {assert!(gate.load(Ordering::Acquire));return}
        assert!(self.mark>=1);
        let mut done=self.shared.0.lock().unwrap();
        let value=if self.gpu {unsafe{gpu_submit(self.slot)}} else {done.len() as u64+1};
        done.push((self.slot,value));
    }
}
fn main(){
    relay::exact_boundaries();
    unsafe{gpu_init();}
    for (name,gpu,blocked,count) in [("cpu_single",false,false,1),("cpu_burst",false,false,64),("cpu_blocked",false,true,64),("gpu_ready",true,false,8),("gpu_blocked",true,true,8)] {
        for sample in 0..144 {
            if gpu {unsafe{gpu_begin();}}
            let begin=Instant::now();
            let done=lane::fixture(gpu,blocked,count);
            let submit=begin.elapsed().as_nanos();
            let mut batch=relay::Batch::new(&done);
            let landing=Instant::now();
            let first=done.first().unwrap().1;
            // Exercise the first incomplete flight and exact ordered prefix.
            assert_eq!(batch.land(first-1),0);
            let last=done.last().unwrap().1;
            if gpu {
                unsafe{gpu_wait(last);}
                assert!(unsafe{gpu_complete()}>=last);
            }
            assert_eq!(batch.land(last),count);
            assert_eq!(batch.remaining(),0);
            let land=landing.elapsed().as_nanos();
            let total=begin.elapsed().as_nanos();
            let gpu_ns=if gpu {unsafe{gpu_exact(count)}} else {0};
            if sample>=16 {println!("DR59_SAMPLE {name} {submit} {land} {total} {gpu_ns}");}
        }
        println!("DR59_EXACT {name} count={count} samples=144");
    }
    unsafe{gpu_end();}
}
