// SPDX-License-Identifier: GPL-3.0-or-later
//! Bounded title event and original submission-boundary bridge.
//! Structural event proof for bounded direct uploads into the existing
//! shadow. The upstream dirty ranges and refreshed bytes remain authoritative.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_RANGES: usize = 16384;
static ACTIVE: AtomicBool = AtomicBool::new(false);
static NATIVE: AtomicBool = AtomicBool::new(false);
static NATIVE_SENDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Boundary {
    revision: u64,
    epoch: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span { start: usize, end: usize }

impl Span {
    fn new(start: usize, len: usize) -> Option<Self> {
        (start != 0 && len != 0).then_some(Self { start, end: start.checked_add(len)? })
    }
    fn bounds(start: usize, end: usize) -> Option<Self> {
        Self::new(start, end.checked_sub(start)?)
    }
    fn intersects(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
    fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }
}

struct Registry {
    boundary: Boundary,
    reservations: BTreeMap<usize, Span>,
    gpu: Vec<Span>,
    ownership_known: bool,
    last_write: Option<(Span, Boundary)>,
    regions: Vec<Span>,
    transient: Option<Span>,
    creating: BTreeSet<usize>,
    objects: BTreeSet<usize>,
    locks: BTreeSet<usize>,
    writes: [u64; 9],
    bytes: u64,
    flips: u64,
    observed: u64,
    invalid_cuts: u64,
    poisoned: bool,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            boundary: Boundary { revision: 1, epoch: 1 },
            reservations: BTreeMap::new(), gpu: Vec::new(), ownership_known: false,
            last_write: None, regions: Vec::new(),
            transient: None, creating: BTreeSet::new(), objects: BTreeSet::new(),
            locks: BTreeSet::new(), writes: [0; 9], bytes: 0,
            flips: 0, observed: 0, invalid_cuts: 0, poisoned: false,
        }
    }
}

impl Registry {
    fn advance(&mut self, invalidate: bool) {
        let Some(revision) = self.boundary.revision.checked_add(1) else {
            self.poisoned = true; return;
        };
        let Some(epoch) = self.boundary.epoch.checked_add(u64::from(invalidate)) else {
            self.poisoned = true; return;
        };
        self.boundary = Boundary { revision, epoch };
    }
    fn cut(&self) -> Boundary {
        if self.poisoned { Boundary::default() } else { self.boundary }
    }
    fn valid(&self, cut: Boundary) -> bool {
        !self.poisoned && cut.revision != 0 && cut.epoch == self.boundary.epoch
            && cut.revision <= self.boundary.revision
    }
    fn invalidate(&mut self, span: Option<Span>) {
        self.reservations.retain(|_, r| span.is_some_and(|s| !s.intersects(*r)));
        self.advance(true);
    }
    fn reserve(&mut self, span: Span, graphics: bool) {
        if !graphics { self.invalidate(Some(span)); return; }
        // Join only contiguous verified graphics reservations.
        let mut merged = span;
        let keys: Vec<_> = self.reservations.range(..=span.end)
            .filter(|(_, s)| s.end >= span.start)
            .map(|(&at, _)| at).collect();
        for key in keys {
            let other = self.reservations.remove(&key).expect("known reservation");
            merged.start = merged.start.min(other.start);
            merged.end = merged.end.max(other.end);
        }
        if self.reservations.len() >= MAX_RANGES { self.poisoned = true; return; }
        self.reservations.insert(merged.start, merged);
        self.advance(true);
    }
    // A structural prerequisite only; not a native ownership certificate.
    fn covered_cpu_range(&self, span: Span) -> bool {
        !self.poisoned && self.reservations.range(..=span.start).next_back()
            .is_some_and(|(_, r)| r.contains(span))
            && !self.gpu.iter().any(|r| r.intersects(span))
            && self.regions.iter().any(|r| r.contains(span))
    }
    fn written(&mut self, span: Span, event: u8) {
        let Some(count) = self.writes.get_mut(event as usize) else {
            self.poisoned = true; return;
        };
        *count = count.saturating_add(1);
        self.bytes = self.bytes.saturating_add((span.end - span.start) as u64);
        self.advance(false);
        self.last_write = Some((span, self.boundary));
    }
    // Require the original current producer cut and one exact finalized
    // CPU-owned range. This never authorizes skipping legacy refresh;
    // only the already refreshed dirty bytes may be sent directly.
    fn native_range(&self, cut: Boundary, span: Span) -> bool {
        self.ownership_known && self.valid(cut) && cut == self.boundary
            && self.covered_cpu_range(span)
            && self.last_write.is_some_and(|(written, at)| at == cut && written.contains(span))
    }
    fn cards(&mut self, ranges: &[(usize, usize)]) {
        if ranges.len() > MAX_RANGES { self.poisoned = true; return; }
        let Some(next) = ranges.iter().map(|&(a,b)| Span::bounds(a,b)).collect::<Option<Vec<_>>>() else {
            self.poisoned = true; return;
        };
        if !self.ownership_known || next != self.gpu {
            self.ownership_known = true;
            self.gpu = next;
            self.advance(true);
        }
    }
    fn track(set: &mut BTreeSet<usize>, value: usize) -> bool {
        value != 0 && set.len() < MAX_RANGES && set.insert(value)
    }
}

