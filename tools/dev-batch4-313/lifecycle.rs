
#[cfg(test)]
#[test]
#[ignore="independent full queue lifecycle"]
fn batch4_queue_lifecycle() {
    use std::{hint::black_box,time::Instant,hash::{Hash,Hasher}};
    let mut digest=std::collections::hash_map::DefaultHasher::new();
    for (count,ready) in [(64u32,8u32),(4096,4096),(27000,150),(27000,22000),(27000,0),(27000,27000)] {
        for sample in 0..4 {
            let begin=Instant::now();
            let mut q=TextureQueue::default();
            for n in 0..count {
                q.written(n,1,if n<ready {2}else{500},false);
            }
            let build=begin.elapsed().as_nanos();
            let begin=Instant::now();
            for n in (0..count).step_by(7) {
                let old=q.slots[&n].write;
                q.partly(n,old,3,512);
                q.changed(n,10,11);
                let write=q.slots[&n].write;
                q.done(n,old);
                assert_eq!(q.slots[&n].write,write);
                q.hold(n,write);
                q.defer_blank(n,write,12,1,2);
                if n%3==0 {q.done(n,write);}
            }
            q.room(12);
            let mutate=begin.elapsed().as_nanos();
            let begin=Instant::now();
            for frame in [2,3,4,10,12,13,500,501].into_iter().cycle().take(32) {
                let (due,census)=q.due_and_census(frame,true);
                let order=TextureQueue::in_order(due,1024,frame);
                black_box((&order,census));
            }
            let select=begin.elapsed().as_nanos();
            // Check order, exact census, generations and current hand-again
            // transitions outside timed work, with deterministic clock labels.
            for frame in [2,3,4,12,13,500,501] {
                let (due,census)=q.due_and_census(frame,true);
                let order=TextureQueue::in_order(due,1024,frame);
                (frame,census,&order).hash(&mut digest);
                q.handed.order=order;
                q.handed.census=census;
                q.handed.at_ms=1;
                q.handed.frame=frame;
                q.handed.max=1024;
                q.handed.since.clear();
                q.hand_again(frame+1,1024,2).hash(&mut digest);
            }
            for (slot,w) in &q.slots {
                (slot,w.write,w.written,w.due,w.looks,w.blank_looks,w.mapped).hash(&mut digest);
            }
            println!("BATCH4_QUEUE_LIFECYCLE count={count} ready={ready} sample={sample} build_ns={build} mutate_ns={mutate} select_ns={select}");
        }
    }
    println!("BATCH4_QUEUE_LIFECYCLE_ORACLE {:016x}",digest.finish());
}
