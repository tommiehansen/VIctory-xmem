#[path = "freed.rs"] mod freed;
#[path = "lean_real.rs"] mod lean_real;
use lean_real::LeanReal;
use std::collections::{HashSet, BTreeSet};
use std::hint::black_box;
use std::time::Instant;

trait Real: Default {
    fn insert(&mut self, key: u64);
    fn contains(&self, key: &u64) -> bool;
    fn remove(&mut self, key: &u64);
    fn forget(&mut self, lo: u64, hi: u64) -> usize;
    fn len(&self) -> usize;
}
impl Real for HashSet<u64> {
    fn insert(&mut self, key: u64) { HashSet::insert(self,key); }
    fn contains(&self,key:&u64)->bool { HashSet::contains(self,key) }
    fn remove(&mut self,key:&u64) { HashSet::remove(self,key); }
    fn forget(&mut self,lo:u64,hi:u64)->usize {
        let n=self.len(); self.retain(|v| *v<lo || *v>=hi); n-self.len()
    }
    fn len(&self)->usize { HashSet::len(self) }
}
impl Real for BTreeSet<u64> {
    fn insert(&mut self,key:u64) { BTreeSet::insert(self,key); }
    fn contains(&self,key:&u64)->bool { BTreeSet::contains(self,key) }
    fn remove(&mut self,key:&u64) { BTreeSet::remove(self,key); }
    fn forget(&mut self,lo:u64,hi:u64)->usize {
        let keys:Vec<_>=self.range(lo..hi).copied().collect();
        let n=keys.len(); for k in keys { self.remove(&k); } n
    }
    fn len(&self)->usize { BTreeSet::len(self) }
}
impl Real for LeanReal {
    fn insert(&mut self,key:u64) { LeanReal::insert(self,key); }
    fn contains(&self,key:&u64)->bool { LeanReal::contains(self,key) }
    fn remove(&mut self,key:&u64) { LeanReal::remove(self,key); }
    fn forget(&mut self,lo:u64,hi:u64)->usize { LeanReal::forget(self,lo,hi) }
    fn len(&self)->usize { LeanReal::len(self) }
}
#[derive(Clone,Copy)]
enum Op { Copy(u64,u64), Contains(u64), Insert(u64), Remove(u64), Free(u64,u64) }
fn addr(i:u64, dispersed:bool, mixed:u8)->u64 {
    let base=if dispersed { 0x100000000 + (i*0x9e3779b9 % 100003)*0x1000000 + i*256 % 0x1000000 }
    else { 0x100000000 + i*256 };
    base+if mixed==2 || (mixed==1 && i%7==0) {i%255+1} else {0}
}
fn run<R:Real>(seed:&[u64],ops:&[Op],ignore_free:bool)->(u128,u64,usize) {
    let mut r=R::default(); for &key in seed {r.insert(key);}
    let mut digest=0u64;
    let start=Instant::now();
    for &op in ops {
        let v=match op {
            Op::Copy(src,dst)=>{let have=r.contains(&src); if have {r.insert(dst);} else {r.remove(&dst);} u64::from(have)}
            Op::Contains(k)=>u64::from(r.contains(&k)),
            Op::Insert(k)=>{r.insert(k);0}
            Op::Remove(k)=>{r.remove(&k);0}
            Op::Free(lo,hi)=>{if !ignore_free {r.forget(lo,hi);} 0},
        };
        digest=digest.rotate_left(5)^black_box(v);
    }
    (start.elapsed().as_nanos(),digest,r.len())
}
fn main(){
    println!("lean_real,scenario,block,variant,ns,digest,entries");
    for (name,n,dispersed,stream,mixed) in [
        ("hot_1k",1024,false,false,0),
        ("hot_32k",32768,false,false,0),
        ("hot_110k",110000,false,false,0),
        ("dispersed_110k",110000,true,false,0),
        ("streaming_110k",110000,false,true,0),
        ("streaming_dispersed",110000,true,true,0),
        ("mixed_110k",110000,false,false,1),
        ("streaming_mixed",110000,true,true,1),
        ("unaligned_hot",110000,true,false,2),
        ("unaligned_stream",110000,true,true,2),
    ] {
        let seed:Vec<_>=(0..n).map(|i|addr(i,dispersed,mixed)).collect();
        let mut ops=Vec::new();
        let mut state=0x9e3779b97f4a7c15u64;
        for i in 0..300000u64 {
            state^=state<<13;state^=state>>7;state^=state<<17;
            let src=addr(state%n,dispersed,mixed);
            let dst=addr((state>>17)%n,dispersed,mixed);
            match i%10 {
                0=>ops.push(Op::Insert(dst)),
                1=>ops.push(Op::Remove(dst)),
                2..=4=>ops.push(Op::Copy(src,dst)),
                _=>ops.push(Op::Contains(src))
            }
            if stream && i%128==0 {
                let base=0x8000000000+i/128*16*256;
                for k in 0..16 {ops.push(Op::Insert(base+k*256));}
                ops.push(Op::Free(base,base+16*256));
            }
        }
        run::<HashSet<u64>>(&seed,&ops,false);run::<BTreeSet<u64>>(&seed,&ops,false);run::<LeanReal>(&seed,&ops,false);
        for b in 0..8 {
            let mut rows=Vec::new();
            for arm in if b%2==0 {[0,1,2,3]} else {[3,2,1,0]} {
                let result=match arm {0=>run::<HashSet<u64>>(&seed,&ops,false),1=>run::<BTreeSet<u64>>(&seed,&ops,false),2=>run::<LeanReal>(&seed,&ops,false),_=>run::<HashSet<u64>>(&seed,&ops,true)};
                println!("lean_real,{name},{b},{},{},{},{}",["hash","tree","paged_hash","hash_no_free"][arm],result.0,result.1,result.2);
                rows.push((arm,result));
            }
            let oracle=rows.iter().find(|r|r.0==0).unwrap().1;
            assert!(rows.iter().all(|r|r.1.1==oracle.1));
            assert!(rows.iter().filter(|r|r.0!=3).all(|r|r.1.2==oracle.2));
        }
    }
}
