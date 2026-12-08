// SPDX-License-Identifier: GPL-3.0-or-later
//! Extracted DR XV immutable singleton staging contract.
//! No title/registry activation until the new-main ownership audit passes.
use super::*;
use std::sync::Arc;
use std::collections::{BTreeMap, VecDeque};

struct Arena {
    memory: Arc<Memory>,
    used: usize,
    limit: usize,
}

struct Capture {
    memory: Arc<Memory>,
    offset: usize,
    len: usize,
}

struct Single {
    capture: Capture,
    destination: ID3D12Resource,
    at: usize,
}

fn valid_interval(width: usize, excluded: &[(usize, usize)], at: usize, len: usize,
                  initial_full: bool, offset: usize, capacity: u64) -> bool {
    let Some(end) = at.checked_add(len) else { return false; };
    let Some(source_end) = offset.checked_add(len) else { return false; };
    if len == 0 || end > width || source_end as u64 > capacity {
        return false;
    }
    if excluded.iter().any(|&(a, b)| a >= b || b > width) {
        return false;
    }
    if initial_full {
        // Initial seed requires a separate upstream ownership proof.
        return at == 0 && end == width && excluded.is_empty();
    }
    !excluded.iter().any(|&(a, b)| at < b && a < end)
}

impl Arena {
    fn new(host: &Host, size: usize) -> Option<Self> {
        if size == 0 || size > 16 << 20 { return None; }
        Some(Self { memory: Arc::new(memory(host, size as u64)?), used: 0, limit: size })
    }

    fn capture(&mut self, bytes: &[u8]) -> Option<Capture> {
        if bytes.is_empty() { return None; }
        let mut offset = self.used.checked_add(15)? & !15;
        if offset.checked_add(bytes.len())? > self.limit {
            if bytes.len() > self.limit || Arc::get_mut(&mut self.memory).is_none() {
                return None;
            }
            offset = 0;
        }
        let end = offset.checked_add(bytes.len())?;
        let dst = self.memory.data.checked_add(offset)?;
        self.memory.data.checked_add(end)?;
        // The reserved interval has no other writer or published consumer.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, bytes.len()); }
        #[cfg(target_arch = "x86_64")]
        unsafe { std::arch::x86_64::_mm_sfence(); }
        #[cfg(not(target_arch = "x86_64"))]
        std::sync::atomic::fence(Ordering::SeqCst);
        self.used = end;
        Some(Capture { memory: self.memory.clone(), offset, len: bytes.len() })
    }

    fn rewind_if_idle(&mut self) -> bool {
        if Arc::get_mut(&mut self.memory).is_none() { return false; }
        self.used = 0;
        true
    }

    fn finish(self) {
        if let Ok(memory) = Arc::try_unwrap(self.memory) { give_back(memory); }
    }
}

impl Single {
    fn new(capture: Capture, destination: ID3D12Resource, width: usize,
           excluded: &[(usize, usize)], at: usize, initial_full: bool) -> Option<Self> {
        let desc = unsafe { destination.GetDesc() };
        if desc.Dimension != D3D12_RESOURCE_DIMENSION_BUFFER || desc.Width < width as u64
            || !valid_interval(width, excluded, at, capture.len, initial_full,
                              capture.offset, capture.memory.size) {
            return None;
        }
        Some(Self { capture, destination, at })
    }

    // The caller must prove canonical ownership is current, order the copy
    // before consumers, and retain self through the actual consumer fence.
    unsafe fn record(&self, list: &ID3D12GraphicsCommandList) {
        unsafe { list.CopyBufferRegion(&self.destination, self.at as u64,
            &self.capture.memory.buffer, self.capture.offset as u64, self.capture.len as u64); }
    }

    // Only after consumer completion, not after recording or queue submission.
    unsafe fn finish(self) {
        if let Ok(memory) = Arc::try_unwrap(self.capture.memory) { give_back(memory); }
    }
}

