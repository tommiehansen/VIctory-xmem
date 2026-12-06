
#![allow(dead_code)]
#[path="baseline.rs"] mod baseline;
#[path="candidate.rs"] mod candidate;
use std::{hint::black_box,time::Instant};
#[repr(C)]
struct Group {kind:u32,count:u32,barriers:*const u8}
#[repr(C)]
#[derive(Clone,Copy)]
struct Texture {sync_before:u32,sync_after:u32,access_before:u32,access_after:u32,layout_before:u32,layout_after:u32,resource:u64,subresources:[u32;6],flags:u32,pad:u32}
#[repr(C)]
struct Buffer {sync_before:u32,sync_after:u32,access_before:u32,access_after:u32,resource:u64,offset:u64,size:u64}
fn main(){
    assert_eq!(size_of::<Group>(),16);
    assert_eq!(size_of::<Texture>(),64);
    assert_eq!(size_of::<Buffer>(),40);
    for n in [1usize,4,16,64] {
        for case in ["eligible","read_only","subresource","mixed","unresolved","duplicate"] {
            if n==1 && case=="duplicate"{continue;}
            let mut textures:Vec<_>=(0..n).map(|i|Texture{sync_before:128,sync_after:128,access_before:16,access_after:128,layout_before:3,layout_after:6,resource:0x10000+i as u64*256,subresources:[u32::MAX,0,0,0,0,0],flags:0,pad:0}).collect();
            if case=="read_only"{for t in &mut textures{t.access_before=128;t.layout_before=6;}}
            if case=="subresource"{textures[0].subresources=[0,1,0,1,0,1];}
            if case=="duplicate"{textures[n-1].resource=textures[0].resource;}
            let buf=Buffer{sync_before:4,sync_after:128,access_before:16,access_after:128,resource:0x800000,offset:0,size:4096};
            let mut groups=vec![Group{kind:1,count:n as u32,barriers:textures.as_ptr().cast()}];
            if case=="mixed"{groups.push(Group{kind:2,count:1,barriers:(&buf as *const Buffer).cast()});}
            let expected=if case=="read_only"{0}else if case=="mixed"{3}else{1};
            let activated=if case=="eligible"{n}else{0};
            let ptr=groups.as_ptr().cast::<u8>();
            let count=groups.len() as u32;
            let original=||unsafe{baseline::Asked::of(count,black_box(ptr)).word()};
            let enabled=|verify:bool|{
                let p=unsafe{candidate::Plan::of(count,black_box(ptr))};
                let result=candidate::scope_textures(p.global,&p.textures,true,true,|resource|{
                    if case=="unresolved" && resource==textures[n-1].resource{return None;}
                    Some((resource as usize,4,resource))
                });
                match result{
                    Ok(ops)=>{
                        // Expected independent operation sequence: one UAV->SRV transition per distinct input.
                        let mut digest=0u64;
                        if verify {for op in &ops{digest=digest.wrapping_add(op.copy);assert_eq!((op.before,op.after),(8,192));}}
                        black_box(&ops);
                        (u64::from(p.all_stages),ops.len(),digest)
                    },
                    Err(_)=>(p.fallback_asked().word(),0,0),
                }
            };
            let expected_digest=if activated>0{textures.iter().map(|t|t.resource).sum::<u64>()}else{0};
            assert_eq!(original(),expected);
            assert_eq!(enabled(true),(expected,activated,expected_digest));
            let loops=16384;
            for block in 0..8 {
                let order=if block%2==0{[0,1,1,0]}else{[1,0,0,1]};
                for (pos,arm) in order.into_iter().enumerate(){
                    let t=Instant::now();
                    let mut sum=0u64;
                    if arm==0{for _ in 0..loops{sum=sum.wrapping_add(black_box(original()));}}
                    else{for _ in 0..loops{let (w,n,d)=black_box(enabled(false));sum=sum.wrapping_add(w+n as u64+d);}}
                    let ns=t.elapsed().as_nanos();
                    assert_eq!(sum,(expected+if arm==1{activated as u64}else{0})*loops);
                    println!("BARRIER408 case={case} n={n} block={block} pos={pos} arm={arm} calls={loops} ns={ns} scoped={} global={} oracle=exact",if arm==1{activated}else{0},usize::from(expected!=0&&(arm==0||activated==0)));
                }
            }
        }
    }
}
