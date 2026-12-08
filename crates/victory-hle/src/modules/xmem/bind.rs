use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Open,
    Replace,
    Unchanged,
    Close,
    Empty,
}

fn mode(physical: &Physical, op: &Op) -> Mode {
    match (physical.views.get(&op.at), &op.slice) {
        (Some(existing), Some(wanted))
            if Arc::ptr_eq(&existing.section, &wanted.section)
                && existing.index == wanted.index =>
        {
            Mode::Unchanged
        }
        (Some(_), Some(_)) => Mode::Replace,
        (Some(_), None) => Mode::Close,
        (None, Some(_)) => Mode::Open,
        (None, None) => Mode::Empty,
    }
}

fn compatible(first: &Op, next: &Op, n: usize) -> bool {
    first.at.checked_add(n * PAGE) == Some(next.at)
        && match (&first.slice, &next.slice) {
            (Some(a), Some(b)) => {
                Arc::ptr_eq(&a.section, &b.section) && a.index.checked_add(n) == Some(b.index)
            }
            (None, None) => true,
            _ => false,
        }
}

fn group_runs<'a>(physical: &Physical, ops: &'a [Op]) -> Vec<(&'a [Op], Mode)> {
    let mut groups = Vec::new();
    let mut first = 0;
    while first < ops.len() {
        let kind = mode(physical, &ops[first]);
        let mut end = first + 1;
        while end < ops.len() && mode(physical, &ops[end]) == kind
            && compatible(&ops[first], &ops[end], end-first)
        { end += 1; }
        if kind != Mode::Empty && kind != Mode::Unchanged {
            groups.push((&ops[first..end],kind));
        }
        first = end;
    }
    groups
}

pub(super) fn apply(physical: &mut Physical, ops: Vec<Op>) -> bool {
    let groups=group_runs(physical,&ops);
    if groups.is_empty() {
        return true;
    }

    // Phase 1: unmap/clear watches & old views for all Replace/Close runs in
    // one batched call per subsystem.
    let unmap_ranges: Vec<(usize, usize)> = groups
        .iter()
        .filter(|&(_, kind)| *kind != Mode::Open)
        .map(|(group, _)| (group[0].at, group.len() * PAGE))
        .collect();
    if !unmap_ranges.is_empty() {
        victory_gpu::title_memory_unmapping_batch(&unmap_ranges);
    }

    // Phase 2: execute UM driver unbinds/binds and update `physical.views`.
    let mut ok = true;
    let mut mapped: Vec<(usize, usize, usize, u64, bool)> = Vec::new();
    let mut total_pages = 0u64;
    let mut total_runs = 0u64;
    let mut total_replacements = 0u64;
    for (group, kind) in &groups {
        let base = group[0].at;
        let len = group.len() * PAGE;
        let Some(first) = &group[0].slice else {
            match victory_gpu::um::lazy::unbind(base, len) {
                Some(gone) => {
                    for op in *group {
                        physical.views.remove(&op.at);
                    }
                    if !gone {
                        tracing::warn!(
                            at = format_args!("{base:#x}"),
                            pages = group.len(),
                            "the driver did not map pages in the table"
                        );
                        ok = false;
                    }
                }
                None => {
                    tracing::warn!(
                        at = format_args!("{base:#x}"),
                        pages = group.len(),
                        "the driver did not map pages in the table"
                    );
                    ok = false;
                }
            }
            continue;
        };
        first.section.settle(base);
        match victory_gpu::um::lazy::bind(first.section.um, (first.index * PAGE) as u64, len, base)
        {
            Some(true) => {
                for op in *group {
                    let s = op.slice.as_ref().unwrap();
                    physical.views.insert(op.at, s.clone());
                }
                mapped.push((
                    base,
                    len,
                    first.section.handle as usize,
                    (first.index * PAGE) as u64,
                    *kind == Mode::Open,
                ));
                total_pages += group.len() as u64;
                total_runs += 1;
                if *kind == Mode::Replace {
                    total_replacements += group.len() as u64;
                }
            }
            _ => {
                tracing::warn!(
                    at = format_args!("{base:#x}"),
                    pages = group.len(),
                    "the driver did not map pages in the table"
                );
                ok = false;
            }
        }
    }

    // Phase 3: register all newly mapped views, open guards, and wake placed
    // texture slots in one batched pass.
    if !mapped.is_empty() {
        victory_gpu::title_memory_mapped_batch(&mapped);
    }

    if total_runs != 0 {
        static CALLS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
        let pages = CALLS[0].fetch_add(total_pages, Ordering::Relaxed) + total_pages;
        if total_replacements != 0 {
            CALLS[2].fetch_add(total_replacements, Ordering::Relaxed);
        }
        let prev = CALLS[1].fetch_add(total_runs, Ordering::Relaxed);
        let runs = prev + total_runs;
        if prev.leading_zeros() != runs.leading_zeros() {
            tracing::info!(
                pages,
                runs,
                replacements = CALLS[2].load(Ordering::Relaxed),
                "lazy page binding runs"
            );
        }
    }
    ok
}

