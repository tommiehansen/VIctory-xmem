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
    Ordered(VecDeque<(u64, Single)>, u64),
    Many(Vec<Single>, Vec<(usize, usize, usize, usize)>),
    Title(Memory, ID3D12Resource, Vec<(usize,usize)>, u64),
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
        let began = crate::clock::Instant::now();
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
            STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
            return Ok(Some(Batch(BatchData::One(write))));
        }
        // Full ordered bursts detach the actual event queue. Do not copy
        // each Single into a second Vec or allocate a second range plan.
        // Partial historical cuts and overlapping writes retain the
        // original overlay path. The packing timer still covers all work.
        if count == self.pending.len() {
            let mut end = 0;
            let ordered = self.pending.iter().all(|(_, write)| {
                let disjoint = write.at >= end;
                end = write.at + write.capture.len;
                disjoint
            });
            if ordered {
                let bytes = self.pending_bytes as u64;
                let writes = std::mem::take(&mut self.pending);
                self.pending_bytes = 0;
                self.consumed = cut.revision;
                STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
                return Ok(Some(Batch(BatchData::Ordered(writes, bytes))));
            }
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
        STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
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

// Only the authoritative, sorted dirty ranges of one canonical shadow.
// The actual allocation and original dirty plan transfer into the flight.
// No per-range Arc/COM clone, extra plan allocation or scatter conversion.
pub(in crate::host) fn snapshot_shadow(
    host: &Host, dirty: &mut [(Arc<Shadow>, Vec<(usize, usize)>)],
) -> Option<Batch> {
    if !crate::semantic_title::native_enabled() { return None; }
    let [(shadow, ranges)] = dirty else { return None; };
    if ranges.is_empty() || ranges.len() > crate::semantic_title::MAX_NATIVE_RANGES {
        return None;
    }
    let began = crate::clock::Instant::now();
    if !shadow.native_upload_ranges(ranges) { return None; }
    let mut total = 0usize;
    let mut bytes = 0usize;
    for &(a,b) in ranges.iter() {
        let n = b.checked_sub(a)?;
        bytes = bytes.checked_add(n)?;
        total = total.checked_add(n.checked_add(15)? & !15)?;
    }
    if total == 0 || total > 256 << 10 { return None; }
    let memory = memory(host, total as u64)?;
    // SAFETY: exact same refreshed CPU-side source contract as send::take.
    // The dirty plan is still intact and no GPU copy is recorded until
    // all data has been copied and the producer cut confirmed again.
    let mut offset = 0usize;
    for &(a,b) in ranges.iter() {
        let n = b-a;
        unsafe {
            std::ptr::copy_nonoverlapping(shadow.card_data().add(a),
                (memory.data as *mut u8).add(offset),n);
        }
        offset += (n+15)&!15;
    }
    #[cfg(target_arch="x86_64")]
    unsafe { std::arch::x86_64::_mm_sfence(); }
    #[cfg(not(target_arch="x86_64"))]
    std::sync::atomic::fence(Ordering::SeqCst);
    if !crate::semantic_title::confirm_native(shadow.span().0 as usize,ranges) {
        STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
        give_back(memory);
        return None;
    }
    let ranges = std::mem::take(ranges);
    STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    Some(Batch(BatchData::Title(memory,shadow.buffer.clone(),ranges,bytes as u64)))
}

impl Batch {
    pub(in crate::host) fn destination(&self) -> &ID3D12Resource {
        match &self.0 {
            BatchData::One(write) => &write.destination,
            BatchData::Ordered(writes, _) => &writes.front().expect("nonempty ordered batch").1.destination,
            BatchData::Many(writes, _) => &writes[0].destination,
            BatchData::Title(_,destination,_,_) => destination,
        }
    }

    pub(in crate::host) fn counts(&self) -> (u64, u64) {
        match &self.0 {
            BatchData::One(write) => (write.capture.len as u64, 1),
            BatchData::Ordered(writes, bytes) => (*bytes, writes.len() as u64),
            BatchData::Many(_, ranges) => (ranges.iter().map(|(a, b, _, _)| (b - a) as u64).sum(), ranges.len() as u64),
            BatchData::Title(_,_,ranges,bytes) => (*bytes,ranges.len() as u64),
        }
    }

    pub(in crate::host) fn title_ranges(&self) -> Option<&[(usize,usize)]> {
        match &self.0 {
            BatchData::Title(_,_,ranges,_) => Some(ranges),
            _ => None,
        }
    }

    // The unchanged host CardPlan owns this batch through the consumer fence.
    pub(in crate::host) unsafe fn record(&self, list: &ID3D12GraphicsCommandList) {
        match &self.0 {
            BatchData::One(write) => unsafe { write.record(list); },
            BatchData::Ordered(writes, _) => {
                for (_, write) in writes { unsafe { write.record(list); } }
            }
            BatchData::Title(memory,destination,ranges,_) => {
                let mut offset = 0usize;
                for &(a,b) in ranges {
                    let n=b-a;
                    unsafe { list.CopyBufferRegion(destination,a as u64,
                        &memory.buffer,offset as u64,n as u64); }
                    offset += (n+15)&!15;
                }
            }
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
            BatchData::Ordered(writes, _) => {
                for (_, write) in writes { unsafe { write.finish(); } }
            }
            BatchData::Many(writes, _) => {
                for write in writes { unsafe { write.finish(); } }
            }
            BatchData::Title(memory,_,_,_) => give_back(memory),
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

#[cfg(all(test, feature = "diagnostics"))]
fn read_exact_back(host: &Host, back: &ID3D12Resource, expected: &[u8]) {
    unsafe {
        assert!(host.device.GetDeviceRemovedReason().is_ok());
        let mut data = std::ptr::null_mut();
        back.Map(0, None, Some(&mut data)).unwrap();
        assert!(!data.is_null());
        assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(), expected.len()), expected);
        back.Unmap(0, None);
    }
}

#[cfg(all(test, feature = "diagnostics"))]
fn consumer(host: &Host, replica: &mut Replica, cut: Cut, back: &ID3D12Resource) {
    let list = host.new_list().expect("native consumer");
    list.keep(replica.resource());
    list.keep(back);
    unsafe {
        list.list.CopyBufferRegion(back, 0, replica.resource(), 0, replica.width as u64);
    }
    list.close();
    unsafe { host.execute_native(&list, replica, cut); }
    list.reset();
}

#[cfg(all(test, feature = "diagnostics"))]
#[test]
#[ignore = "explicit D3D12 adapter"]
fn dr15_native_cardplan_exact() {
    let host = host().expect("native device");
    let mut expected = vec![0x31u8; 8192];
    let mut replica = Replica::new(host, &expected).unwrap();
    let old = replica.cut();
    let back = host.read_back_buffer(expected.len() as u64).unwrap();
    let mut source = [0x81u8; 128];
    assert!(replica.announce(host, 256, &source));
    source.fill(0x82);
    assert!(replica.announce(host, 320, &source));
    source.fill(0x83);
    assert!(replica.announce(host, 288, &source));
    source.fill(0xff);
    let next = replica.cut();
    // Original older boundary must see only its immutable initial seed.
    consumer(host, &mut replica, old, &back);
    read_exact_back(host, &back, &expected);
    expected[256..288].fill(0x81);
    expected[288..416].fill(0x83);
    expected[416..448].fill(0x82);
    consumer(host, &mut replica, next, &back);
    read_exact_back(host, &back, &expected);
    assert!(replica.prepare(old).is_err());
    // A cut cannot be replayed against a new owner or future revision.
    let other = Replica::new(host, &[0x11; 64]).unwrap();
    assert!(replica.prepare(other.cut()).is_err());
    assert!(replica.prepare(Cut { revision: u64::MAX, epoch: next.epoch }).is_err());
    assert!(replica.prepare(next).unwrap().is_none());
    consumer(host, &mut replica, next, &back);
    read_exact_back(host, &back, &expected);
    assert!(!replica.announce(host, 8191, &[1, 2]));
    assert!(replica.prepare(replica.cut()).is_err());
    assert!(!replica.announce(host, 0, &[1]));
    // A separate replica proves the ordered path really detaches the
    // existing queue and never aliases the overlap or singleton plans.
    let mut ordered = Replica::new(host, &[0; 8192]).unwrap();
    let seed = ordered.prepare(ordered.cut()).unwrap().unwrap();
    assert!(matches!(&seed.0, BatchData::One(_)));
    drop(seed);
    for i in 0..32 { assert!(ordered.announce(host, i * 128, &[i as u8; 64])); }
    let cut = ordered.cut();
    let batch = ordered.prepare(cut).unwrap().unwrap();
    assert!(matches!(&batch.0, BatchData::Ordered(writes, 2048) if writes.len() == 32));
    assert_eq!(batch.counts(), (2048,32));
    assert!(ordered.pending.is_empty());
    drop(batch);
    assert!(ordered.announce(host, 256, &[0x81;128]));
    assert!(ordered.announce(host, 320, &[0x82;128]));
    let batch = ordered.prepare(ordered.cut()).unwrap().unwrap();
    assert!(matches!(&batch.0, BatchData::Many(..)));
    assert_eq!(batch.counts(), (192,2));
    drop(batch);
    println!("DR15_NATIVE_ORDERED_EXACT runs=32 bytes=2048 overlay=1");
    println!("DR15_NATIVE_CARDPLAN_EXACT historical=1 overlap=1 foreign_cut=1 future_cut=1 stale_cut=1 poison=1 clean=1");
}

#[cfg(all(test, feature = "diagnostics"))]
#[test]
#[ignore = "explicit D3D12 adapter; source-independent replay"]
fn dr15_native_cardplan_replay_exact() {
    use windows_sys::Win32::System::Memory::{VirtualAlloc,MEM_COMMIT,MEM_RESERVE,PAGE_READWRITE};
    let host = host().expect("native device");
    let n = 1 << 20usize;
    let stride = n / 16;
    let dense = (2 * stride).min(1 << 20);
    const WARM: usize = 16;
    let frames = 1024usize;
    let base = unsafe { VirtualAlloc(std::ptr::null(), n, MEM_COMMIT | MEM_RESERVE | 0x20_0000, PAGE_READWRITE) } as usize;
    assert_ne!(base, 0);
    crate::watch::title_memory_allocated(base, n);
    let mut expected = vec![0x31u8; n];
    unsafe { std::ptr::copy_nonoverlapping(expected.as_ptr(), base as *mut u8, n); }
    let mut replica = Replica::new(host, &expected).expect("exclusive native resource");
    let back = host.read_back_buffer(n as u64).expect("readback");
    let list = host.new_list().expect("consumer list");
    let mut metrics = [[0u64;13];4];
    let mut samples: [Vec<u64>;4] = std::array::from_fn(|_| Vec::with_capacity(frames / 4));
    let mut trace = Vec::with_capacity(frames);
    for frame in 0..WARM + frames {
        let kind = frame % 4;
        let ranges: Vec<(usize,usize)> = match kind {
            0 => Vec::new(),
            1 => vec![((frame%16)*stride+128,64)],
            2 => vec![((frame%7)*stride,dense)],
            _ if frame==3 => (0..32).map(|i|(i*(stride/2)+256,64)).collect(),
            _ => (0..16).map(|i|(i*stride+256+(frame%8)*64,64)).collect(),
        };
        let _ = crate::shadow::card_stats();
        for v in &STATS { v.store(0, Ordering::Relaxed); }
        SUBMISSION_US[0].store(0, Ordering::Relaxed);
        SUBMISSION_US[1].store(0, Ordering::Relaxed);
        let begin = std::time::Instant::now();
        let mut announce_calls = 0u64;
        for (at,len) in ranges {
            announce_calls += 1;
            let value = (frame+64) as u8;
            expected[at..at+len].fill(value);
            unsafe { std::ptr::write_bytes((base+at) as *mut u8,value,len); }
            // This fixture owns the mapped memory exclusively. A real title
            // producer must establish the same stable-byte contract first.
            let source = unsafe { std::slice::from_raw_parts((base+at) as *const u8,len) };
            assert!(replica.announce(host,at,source));
        }
        let raw_announce_ns = begin.elapsed().as_nanos() as u64;
        assert_eq!(announce_calls,match kind {0=>0,1|2=>1,3 if frame==3=>32,_=>16});
        let announce_ns = if announce_calls==0 {0} else {raw_announce_ns};
        let cut = replica.cut();
        list.keep(replica.resource());
        list.keep(&back);
        unsafe { list.list.CopyBufferRegion(&back,0,replica.resource(),0,n as u64); }
        list.close();
        unsafe { host.execute_native(&list,&mut replica,cut); }
        let wall_ns = begin.elapsed().as_nanos() as u64;
        let prep_us = SUBMISSION_US[0].swap(0,Ordering::Relaxed);
        let gpu_interval_us = SUBMISSION_US[1].swap(0,Ordering::Relaxed);
        let [raw_bytes,raw_runs,scatter_words,pack_us] = STATS.each_ref().map(|v|v.swap(0,Ordering::Relaxed));
        let [bytes,runs,_,_] = crate::shadow::card_stats();
        if frame>=WARM {
            let expected_runs = match kind {0=>0,1|2=>1,_=>16};
            let expected_bytes = match kind {0=>0,1=>64,2=>dense as u64,_=>16*64};
            assert_eq!((bytes,runs,raw_bytes,raw_runs,scatter_words),(expected_bytes,expected_runs,expected_bytes,expected_runs,0));
            let m=&mut metrics[kind];
            m[0]+=1;m[1]+=announce_ns;m[2]+=prep_us;m[3]+=wall_ns;m[4]+=bytes;m[5]+=runs;
            m[6]+=gpu_interval_us;m[7]+=raw_bytes;m[8]+=raw_runs;m[9]+=scatter_words;m[10]+=pack_us;
            m[11]+=raw_announce_ns;m[12]+=announce_calls;
            samples[kind].push(wall_ns);
            trace.push((kind,frame,wall_ns,announce_ns,prep_us,gpu_interval_us,pack_us,raw_announce_ns,announce_calls));
        }
        read_exact_back(host,&back,&expected);
        list.reset();
    }
    for (kind,frame,wall_ns,announce_ns,prep_us,gpu_interval_us,pack_us,raw_announce_ns,announce_calls) in trace {
        println!("DR15_SAMPLE mode=semantic scenario={kind} frame={frame} wall_ns={wall_ns} announce_ns={announce_ns} prep_us={prep_us} gpu_interval_us={gpu_interval_us} pack_us={pack_us} raw_announce_ns={raw_announce_ns} announce_calls={announce_calls}");
    }
    for (i,(kind,m)) in ["clean","sparse","dense","burst"].iter().zip(metrics).enumerate() {
        assert_eq!(m[0],(frames/4) as u64);
        let sample=&mut samples[i]; sample.sort_unstable();
        let median=(sample[sample.len()/2-1]+sample[sample.len()/2])/2;
        let p95=sample[(sample.len()*95).div_ceil(100)-1];
        println!("DR15_REPLAY mode=semantic scenario={kind} frames={} announce_ns={} prep_us={} wall_ns={} logical_bytes={} ranges={} gpu_interval_us={} raw_bytes={} raw_runs={} scatter_words={} pack_us={} raw_announce_ns={} announce_calls={} p50_wall_ns={median} p95_wall_ns={p95} exact=1",m[0],m[1],m[2],m[3],m[4],m[5],m[6],m[7],m[8],m[9],m[10],m[11],m[12]);
    }
    println!("DR15_NATIVE_CARDPLAN_REPLAY_EXACT scope=exclusive_read_only_synchronous");
    println!("DR15_REPLAY_EXACT mode=semantic frames={frames} warmup={WARM} bytes={n}");
}