// A narrow explicit native consumer contract. This is not a second title
// memory registry: the resource is allocated here, never a legacy shadow.
// No GPU write, address-directory, alias, or title-hook admission is enabled.
const MAX_PENDING: usize = 16 << 20;
const MAX_EVENTS: usize = 16384;
static NEXT_EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub(in crate::host) struct Replica {
    destination: ID3D12Resource,
    width: usize,
    arena: Arena,
    pending: VecDeque<(u64, Single)>,
    pending_bytes: usize,
    revision: u64,
    epoch: u64,
    consumed: u64,
    poisoned: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::host) struct Cut {
    revision: u64,
    epoch: u64,
}

pub(in crate::host) struct Batch(BatchData);

enum BatchData {
    One(Single),
    Many(Vec<Single>, Vec<(usize, usize, usize, usize)>),
}

impl Replica {
    // The destination is private to this owner. An explicit initial seed
    // must succeed before the replica can be used, with no excluded bytes.
    pub(in crate::host) fn new(host: &Host, initial: &[u8]) -> Option<Self> {
        if initial.is_empty() || initial.len() > MAX_PENDING { return None; }
        let epoch = NEXT_EPOCH.fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_add(1)).ok()?;
        let mut arena = Arena::new(host, MAX_PENDING)?;
        let destination = host.uav_buffer(initial.len() as u64)?;
        let seed = Single::new(arena.capture(initial)?, destination.clone(), initial.len(), &[], 0, true)?;
        let mut pending = VecDeque::new();
        pending.try_reserve(1).ok()?;
        pending.push_back((1, seed));
        Some(Self { destination, width: initial.len(), arena, pending,
            pending_bytes: initial.len(), revision: 1, epoch, consumed: 0, poisoned: false })
    }

    pub(in crate::host) fn resource(&self) -> &ID3D12Resource { &self.destination }

    // One exclusive owner; the producer supplies stable bytes at the event.
    // Once a private replica has been exposed, failed capture cannot silently
    // revert to a different resource. Poison and reject subsequent consumers.
    pub(in crate::host) fn announce(&mut self, host: &Host, at: usize, bytes: &[u8]) -> bool {
        if self.poisoned { return false; }
        let result = self.announce_inner(host, at, bytes);
        if result.is_none() { self.poisoned = true; }
        result.is_some()
    }

    fn announce_inner(&mut self, host: &Host, at: usize, bytes: &[u8]) -> Option<()> {
        let n = bytes.len();
        if n == 0 || at.checked_add(n)? > self.width
            || self.pending_bytes.checked_add(n)? > MAX_PENDING || self.pending.len() >= MAX_EVENTS {
            return None;
        }
        let revision = self.revision.checked_add(1)?;
        self.pending.try_reserve(1).ok()?;
        if self.pending.is_empty() { self.arena.rewind_if_idle(); }
        let capture = match self.arena.capture(bytes) {
            Some(capture) => capture,
            None => {
                // Allocation is outside any title/ownership lock. A detached
                // batch keeps its old arena alive through the consumer fence.
                let mut next = Arena::new(host, MAX_PENDING)?;
                let capture = next.capture(bytes)?;
                let previous = std::mem::replace(&mut self.arena, next);
                previous.finish();
                capture
            }
        };
        // The private destination and its extent were validated at admission.
        let single = Single { capture, destination: self.destination.clone(), at };
        self.pending.push_back((revision, single));
        self.pending_bytes += n;
        self.revision = revision;
        Some(())
    }

    pub(in crate::host) fn cut(&self) -> Cut {
        Cut { revision: self.revision, epoch: self.epoch }
    }

    pub(in crate::host) fn prepare(&mut self, cut: Cut) -> Result<Option<Batch>, ()> {
        if self.poisoned || cut.epoch != self.epoch
            || cut.revision == 0 || cut.revision < self.consumed || cut.revision > self.revision {
            return Err(());
        }
        let count = self.pending.partition_point(|(revision, _)| *revision <= cut.revision);
        if count == 0 {
            self.consumed = cut.revision;
            return Ok(None);
        }
        if count == 1 {
            let (_, write) = self.pending.pop_front().expect("counted native capture");
            self.pending_bytes -= write.capture.len;
            self.consumed = cut.revision;
            return Ok(Some(Batch(BatchData::One(write))));
        }
        let mut writes = Vec::new();
        writes.try_reserve_exact(count).map_err(|_| ())?;
        for _ in 0..count {
            let (_, write) = self.pending.pop_front().expect("counted native capture");
            self.pending_bytes -= write.capture.len;
            writes.push(write);
        }
        let ranges = resolve_ranges(&writes);
        self.consumed = cut.revision;
        Ok(Some(Batch(BatchData::Many(writes, ranges))))
    }
}

