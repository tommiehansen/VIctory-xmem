#[path="freed.rs"] mod freed;
#[path="meshlet_cache.rs"] mod candidate;
#[path="meshlet_cache_reference.rs"] mod reference;

use freed::Spans;
use std::{hint::black_box,time::Instant};

type Key=(u64,u32,bool);
type Value=[u64;4];
fn key(i:u64)->Key {(0x100000+i*256,12,(i&1)!=0)}
fn value(i:u64)->Value {[i,i.wrapping_mul(71),!i,12]}
fn digest(d:u64,v:Value)->u64 {d.rotate_left(5)^v[0]^v[1]^v[2]^v[3]}

macro_rules! cold_arm {
    ($module:ident,$n:expr) => {{
        let n=$n;
        let start=Instant::now();
        let mut caches:Vec<_>=(0..2048).map(|_|$module::MeshletCache::<Value>::new_packed(true,$module::BUDGET)).collect();
        let setup=start.elapsed().as_nanos();
        let start=Instant::now();
        let mut d=0u64;
        for (c,cache) in caches.iter_mut().enumerate() {
            for i in 0..n {
                let id=c as u64*32+i;
                let k=key(id);
                assert!(cache.get_packed(&k).is_none());
                black_box(cache.upload_admission());
                let v=value(id);
                cache.note_small_upload(false);
                black_box(cache.insert_packed(k,v,None,64<<10));
                d=digest(d,v);
            }
        }
        let ns=start.elapsed().as_nanos();
        for (c,cache) in caches.iter().enumerate() {
            assert_eq!(cache.stats().bytes,n*(64<<10));
            assert_eq!(cache.stats().entries,n as usize);
            for i in 0..n {
                let id=c as u64*32+i;
                assert_eq!(cache.get_packed(&key(id)),Some(&value(id)));
            }
        }
        (setup,ns,d)
    }}
}
macro_rules! replay_arm {
    ($module:ident,$hot:expr) => {{
        let hot=$hot;
        let budget=if hot {512<<20} else {4<<20};
        let mut cache=$module::MeshletCache::<Value>::new_packed(true,budget);
        for i in 0..32u64 {
            cache.insert_packed(key(i),value(i),None,64<<10);
        }
        let mut d=0u64;
        let start=Instant::now();
        for i in 0..65536u64 {
            let id=if hot {i%32} else if i%2==0 {i%32} else {32+i%1024};
            let k=key(id);
            let v=if let Some(v)=cache.get_packed(&k) {*v}
                else {
                    let v=value(id);
                    black_box(cache.insert_packed(k,v,None,64<<10));
                    v
                };
            d=digest(d,black_box(v));
            if !hot && i%128==127 {
                cache.invalidate(&Spans::One((key(32+i%1024).0,key(33+i%1024).0)));
            }
        }
        let ns=start.elapsed().as_nanos();
        let s=cache.stats();
        assert!(s.peak<=budget);
        (ns,d,(s.entries,s.bytes,s.peak,s.hits,s.misses,s.evicted,s.freed,s.bypassed))
    }}
}

// Shared-block publication, replacement, mixed dedicated ownership and frees.
macro_rules! mixed_arm {
    ($module:ident) => {{
        let budget=8<<20;
        let mut cache=$module::MeshletCache::<Value>::new_packed(true,budget);
        let mut d=0u64;
        let start=Instant::now();
        for i in 0..65536u64 {
            let id=(i*17)%2048;
            let k=key(id);
            let v=value(id);
            if i%7==0 || cache.get_packed(&k).is_none() {
                let group=if id%5==0 {None} else {Some(id/16+1)};
                black_box(cache.insert_packed(k,v,group,64<<10));
            }
            d=digest(d,black_box(v));
            if i%128==127 {
                cache.invalidate(&Spans::One((key(id/8*8).0,key(id/8*8+8).0)));
            }
        }
        let ns=start.elapsed().as_nanos();
        let s=cache.stats();
        assert!(s.peak<=budget);
        let counters=(s.entries,s.bytes,s.peak,s.hits,s.misses,s.evicted,s.freed,s.bypassed);
        let visible:Vec<_>=(0..2048).map(|id|cache.get_packed(&key(id)).copied()).collect();
        (ns,d,counters,visible)
    }}
}

