// Exact retained-scope diagnostic against the original flat HashMap path.
#[path="../../crates/victory-gpu/src/hwrt/freed.rs"]
mod freed;
use freed::{AddressMap,AddressMapExt,Gate,Spans};
use std::{collections::HashMap,hint::black_box,time::Instant};

enum Map { Old(HashMap<u64,u64>), New(AddressMap<u64,u64>) }
impl Map {
    fn new(new:bool)->Self {if new {Self::New(AddressMap::new())}else{Self::Old(HashMap::new())}}
    fn insert(&mut self,k:u64,v:u64)->Option<u64>{match self{Self::Old(m)=>m.insert(k,v),Self::New(m)=>m.insert(k,v)}}
    fn get(&self,k:u64)->Option<u64>{match self{Self::Old(m)=>m.get(&k).copied(),Self::New(m)=>m.get(&k).copied()}}
    fn remove(&mut self,k:u64)->Option<u64>{match self{Self::Old(m)=>m.remove(&k),Self::New(m)=>m.remove(&k)}}
    fn visit(&self,mut f:impl FnMut(u64,u64)){match self{Self::Old(m)=>for (&k,&v) in m {f(k,v)},Self::New(m)=>m.visit(|&k,&v|f(k,v))}}
    fn keys_in(&self,lo:u64,hi:u64)->Vec<u64>{match self{Self::Old(m)=>m.keys().copied().filter(|&k|lo<=k&&k<hi).collect(),Self::New(m)=>m.keys_in((lo,hi))}}
    fn free(&mut self,spans:&Spans){match self {
        Self::Old(m)=>for &(lo,hi) in spans.as_slice(){m.retain(|&k,_|!(lo<=k&&k<hi));},
        Self::New(m)=>{m.invalidate(spans,|_,_,_|{});}
    }}
}
fn addr(i:u64,shape:u8)->u64{match shape{
    0=>(i/3)*65536+(i%3)*256,
    1=>((i*104729)&((1<<20)-1))<<20,
    _=>(i/3)*65*(1<<20)+(i%3)*256
}}
fn run(arm:u8,shape:u8,work:u8,n:u64)->(u128,u64){
    // Arm 2 repeats the original allocation and operation as an A/A control.
    let new=arm==1;
    let count=if work>=5 {4} else {16};
    let mut maps:Vec<_>=(0..count).map(|_|{
        let mut m=Map::new(new);
        for i in 0..n {assert_eq!(m.insert(addr(i,shape),i),None);}
        m
    }).collect();
    let mut ranges=vec![];
    if work>=5{
        for j in 0..64{
            let k=addr((j*97)%n,shape);
            let width=if work==5 {1}else if work==6 {65536}else{1<<26};
            ranges.push((k,k+width));
        }
    }
    let gate=Gate::new();
    let mut sum=0u64;
    let start=Instant::now();
    for m in &mut maps{
        match work{
            0=>m.visit(|k,v|sum=sum.wrapping_add(black_box(k^v))),
            1=>for i in 0..256{sum=sum.wrapping_add(black_box(m.get(black_box(addr(i,shape))).unwrap()));},
            2=>for i in 0..256{sum=sum.wrapping_add(black_box(m.insert(addr(i,shape),i+1).unwrap()));},
            3=>for i in 0..256{sum=sum.wrapping_add(black_box(m.remove(addr(i,shape)).unwrap()));},
            4=>{let k=addr(0,shape);let ks=m.keys_in(k,k+(1<<28));sum=sum.wrapping_add(ks.into_iter().fold(0u64,u64::wrapping_add));},
            5..=7=>{
                if new {
                    for &span in &ranges{assert!(gate.gather(span));}
                    gate.flush(|spans,_|m.free(&spans));
                }else{for &span in &ranges{m.free(&Spans::One(span));}}
            }
            _=>unreachable!()
        }
    }
    let ns=start.elapsed().as_nanos();
    let mut digest=0u64;
    let mut want_sum=0u64;
    for m in &maps{
        let mut expected=0u64;
        for i in 0..n{
            let k=addr(i,shape);
            let gone=(work==3&&i<256)||(work>=5&&ranges.iter().any(|&(lo,hi)|lo<=k&&k<hi));
            let v=if gone{None}else{Some(i+u64::from(work==2&&i<256))};
            assert_eq!(m.get(k),v);
            if let Some(v)=v{expected=expected.wrapping_add(k^v);}
            match work{
                0=>want_sum=want_sum.wrapping_add(k^i),
                1..=3 if i<256=>want_sum=want_sum.wrapping_add(i),
                4 if addr(0,shape)<=k&&k<addr(0,shape)+(1<<28)=>want_sum=want_sum.wrapping_add(k),
                _=>{}
            }
        }
        let mut actual=0u64;
        m.visit(|k,v|actual=actual.wrapping_add(k^v));
        assert_eq!(actual,expected);
        digest=digest.wrapping_add(actual);
    }
    assert_eq!(sum,want_sum);
    (ns,digest^sum)
}
fn main(){
    for shape in 0..3{
        for work in 0..8{
            for n in [1024,12288]{
                for arm in 0..3{black_box(run(arm,shape,work,n));}
                for block in 0..12{
                    let order=match block%3{0=>[0,1,2,2,1,0],1=>[1,2,0,0,2,1],_=>[2,0,1,1,0,2]};
                    for arm in order{
                        let (ns,digest)=run(arm,shape,work,n);
                        println!("GATHERED,{shape},{work},{n},{block},{arm},{ns},{digest}");
                    }
                }
            }
        }
    }
}