impl Drop for Replica {
    fn drop(&mut self) {
        // Pending events were never submitted. Submitted ones are held by
        // CardPlan, not this owner. Only an unshared allocation can recycle.
        self.pending.clear();
    }
}

// Last event wins on overlap. The singleton and ordered-disjoint cases
// require no interval tree; only conflicting writes use the overlay.
fn resolve_ranges(writes: &[Single]) -> Vec<(usize, usize, usize, usize)> {
    let mut previous_end = 0;
    if writes.iter().all(|w| {
        let ordered = w.at >= previous_end;
        previous_end = w.at + w.capture.len;
        ordered
    }) {
        return writes.iter().enumerate().map(|(i, w)| (w.at, w.at + w.capture.len, i, 0)).collect();
    }
    let mut map: BTreeMap<usize, (usize, usize, usize)> = BTreeMap::new();
    for (i, w) in writes.iter().enumerate() {
        let a = w.at;
        let b = a + w.capture.len;
        let first = map.range(..=a).next_back().filter(|(_, (end, _, _))| *end > a)
            .map_or(a, |(&start, _)| start);
        let keys: Vec<_> = map.range(first..b).map(|(&start, _)| start).collect();
        for start in keys {
            let (end, source, offset) = map.remove(&start).expect("existing native interval");
            if start < a { map.insert(start, (a, source, offset)); }
            if end > b { map.insert(b, (end, source, offset + b - start)); }
        }
        map.insert(a, (b, i, 0));
    }
    map.into_iter().map(|(a, (b, source, offset))| (a, b, source, offset)).collect()
}

impl Batch {
    pub(in crate::host) fn destination(&self) -> &ID3D12Resource {
        match &self.0 {
            BatchData::One(write) => &write.destination,
            BatchData::Many(writes, _) => &writes[0].destination,
        }
    }

    pub(in crate::host) fn counts(&self) -> (u64, u64) {
        match &self.0 {
            BatchData::One(write) => (write.capture.len as u64, 1),
            BatchData::Many(_, ranges) => (ranges.iter().map(|(a, b, _, _)| (b - a) as u64).sum(), ranges.len() as u64),
        }
    }

    // The unchanged host CardPlan owns this batch through the consumer fence.
    pub(in crate::host) unsafe fn record(&self, list: &ID3D12GraphicsCommandList) {
        match &self.0 {
            BatchData::One(write) => unsafe { write.record(list); },
            BatchData::Many(writes, ranges) => {
                for &(a, b, i, offset) in ranges {
                    let write = &writes[i];
                    unsafe { list.CopyBufferRegion(&write.destination, a as u64,
                        &write.capture.memory.buffer, (write.capture.offset + offset) as u64, (b - a) as u64); }
                }
            }
        }
    }

    pub(in crate::host) unsafe fn finish(self) {
        match self.0 {
            BatchData::One(write) => unsafe { write.finish(); },
            BatchData::Many(writes, _) => {
                for write in writes { unsafe { write.finish(); } }
            }
        }
    }
}

#[test]
fn dr15_bounded_single_interval_exact() {
    assert!(valid_interval(8192, &[(2048, 3072)], 1024, 1024, false, 16, 1040));
    assert!(valid_interval(8192, &[(2048, 3072)], 3072, 1, false, 0, 1));
    assert!(!valid_interval(8192, &[(2048, 3072)], 2047, 2, false, 0, 2));
    assert!(!valid_interval(8192, &[(2048, 3072)], 2048, 1, false, 0, 1));
    assert!(!valid_interval(8192, &[(8192, 8193)], 0, 1, false, 0, 1));
    assert!(!valid_interval(8192, &[(3, 3)], 0, 1, false, 0, 1));
    assert!(!valid_interval(8192, &[], usize::MAX, 2, false, 0, 2));
    assert!(!valid_interval(8192, &[], 0, 2, false, usize::MAX, u64::MAX));
    assert!(!valid_interval(8192, &[], 8191, 2, false, 0, 2));
    assert!(!valid_interval(8192, &[], 0, 2, false, 1, 2));
    assert!(!valid_interval(8192, &[], 0, 0, false, 0, 0));
    assert!(valid_interval(8192, &[], 0, 8192, true, 0, 8192));
    assert!(!valid_interval(8192, &[], 1, 8191, true, 0, 8192));
    assert!(!valid_interval(8192, &[(2048, 3072)], 0, 8192, true, 0, 8192));
}

