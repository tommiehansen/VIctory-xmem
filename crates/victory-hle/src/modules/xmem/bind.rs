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

fn group_runs(physical: &Physical, ops: &mut [Op]) -> Vec<(std::ops::Range<usize>, Mode)> {
    let mut groups = Vec::new();
    let mut first = 0;
    let mut next_kind = None;
    while first < ops.len() {
        let kind = next_kind.take().unwrap_or_else(|| mode(physical, &ops[first]));
        if kind == Mode::Empty || kind == Mode::Unchanged {
            ops[first].slice = None;
            first += 1;
            continue;
        }
        let mut end = first + 1;
        while end < ops.len() && compatible(&ops[first], &ops[end], end - first) {
            let found = mode(physical, &ops[end]);
            if found != kind {
                next_kind = Some(found);
                break;
            }
            end += 1;
        }
        groups.push((first..end, kind));
        first = end;
    }
    groups
}

pub(super) fn apply(physical: &mut Physical, mut ops: Vec<Op>) -> bool {
    let groups = group_runs(physical, &mut ops);
    if groups.is_empty() {
        return true;
    }

    // Phase 1: unmap/clear watches & old views for all Replace/Close runs in
    // one batched call per subsystem.
    let unmap_ranges: Vec<(usize, usize)> = groups
        .iter()
        .filter(|&(_, kind)| *kind != Mode::Open)
        .map(|(range, _)| (ops[range.start].at, range.len() * PAGE))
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
    for (range, kind) in &groups {
        let group = &ops[range.clone()];
        let base = group[0].at;
        let len = group.len() * PAGE;
        let Some(first) = &group[0].slice else {
            match victory_gpu::um::lazy::unbind(base, len) {
                Some(gone) => {
                    for op in group {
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
                for op in group {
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
