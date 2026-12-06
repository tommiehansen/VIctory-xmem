#[path = "freed.rs"] mod freed;
#[path = "meshlet_cache.rs"] mod meshlet_cache;
use freed::{AddressMap, Spans};
use meshlet_cache::{MeshletCache, BUDGET};
use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

type Key = (u64,u32,bool);
const BLOCK:u64=64<<10;
const HOT:u64=2048;
#[derive(Clone, Copy)]
enum Step { Read(u64,u64,u64), Free(u64,u64), Sweep(u64) }

fn key(i:u64)->Key {(0x100000+i*256,12,false)}
fn value(i:u64)->u64 {i.wrapping_mul(0x9e3779b97f4a7c15)}
fn width(i:u64,large:bool)->u64 { if large {[4096,32768,65536,98304][i as usize%4]} else {[256,768,1536,4096,8192][i as usize%5]} }

#[derive(Default)]
struct ModelUploads { next:u64, current:u64, used:u64, allocations:u64 }
impl ModelUploads {
    fn alloc(&mut self,width:u64)->(Option<u64>,u64) {
        if width>=BLOCK {self.next+=1;self.allocations+=1;return (None,width.next_multiple_of(BLOCK));}
        if self.current==0||self.used+width>BLOCK {self.next+=1;self.allocations+=1;self.current=self.next;self.used=0;}
        self.used+=width;
        (Some(self.current),BLOCK)
    }
}

fn workload(stream:bool,large:bool)->Vec<Step> {
    let mut ops=Vec::new();
    if !stream {
        for i in 0..250000u64 {let k=i%HOT;ops.push(Step::Read(k,i/100,width(k,large)));}
    } else {
        for lap in 0..3u64 {
            for i in 0..8192u64 {
                let t=lap*120000+i*10;
                let hot=i%HOT;let cold=HOT+lap*8192+i;
                ops.push(Step::Read(hot,t,width(hot,large)));
                ops.push(Step::Read(cold,t,width(cold,large)));
                if i%512==0 {ops.push(Step::Sweep(t));}
            }
            let lo=key(HOT+lap*8192).0;
            ops.push(Step::Free(lo,lo+1024*256));
            ops.push(Step::Sweep((lap+1)*120000));
        }
    }
    ops
}

#[derive(Debug)]
struct Row { ns:u128,digest:u64,peak:u64,final_bytes:u64,misses:u64,allocations:u64 }
fn run(ops:&[Step],arm:u8)->Row {
    let mut original:AddressMap<Key,Arc<(u64,u64)>>=AddressMap::new(true);
    let mut cache=if arm==2 {MeshletCache::new_packed(true,BUDGET)} else {MeshletCache::new(true,BUDGET)};
    let mut uploads=ModelUploads::default();
    let (mut digest,mut peak,mut live,mut misses,mut allocations)=(0u64,0u64,0u64,0u64,0u64);
    let start=Instant::now();
    for &op in ops {
        match op {
            Step::Read(i,now,width)=>{
                let k=key(i);
                let v=if arm==0 {
                    match original.get(&k) {
                        Some(v)=>v.0,
                        None=>{
                            let v=value(i);let charge=width.next_multiple_of(BLOCK);
                            original.insert(k,Arc::new((v,charge)));live+=charge;peak=peak.max(live);
                            misses+=1;allocations+=1;v
                        }
                    }
                } else {
                    match (if arm==2 {cache.get_packed(&k)} else {cache.get(&k,now)}).copied() {
                        Some(v)=>v,
                        None=>{
                            let v=value(i);misses+=1;
                            if arm==1 {cache.insert(k,v,width.next_multiple_of(BLOCK),now);allocations+=1;}
                            else {let (group,charge)=uploads.alloc(width);cache.insert_packed(k,v,group,charge);}
                            v
                        }
                    }
                };
                digest=digest.rotate_left(5)^black_box(v);
            }
            Step::Free(lo,hi)=>{
                let spans=Spans::One((lo,hi));
                if arm==0 {original.invalidate(&spans,|_,v,_|live-=v.1);}
                else {cache.invalidate(&spans);}
            }
            Step::Sweep(now)=>{if arm==1 {cache.trim_idle(now);}}
        }
    }
    let ns=start.elapsed().as_nanos();
    if arm!=0 {let s=cache.stats();peak=s.peak;live=s.bytes;}
    if arm==2 {allocations=uploads.allocations;}
    Row {ns,digest,peak,final_bytes:live,misses,allocations}
}
#[test]
fn hwrt_packed_cache_replay() {
    println!("packed_cache,scenario,block,variant,ns,digest,peak,final,misses,allocations");
    for (name,stream,large) in [("hot",false,false),("streaming",true,false),("pressure",true,true)] {
        let ops=workload(stream,large);
        for b in 0..8 {
            let mut rows=Vec::new();
            for arm in if b%2==0 {[0,1,2]} else {[2,1,0]} {
                let r=run(&ops,arm);
                println!("packed_cache,{name},{b},{},{},{},{},{},{},{}",["original","bounded","packed"][arm as usize],r.ns,r.digest,r.peak,r.final_bytes,r.misses,r.allocations);
                if arm!=0 {assert!(r.peak<=BUDGET);}
                rows.push((arm,r));
            }
            let oracle=&rows.iter().find(|r|r.0==0).unwrap().1;
            assert!(rows.iter().all(|r|r.1.digest==oracle.digest));
            if !large {
                assert_eq!(rows.iter().find(|r|r.0==2).unwrap().1.misses,oracle.misses);
            }
        }
    }
}