#[cfg(feature = "diagnostics")]
#[test]
#[ignore = "requires explicit D3D12 adapter"]
fn dr15_bounded_single_native_exact() {
    let host = host().expect("D3D12 device");
    let _submission = host.submitted.lock().unwrap_or_else(|e| e.into_inner());
    const N: usize = 8192;
    let card = host.uav_buffer(N as u64).expect("native buffer");
    let back = host.read_back_buffer(N as u64).expect("readback");
    let mut arena = Arena::new(host, 64 << 10).unwrap();
    let mut title = vec![0x31u8; N];
    let initial = Single::new(arena.capture(&title).unwrap(), card.clone(), N, &[], 0, true).unwrap();
    title[1024..2048].fill(0x79);
    let update = Single::new(arena.capture(&title[1024..2048]).unwrap(),
                            card.clone(), N, &[(2048, 3072)], 1024, false).unwrap();
    let expected = title.clone();
    title.fill(0xff);
    assert!(!arena.rewind_if_idle());
    assert!(Single::new(arena.capture(&[1; 16]).unwrap(), card.clone(), N,
                        &[(2048, 3072)], 2040, false).is_none());
    let (a, first) = host.make_prelude().expect("initial");
    let (b, second) = host.make_prelude().expect("update");
    let (c, consumer) = host.make_prelude().expect("consumer");
    unsafe {
        a.Reset().unwrap(); first.Reset(&a, None).unwrap();
        initial.record(&first); first.Close().unwrap();
        host.queue.ExecuteCommandLists(&[Some(first.cast().unwrap())]);
        b.Reset().unwrap(); second.Reset(&b, None).unwrap();
        update.record(&second); second.Close().unwrap();
        host.queue.ExecuteCommandLists(&[Some(second.cast().unwrap())]);
        c.Reset().unwrap(); consumer.Reset(&c, None).unwrap();
        consumer.CopyBufferRegion(&back, 0, &card, 0, N as u64);
        consumer.Close().unwrap();
        host.queue.ExecuteCommandLists(&[Some(consumer.cast().unwrap())]);
        let fence: ID3D12Fence = host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let event = CreateEventW(None, false, false, None).unwrap();
        host.queue.Signal(&fence, 1).unwrap();
        fence.SetEventOnCompletion(1, event).unwrap();
        assert_eq!(WaitForSingleObject(event, 60_000).0, 0);
        let _ = windows::Win32::Foundation::CloseHandle(event);
        assert!(host.device.GetDeviceRemovedReason().is_ok());
        let completed = fence.GetCompletedValue();
        assert!(completed >= 1 && completed != u64::MAX);
        let mut data = std::ptr::null_mut();
        back.Map(0, None, Some(&mut data)).unwrap();
        assert!(!data.is_null());
        assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(), N), expected.as_slice());
        back.Unmap(0, None);
        initial.finish();
        update.finish();
    }
    assert!(arena.rewind_if_idle());
    let reused = arena.capture(&[0x42; 64]).unwrap();
    assert_eq!(reused.offset, 0);
    drop(reused);
    arena.finish();
    let mut bounded = Arena::new(host, 256).unwrap();
    let full = bounded.capture(&[0x11; 256]).unwrap();
    assert!(bounded.capture(&[0x22; 1]).is_none());
    assert!(!bounded.rewind_if_idle());
    drop(full);
    let next = bounded.capture(&[0x33; 16]).unwrap();
    assert_eq!(next.offset, 0);
    drop(next);
    bounded.finish();
    println!("DR15_BOUNDED_SINGLE_NATIVE_EXACT bytes={N}");
}