pub fn active() -> bool { ACTIVE.load(Ordering::Acquire) }

pub fn hooked_native() {
    hooked();
    NATIVE.store(true, Ordering::Release);
}

pub(crate) fn native_enabled() -> bool { NATIVE.load(Ordering::Acquire) }

pub(crate) fn native_range(at: usize, len: usize) -> bool {
    if !native_enabled() { return false; }
    let Some(span) = Span::new(at, len) else { return false; };
    let cut = CURRENT.with(Cell::get);
    if cut.revision == 0 { return false; }
    REGISTRY.get().is_some_and(|r| r.lock().unwrap_or_else(|e| e.into_inner()).native_range(cut, span))
}

pub(crate) fn native_sent() { NATIVE_SENDS.fetch_add(1, Ordering::Relaxed); }

#[cfg(all(test, feature = "diagnostics"))]
pub(crate) fn native_sends() -> u64 { NATIVE_SENDS.load(Ordering::Relaxed) }

pub fn hooked() {
    REGISTRY.get_or_init(|| Mutex::new(Registry::default()));
    ACTIVE.store(true, Ordering::Release);
}

fn mutate(f: impl FnOnce(&mut Registry)) {
    if !active() { return; }
    let mut registry = REGISTRY.get().expect("activated title registry")
        .lock().unwrap_or_else(|e| e.into_inner());
    f(&mut registry);
}

pub fn reserved(at: usize, len: usize, flags: u64) {
    mutate(|r| if let Some(span) = Span::new(at,len) { r.reserve(span, flags == 0x27); }
        else { r.invalidate(None); });
}

pub(crate) fn invalidated(at: usize, len: usize) {
    mutate(|r| r.invalidate(Span::new(at,len)));
}

pub fn written(at: usize, len: usize, event: u8) {
    if len == 0 { return; }
    mutate(|r| if let Some(span) = Span::new(at,len) { r.written(span,event); }
        else { r.poisoned = true; });
}

pub fn cards_own(ranges: &[(usize, usize)]) { mutate(|r| r.cards(ranges)); }