#[test]
fn native_mixed_admission_differential() {
    let a=mixed_arm!(reference);
    let b=mixed_arm!(candidate);
    assert_eq!((&a.1,&a.2,&a.3),(&b.1,&b.2,&b.3));
    for block in 0..16 {
        for new in if block%2==0 {[false,true,true,false]} else {[true,false,false,true]} {
            let r=if new {mixed_arm!(candidate)} else {mixed_arm!(reference)};
            assert_eq!((&r.1,&r.2,&r.3),(&a.1,&a.2,&a.3));
            println!("native_replay,mixed,{block},{new},{},{}",r.0,r.1);
        }
    }
}

// Exercise the learning/partitioned transition and dispersed flat maps,
 // including identical addresses with distinct index count and winding.
macro_rules! layout_arm {
    ($module:ident,$dispersed:expr) => {{
        let budget=512<<20;
        let mut cache=$module::MeshletCache::<Value>::new_packed(true,budget);
        let dispersed=$dispersed;
        let k=|i:u64| {
            let va=if dispersed {0x100000+(i/4)*(1<<28)} else {0x100000+(i/4)*256};
            (va,12+((i>>1)&1) as u32,(i&1)!=0)
        };
        let start=Instant::now();
        for i in 0..4096u64 {
            cache.insert_packed(k(i),value(i),Some(i/64+1),64<<10);
        }
        let mut d=0u64;
        for i in 0..65536u64 {
            let id=i.wrapping_mul(71)%4096;
            d=digest(d,*black_box(cache.get_packed(&k(id)).unwrap()));
        }
        let ns=start.elapsed().as_nanos();
        for i in (0..4096u64).step_by(128) {
            let va=k(i).0;
            cache.invalidate(&Spans::One((va,va+1)));
        }
        let s=cache.stats();
        let visible:Vec<_>=(0..4096).map(|id|cache.get_packed(&k(id)).copied()).collect();
        (ns,d,(s.entries,s.bytes,s.peak,s.hits,s.misses,s.evicted,s.freed,s.bypassed),visible)
    }}
}
#[test]
fn native_hash_layout_differential() {
    for dispersed in [false,true] {
        let a=layout_arm!(reference,dispersed);
        let b=layout_arm!(candidate,dispersed);
        assert_eq!((&a.1,&a.2,&a.3),(&b.1,&b.2,&b.3));
        for block in 0..16 {
            for new in if block%2==0 {[false,true,true,false]} else {[true,false,false,true]} {
                let r=if new {layout_arm!(candidate,dispersed)} else {layout_arm!(reference,dispersed)};
                assert_eq!((&r.1,&r.2,&r.3),(&a.1,&a.2,&a.3));
                println!("native_replay,layout_{dispersed},{block},{new},{},{}",r.0,r.1);
            }
        }
    }
}

#[test]
fn native_cold_and_pressure_differential() {
    for n in [1u64,2,16] {
        let a=cold_arm!(reference,n);let b=cold_arm!(candidate,n);
        assert_eq!(a.2,b.2);
        for block in 0..16 {
            for new in if block%2==0 {[false,true,true,false]} else {[true,false,false,true]} {
                let r=if new {cold_arm!(candidate,n)} else {cold_arm!(reference,n)};
                assert_eq!(r.2,a.2);
                println!("native_cold,{n},{block},{new},{},{},{}",r.0,r.1,r.2);
            }
        }
    }
    for hot in [true,false] {
        let a=replay_arm!(reference,hot);let b=replay_arm!(candidate,hot);
        assert_eq!((a.1,a.2),(b.1,b.2));
        for block in 0..16 {
            for new in if block%2==0 {[false,true,true,false]} else {[true,false,false,true]} {
                let r=if new {replay_arm!(candidate,hot)} else {replay_arm!(reference,hot)};
                assert_eq!((r.1,r.2),(a.1,a.2));
                println!("native_replay,{hot},{block},{new},{},{}",r.0,r.1);
            }
        }
    }
}
