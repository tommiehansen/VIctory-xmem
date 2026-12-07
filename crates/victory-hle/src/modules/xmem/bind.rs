use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Open,
    Replace,
    Close,
    Empty,
}

fn mode(physical: &Physical, op: &Op) -> Mode {
    match (physical.views.contains_key(&op.at), op.slice.is_some()) {
        (true, true) => Mode::Replace,
        (true, false) => Mode::Close,
        (false, true) => Mode::Open,
        (false, false) => Mode::Empty,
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

fn run(physical: &mut Physical, ops: &[Op], mode: Mode) -> bool {
    if mode == Mode::Empty {
        return true;
    }
    let base = ops[0].at;
    let len = ops.len() * PAGE;
    if mode != Mode::Open {
        victory_gpu::title_memory_unmapping(base, len);
    }
    let Some(first) = &ops[0].slice else {
        let Some(gone) = victory_gpu::um::lazy::unbind(base, len) else {
            return false;
        };
        for op in ops {
            physical.views.remove(&op.at);
        }
        return gone;
    };
    first.section.settle(base);
    match victory_gpu::um::lazy::bind(first.section.um, (first.index * PAGE) as u64, len, base) {
        Some(true) => {}
        _ => return false,
    }
    for op in ops {
        let s = op.slice.as_ref().unwrap();
        physical.views.insert(op.at, s.clone());
    }
    victory_gpu::title_memory_remapped(base, len);
    for op in ops {
        let s = op.slice.as_ref().unwrap();
        victory_gpu::title_memory_view(
            op.at,
            PAGE,
            s.section.handle as usize,
            (s.index * PAGE) as u64,
        );
    }
    static CALLS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
    let pages = CALLS[0].fetch_add(ops.len() as u64, Ordering::Relaxed) + ops.len() as u64;
    if mode == Mode::Replace {
        CALLS[2].fetch_add(ops.len() as u64, Ordering::Relaxed);
    }
    let runs = CALLS[1].fetch_add(1, Ordering::Relaxed) + 1;
    if runs.is_power_of_two() {
        tracing::info!(
            pages,
            runs,
            replacements = CALLS[2].load(Ordering::Relaxed),
            "lazy page binding runs"
        );
    }
    true
}

/// End of the next compatible run, evaluated against the current views.
/// Later runs are classified only after the previous run updates the map.
fn group_end(physical: &Physical, ops: &[Op], first: usize, kind: Mode) -> usize {
    let mut end = first + 1;
    while end < ops.len()
        && mode(physical, &ops[end]) == kind
        && compatible(&ops[first], &ops[end], end - first)
    {
        end += 1;
    }
    end
}

pub(super) fn apply(physical: &mut Physical, ops: Vec<Op>) -> bool {
    apply_with(physical,ops,run)
}

#[inline]
fn apply_with(physical: &mut Physical, ops: Vec<Op>, mut execute:impl FnMut(&mut Physical,&[Op],Mode)->bool) -> bool {
    let mut ok = true;
    let mut first = 0;
    while first < ops.len() {
        let kind = mode(physical, &ops[first]);
        let end = group_end(physical, &ops, first, kind);
        // Borrow the existing allocation instead of allocating and copying
        // every run while the global mapping locks are held.
        let group = &ops[first..end];
        if !execute(physical, group, kind) {
            tracing::warn!(
                at = format_args!("{:#x}", group[0].at),
                pages = group.len(),
                "the driver did not map pages in the table"
            );
            ok = false;
        }
        first = end;
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    // Original grouping, retained solely as the A/B oracle.
    fn apply_original(physical: &mut Physical, ops: Vec<Op>) -> bool {
        apply_original_with(physical,ops,run)
    }

    fn apply_original_with(physical:&mut Physical,ops:Vec<Op>,mut execute:impl FnMut(&mut Physical,&[Op],Mode)->bool)->bool {
        let mut ops = ops.into_iter().peekable();
        let mut ok = true;
        while let Some(first) = ops.next() {
            let kind = mode(physical, &first);
            let mut group = vec![first];
            while ops
                .peek()
                .is_some_and(|p| mode(physical, p) == kind && compatible(&group[0], p, group.len()))
            {
                group.push(ops.next().unwrap());
            }
            if !execute(physical, &group, kind) {
                tracing::warn!(
                    at = format_args!("{:#x}", group[0].at),
                    pages = group.len(),
                    "the driver did not map pages in the table"
                );
                ok = false;
            }
        }
        ok
    }

    #[test]
    fn bind_slice_groups_preserve_order_and_boundaries() {
        let physical = Physical::default();
        let ops: Vec<_> = [0, 1, 2, 4, 4, 5, 9]
            .into_iter().map(|p| Op::new(p * PAGE, None)).collect();
        let mut first = 0;
        let mut groups = Vec::new();
        while first < ops.len() {
            let end = group_end(&physical, &ops, first, mode(&physical, &ops[first]));
            groups.push((first, end));
            first = end;
        }
        assert_eq!(groups, [(0, 3), (3, 4), (4, 6), (6, 7)]);
        assert!(apply(&mut Physical::default(), ops));
    }

    #[test]
    #[ignore = "native CPU grouping cost; no driver mapping"]
    fn bind_slice_groups_benchmark() {
        const GROUPS: usize = 4096;
        let make = || (0..GROUPS).map(|p| Op::new(p * PAGE * 2, None)).collect::<Vec<_>>();
        let mut samples = [Vec::new(), Vec::new()];
        for block in 0..8 {
            let order = if block % 2 == 0 { [0, 1, 1, 0] } else { [1, 0, 0, 1] };
            for arm in order {
                let mut elapsed = 0u128;
                for _ in 0..32 {
                    let ops = make();
                    let mut physical = Physical::default();
                    let started = std::time::Instant::now();
                    let ok = if arm == 0 {
                        apply_original(&mut physical, std::hint::black_box(ops))
                    } else {
                        apply(&mut physical, std::hint::black_box(ops))
                    };
                    elapsed += started.elapsed().as_nanos();
                    assert!(ok && physical.views.is_empty());
                }
                samples[arm].push(elapsed);
            }
        }
        eprintln!("BIND_GROUP_BENCH group_allocations=4096 -> 0 base_ns={:?} candidate_ns={:?}", samples[0], samples[1]);
    }
    #[test]
    fn pr_mixed_mapping_boundary() {
        // Test identities only; these never own actual driver pools. Keep
        // their two roots alive until process exit so Section::drop cannot
        // notify the real driver with fabricated handles.
        let section=|| Arc::new(Section{handle:std::ptr::null_mut(),um:0,pages:256,
            home:Mutex::new(Home{window:0,settled:true})});
        let a=section();
        let b=section();
        let make=|kind:usize| {
            let mut initial=Physical::default();
            let mut ops=Vec::new();
            for block in 0..64 {
                let base=block*32*PAGE+PAGE;
                for i in [0,1,4,5,8,9] {
                    initial.views.insert(base+i*PAGE,Slice{section:a.clone(),index:i});
                }
                let pattern=[(0,Some((1,10))),(1,Some((1,11))),(2,Some((0,2))),
                    (3,Some((0,3))),(4,None),(5,None),(6,None),(7,None),
                    (8,Some((0,9))),(8,None),(9,None),(8,Some((1,20)))];
                for (i,p) in pattern {
                    ops.push(Op::new(base+i*PAGE,p.map(|(sec,index)| Slice{
                        section:if sec==0 {a.clone()}else{b.clone()},index})));
                }
            }
            if kind==1 {ops.reverse();}
            (initial,ops)
        };
        let snapshot=|p:&Physical| {
            let mut rows:Vec<_>=p.views.iter().map(|(&at,s)|
                (at,usize::from(Arc::ptr_eq(&s.section,&b)),s.index)).collect();
            rows.sort_unstable();rows
        };
        for kind in [0,1] {
            for fail in [false,true] {
                let measure=|candidate:bool| {
                    let (mut physical,ops)=make(kind);
                    let mut trace=Vec::with_capacity(ops.len());
                    let exec=|p:&mut Physical,group:&[Op],mode:Mode| {
                        let m=match mode {Mode::Open=>0,Mode::Replace=>1,Mode::Close=>2,Mode::Empty=>3};
                        let rejected=fail && trace.len()%17==5;
                        trace.push((m,group[0].at,group.len(),rejected));
                        if rejected {return false;}
                        for op in group {
                            match &op.slice {Some(s)=>{p.views.insert(op.at,s.clone());},
                                None=>{p.views.remove(&op.at);}}
                        }
                        true
                    };
                    let start=std::time::Instant::now();
                    let ok=if candidate {apply_with(&mut physical,ops,exec)}
                        else {apply_original_with(&mut physical,ops,exec)};
                    let elapsed=start.elapsed().as_nanos();
                    (elapsed,ok,trace,snapshot(&physical))
                };
                let _=(measure(false),measure(true));
                for pair in 0..16 {
                    let (x,y)=if pair%2==0 {(measure(false),measure(true))}
                        else {let y=measure(true);(measure(false),y)};
                    assert_eq!((&x.1,&x.2,&x.3),(&y.1,&y.2,&y.3));
                    assert_eq!(x.1,!fail);
                    println!("PR_MAPPING_MIXED kind={kind} fail={fail} pair={pair} baseline_ns={} candidate_ns={} groups={}",x.0,y.0,x.2.len());
                }
            }
        }
        std::mem::forget(a);
        std::mem::forget(b);
    }

}