pub fn regions(regions: &[(&'static str, usize, usize)]) {
    mutate(|r| {
        if regions.len() > MAX_RANGES { r.poisoned = true; return; }
        let Some(next) = regions.iter().map(|&(_,a,b)| Span::bounds(a,b)).collect::<Option<Vec<_>>>() else {
            r.poisoned = true; return;
        };
        if next != r.regions { r.regions = next; r.advance(true); }
    });
}

pub fn transient_pool(from: usize, to: usize) {
    mutate(|r| {
        let next = Span::bounds(from,to);
        if r.transient != next { r.transient = next; r.advance(true); }
    });
}

// Only identity/lifetime bookkeeping here. No raw object-field reads or
// new ownership claim; validated resource admission is a separate step.
pub unsafe fn create(object: usize, _: usize, done: Option<bool>) {
    mutate(|r| match done {
        None => {
            if r.objects.remove(&object) { r.advance(true); }
            if !Registry::track(&mut r.creating,object) { r.poisoned = true; }
        }
        Some(ok) => {
            if !r.creating.remove(&object) || (ok && !Registry::track(&mut r.objects,object)) {
                r.poisoned = true;
            }
        }
    });
}
pub unsafe fn locked(lock: usize) {
    mutate(|r| { if !Registry::track(&mut r.locks,lock) { r.poisoned = true; } });
}
pub unsafe fn unlocking(lock: usize) {
    // Failed locks also reach unlock; only a known open one is closed.
    mutate(|r| { if r.locks.remove(&lock) { r.advance(false); } });
}
pub unsafe fn parts_released(_: usize) {
    // The complete extent is not yet established; conservatively revoke
    // all structural reservations rather than retain a stale generation.
    mutate(|r| r.invalidate(None));
}
pub unsafe fn buffer_releasing(object: usize) {
    mutate(|r| { r.objects.remove(&object); r.creating.remove(&object); r.advance(true); });
}
pub fn ring(_: bool) {
    // Ring creation never establishes CPU-final ownership in this bridge.
    mutate(|r| r.advance(true));
}

pub fn flipped() {
    mutate(|r| {
        r.flips = r.flips.saturating_add(1);
        if r.flips.is_multiple_of(300) {
            tracing::info!(flips=r.flips, events=?r.writes, bytes=r.bytes,
                observed=r.observed, invalid=r.invalid_cuts, poisoned=r.poisoned,
                "semantic title boundary observation; legacy refresh retained");
        }
    });
}

pub(crate) fn submission_boundary() -> Boundary {
    if !active() { return Boundary::default(); }
    REGISTRY.get().map(|r| r.lock().unwrap_or_else(|e| e.into_inner()).cut()).unwrap_or_default()
}

thread_local! {
    static CURRENT: Cell<Boundary> = const { Cell::new(Boundary { revision: 0, epoch: 0 }) };
}

pub(crate) fn with_boundary<T>(cut: Boundary, work: impl FnOnce() -> T) -> T {
    if !active() { return work(); }
    struct Restore(Boundary);
    impl Drop for Restore {
        fn drop(&mut self) { CURRENT.with(|c| c.set(self.0)); }
    }
    let _restore = Restore(CURRENT.with(|c| c.replace(cut)));
    work()
}

pub(crate) fn observe_consumer() {
    if !active() { return; }
    let cut = CURRENT.with(Cell::get);
    // Internal host submissions are not original title submissions.
    if cut.revision == 0 { return; }
    mutate(|r| {
        r.observed = r.observed.saturating_add(1);
        if !r.valid(cut) { r.invalid_cuts = r.invalid_cuts.saturating_add(1); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_boundary_and_structural_coverage() {
        let mut r = Registry::default();
        let whole = Span::new(0x1000,0x4000).unwrap();
        r.reserve(Span::new(0x1000,0x2000).unwrap(),true);
        r.reserve(Span::new(0x3000,0x2000).unwrap(),true);
        r.regions.push(whole);
        assert!(r.covered_cpu_range(whole));
        assert_eq!(r.reservations.len(),1);
        let before = r.cut();
        r.written(Span::new(0x1100,16).unwrap(),0);
        let after = r.cut();
        assert_ne!(before,after);
        assert!(r.valid(before) && r.valid(after));
        r.cards(&[(0x3000,0x4000)]);
        assert!(!r.valid(before) && !r.valid(after));
        assert!(!r.covered_cpu_range(whole));
        assert!(r.covered_cpu_range(Span::new(0x1000,0x2000).unwrap()));
        let cut = r.cut();
        r.invalidate(Some(Span::new(0x1100,1).unwrap()));
        assert!(!r.valid(cut) && r.reservations.is_empty());
        assert!(!r.valid(Boundary::default()));
        assert!(Span::new(usize::MAX,2).is_none());
    }
    #[test]
    fn native_range_requires_exact_finalized_cpu_cut() {
        let mut r = Registry::default();
        let whole = Span::new(0x1000,0x4000).unwrap();
        let dirty = Span::new(0x1200,64).unwrap();
        r.reserve(whole,true);
        r.regions.push(whole);
        r.written(dirty,0);
        assert!(!r.native_range(r.cut(),dirty),"unknown GPU ownership");
        r.cards(&[]);
        assert!(!r.native_range(r.cut(),dirty),"ownership change invalidates event");
        r.written(dirty,0);
        let old=r.cut();
        assert!(r.native_range(old,dirty));
        assert!(!r.native_range(old,whole),"unannounced bytes");
        r.written(Span::new(0x1300,64).unwrap(),0);
        assert!(!r.native_range(old,dirty),"stale submission boundary");
        assert!(!r.native_range(r.cut(),dirty),"different latest event");
        r.cards(&[(0x1200,0x1240)]);
        r.written(dirty,0);
        assert!(!r.native_range(r.cut(),dirty),"GPU-owned bytes");
        r.cards(&[]);
        r.written(dirty,0);
        assert!(r.native_range(r.cut(),dirty));
        r.invalidate(Some(whole));
        assert!(!r.native_range(r.cut(),dirty),"remapped reservation");
    }
    #[test]
    fn malformed_event_and_overflow_fail_closed() {
        let mut r = Registry::default();
        r.written(Span::new(0x1000,16).unwrap(),9);
        assert!(r.poisoned);
        assert_eq!(r.cut(),Boundary::default());
        let mut r = Registry::default();
        r.boundary.revision = u64::MAX;
        r.advance(false);
        assert!(r.poisoned);
        let mut r = Registry::default();
        r.cards(&[(0x2000,0x1000)]);
        assert!(r.poisoned);
    }
    #[test]
    #[ignore = "isolated process-global observer state"]
    fn actual_callbacks_and_worker_boundary_restore() {
        assert_eq!(submission_boundary(), Boundary::default());
        hooked();
        reserved(0x10000, 0x2000, 0x27);
        regions(&[("test region",0x10000,0x12000)]);
        let initial = submission_boundary();
        written(0x10100,64,0);
        let announced = submission_boundary();
        assert_ne!(initial, announced);
        std::thread::spawn(move || {
            assert_eq!(CURRENT.with(Cell::get), Boundary::default());
            with_boundary(initial, || {
                assert_eq!(CURRENT.with(Cell::get),initial);
                observe_consumer();
                with_boundary(announced, || {
                    assert_eq!(CURRENT.with(Cell::get),announced);
                    observe_consumer();
                });
                assert_eq!(CURRENT.with(Cell::get),initial);
            });
            assert_eq!(CURRENT.with(Cell::get), Boundary::default());
        }).join().unwrap();
        invalidated(0x10000, 0);
        with_boundary(initial,observe_consumer);
        let r = REGISTRY.get().unwrap().lock().unwrap_or_else(|e|e.into_inner());
        assert_eq!((r.observed,r.invalid_cuts),(3,1));
        assert!(r.reservations.is_empty());
    }
    #[test]
    fn original_cut_not_replaced_at_later_translation() {
        let mut r = Registry::default();
        let cut = r.cut();
        r.written(Span::new(0x1000,64).unwrap(),0);
        let later = r.cut();
        assert_ne!(cut,later);
        // Joining across differing revisions would lose a producer cut.
        assert!(!super::joinable(cut,later));
        assert!(super::joinable(cut,cut));
        assert!(super::joinable(Boundary::default(),Boundary::default()));
        r.invalidate(None);
        assert!(!r.valid(cut));
    }
}

pub(crate) fn joinable(a: Boundary, b: Boundary) -> bool { a == b }
