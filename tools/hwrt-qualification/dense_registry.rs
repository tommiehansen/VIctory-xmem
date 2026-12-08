// Diagnostic only. Compare exact source registry with a dense-value prototype.
#[path="../../crates/victory-gpu/src/hwrt/freed.rs"]
mod freed;
use freed::{AddressMap, Spans};
#[path="freed_directory.rs"]
mod candidate;
use std::{collections::HashMap, hint::black_box, time::Instant};

#[derive(Default)]
struct Dense {
    slots: Vec<(u64,u64)>,
    index: HashMap<u64,usize>,
}
impl Dense {
    fn insert(&mut self, key:u64, value:u64) -> Option<u64> {
        if let Some(&i)=self.index.get(&key) {
            return Some(std::mem::replace(&mut self.slots[i].1,value));
        }
        let i=self.slots.len();
        self.index.insert(key,i);
        self.slots.push((key,value));
        None
    }
    fn get(&self,key:u64)->Option<u64> {
        self.index.get(&key).map(|&i| self.slots[i].1)
    }
    fn remove(&mut self,key:u64)->Option<u64> {
        let i=self.index.remove(&key)?;
        let (_,v)=self.slots.swap_remove(i);
        if i<self.slots.len() {
            *self.index.get_mut(&self.slots[i].0).unwrap()=i;
        }
        Some(v)
    }
    fn invalidate(&mut self,lo:u64,hi:u64)->usize {
        let mut i=0;
        let mut removed=0;
        while i<self.slots.len() {
            let k=self.slots[i].0;
            if lo<=k && k<hi {
                self.remove(k).unwrap();
                removed+=1;
            } else { i+=1; }
        }
        removed
    }
}
enum Registry { Original(AddressMap<u64,u64>), Dense(Dense), Candidate(candidate::AddressMap<u64,u64>) }
impl Registry {
    fn new(arm:u8)->Self {
        if arm==3 { Self::Candidate(candidate::AddressMap::new(true)) }
        else if arm==2 { Self::Dense(Dense::default()) }
        else { Self::Original(AddressMap::new(arm==1)) }
    }
    fn insert(&mut self,k:u64,v:u64)->Option<u64> { match self {
        Self::Original(m)=>m.insert(k,v), Self::Dense(m)=>m.insert(k,v), Self::Candidate(m)=>m.insert(k,v)
    }}
    fn get(&self,k:u64)->Option<u64> { match self {
        Self::Original(m)=>m.get(&k).copied(), Self::Dense(m)=>m.get(k), Self::Candidate(m)=>m.get(&k).copied()
    }}
    fn invalidate(&mut self,lo:u64,hi:u64)->usize { match self {
        Self::Original(m)=>m.invalidate(&Spans::One((lo,hi)),|_,_,_|{}),
        Self::Dense(m)=>m.invalidate(lo,hi), Self::Candidate(m)=>m.invalidate(&candidate::Spans::One((lo,hi)),|_,_,_|{})
    }}
    fn visit(&self,mut f:impl FnMut(u64,u64)) { match self {
        Self::Original(m)=>m.visit(|&k,&v| f(k,v)),
        Self::Dense(m)=>for &(k,v) in &m.slots {f(k,v)},
        Self::Candidate(m)=>m.visit(|&k,&v| f(k,v))
    }}
    fn len(&self)->usize { match self {
        Self::Original(m)=>m.len(), Self::Dense(m)=>m.slots.len(), Self::Candidate(m)=>m.len()
    }}
}
fn addr(i:u64,shape:u8)->u64 {
    match shape {
        0=>(i/3)*65536+(i%3)*256,
        1=>((i*104729)&((1<<20)-1))<<20,
        _=>(i/3)*65*(1<<20)+(i%3)*256,
    }
}
fn run(arm:u8,shape:u8,work:u8,n:u64)->(u128,u64) {
    let mut m=Registry::new(arm);
    for i in 0..n { assert_eq!(m.insert(addr(i,shape),i),None); }
    let mut sum=0u64;
    let lo=addr(n/4,shape);
    let hi=addr(n/2,shape);
    let (lo,hi)=(lo.min(hi),lo.max(hi));
    let before=Instant::now();
    match work {
        0=>m.visit(|k,v|sum=sum.wrapping_add(black_box(k^v))),
        1=>for i in 0..256 {sum=sum.wrapping_add(black_box(m.get(black_box(addr(i,shape))).unwrap()));},
        2=>for i in 0..256 {sum=sum.wrapping_add(black_box(m.insert(addr(i,shape),i+1).unwrap()));},
        3=>{sum=black_box(m.invalidate(lo,hi)) as u64;},
        4=>{sum=black_box(m.invalidate(addr(1,shape),addr(1,shape)+1)) as u64;},
        _=>unreachable!(),
    }
    let ns=before.elapsed().as_nanos();
    let mut exact=0u64;
    let mut count=0usize;
    for i in 0..n {
        let k=addr(i,shape);
        let gone=work==3&&lo<=k&&k<hi || work==4&&i==1;
        let v=if gone {None} else {Some(i+u64::from(work==2&&i<256))};
        assert_eq!(m.get(k),v);
        if let Some(v)=v {count+=1;exact=exact.wrapping_add(k^v);}
    }
    let mut actual=0u64;
    m.visit(|k,v|actual=actual.wrapping_add(k^v));
    assert_eq!(actual,exact);
    assert_eq!(m.len(),count);
    match work {
        0=>assert_eq!(sum,exact),
        1|2=>assert_eq!(sum,(0..256u64).sum()),
        3|4=>assert_eq!(sum,n-count as u64),
        _=>unreachable!(),
    }
    (ns,exact^sum)
}
fn main(){
    for shape in 0..3 {
        for work in 0..5 {
            for n in [1024,12288] {
                for arm in 0..4 {black_box(run(arm,shape,work,n));}
                for block in 0..12 {
                    let order=match block%4 {0=>[0,1,2,3,3,2,1,0],1=>[1,2,3,0,0,3,2,1],2=>[2,3,0,1,1,0,3,2],_=>[3,0,1,2,2,1,0,3]};
                    for arm in order {
                        let (ns,digest)=run(arm,shape,work,n);
                        println!("DENSE,{shape},{work},{n},{block},{arm},{ns},{digest}");
                    }
                }
            }
        }
    }
}