#[cfg(test)]
mod batch6_tests {
    use super::*;
    fn legacy_groups(physical: &Physical, ops: Vec<Op>) -> Vec<(Vec<Op>, Mode)> {
    let mut ops = ops.into_iter().peekable();
    let mut groups: Vec<(Vec<Op>, Mode)> = Vec::new();
    while let Some(first) = ops.next() {
        let kind = mode(physical, &first);
        let mut group = vec![first];
        while ops
            .peek()
            .is_some_and(|p| mode(physical, p) == kind && compatible(&group[0], p, group.len()))
        {
            group.push(ops.next().unwrap());
        }
        if kind != Mode::Empty && kind != Mode::Unchanged {
            groups.push((group, kind));
        }
    }

    groups
}

    // same classification and all three mapping phases, with a deterministic
    // injected driver boundary rather than native UM calls.
    fn consume<'a>(physical:&mut Physical, groups:impl Iterator<Item=(&'a [Op],Mode)>+Clone, reject:bool)->(Vec<(usize,usize,u8,bool)>,bool) {
        let mut trace=Vec::new();
        for (group,kind) in groups.clone() {
            if kind!=Mode::Open {trace.push((group[0].at,group.len(),0,true));}
        }
        let mut ok=true;
        let mut mapped=Vec::new();
        for (group,kind) in groups {
            let passed=!reject || (group[0].at/PAGE)%7!=0;
            trace.push((group[0].at,group.len(),1+kind as u8,passed));
            if !passed {ok=false;continue;}
            for op in group {
                if let Some(slice)=&op.slice {physical.views.insert(op.at,slice.clone());}
                else {physical.views.remove(&op.at);}
            }
            if group[0].slice.is_some(){mapped.push((group[0].at,group.len(),8,true));}
        }
        trace.extend(mapped);
        (trace,ok)
    }
    fn section()->Arc<Section>{
        // fixture root remains alive; no real pool registered/destroyed
        Arc::new(Section{handle:std::ptr::null_mut(),um:0,pages:8192,home:Mutex::new(Home{window:0,settled:true})})
    }
    #[test]
    fn batch6_remap_paired(){
        let a=section(); let b=section();
        let mk=|mode:u32| {
            let mut p=Physical::default(); let mut ops=Vec::new();
            for i in 0..1024usize {
                let at=(if mode==0 {i}else{i*2})*PAGE;
                let x=Slice{section:a.clone(),index:i};
                let y=Slice{section:b.clone(),index:i};
                if mode>=2 && i%4!=0 {p.views.insert(at,x.clone());}
                let slice=if mode<2 {Some(x)}else{match i%4{0=>Some(x),1=>Some(x),2=>Some(y),_=>None}};
                ops.push(Op::new(at,slice));
                if mode==3 && i%16==0 {ops.push(Op::new(at,None));}
            }
            (p,ops)
        };
        let measure=|mode:u32,legacy:bool,reject:bool|{
            let mut elapsed=0u128;
            let mut oracle=Vec::new();
            for _ in 0..16 {
                let (p,ops)=mk(mode);
                let lock=Mutex::new(p);
                let began=std::time::Instant::now();
                let mut p=lock.lock().unwrap();
                let (trace,ok)=if legacy {
                    let groups=legacy_groups(&p,ops);
                    consume(&mut p,groups.iter().map(|(g,k)|(g.as_slice(),*k)),reject)
                }else{
                    let groups=group_runs(&p,&ops);
                    consume(&mut p,groups.iter().map(|(g,k)|(*g,*k)),reject)
                };
                drop(p);
                elapsed+=began.elapsed().as_nanos();
                let p=lock.lock().unwrap();
                let mut views=p.views.iter().map(|(&at,s)|(at,Arc::as_ptr(&s.section) as usize,s.index)).collect::<Vec<_>>();
                views.sort_unstable();
                oracle.push((trace,ok,views));
            }
            (elapsed,oracle)
        };
        for mode in 0..4 {
            for reject in [false,true]{
                let (a,b)=(measure(mode,true,reject),measure(mode,false,reject));assert_eq!(a.1,b.1);
                for pair in 0..16 {
                    let (a,b)=if pair%2==0{(measure(mode,true,reject),measure(mode,false,reject))}else{let b=measure(mode,false,reject);(measure(mode,true,reject),b)};
                    assert_eq!(a.1,b.1);
                    println!("BATCH6_REMAP mode={mode} reject={reject} pair={pair} base_ns={} candidate_ns={} exact",a.0,b.0);
                }
            }
        }
        // no real UM pool exists for these fixtures
        std::mem::forget(a);std::mem::forget(b);
    }
}
