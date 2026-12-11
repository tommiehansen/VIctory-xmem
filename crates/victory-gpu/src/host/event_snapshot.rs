// SPDX-License-Identifier: GPL-3.0-or-later
//! Immutable native capture proof using the existing recording-owned lifetime.
//! Not connected to semantic ownership, engine events or refresh bypass.

use super::{Host, HostList};
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use windows::Win32::Graphics::Direct3D12::*;

const LIMIT: u64 = 64 << 20;
const GRANULE: u64 = 64 << 10;
static LIVE: AtomicU64 = AtomicU64::new(0);

struct Charge(u64);
impl Charge {
    fn reserve(len: usize) -> Option<Self> {
        let bytes = u64::try_from(len).ok()?.checked_next_multiple_of(GRANULE)?;
        if bytes == 0 { return None; }
        LIVE.fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
            n.checked_add(bytes).filter(|&v| v <= LIMIT)
        }).ok()?;
        Some(Self(bytes))
    }
}
impl Drop for Charge {
    fn drop(&mut self) {
        LIVE.fetch_sub(self.0, Ordering::AcqRel);
    }
}

enum Backing {
    Fresh(ID3D12Resource),
    Pooled(super::send::SnapshotMemory),
}

impl Backing {
    fn resource(&self) -> &ID3D12Resource {
        match self {
            Self::Fresh(buffer) => buffer,
            Self::Pooled(memory) => memory.resource(),
        }
    }
}

struct Storage {
    backing: Backing,
    len: usize,
    _charge: Charge,
}

/// No writable mapping or mutable resource handle is exposed after capture.
#[derive(Clone)]
pub(super) struct Snapshot(Arc<Storage>);

impl Snapshot {
    /// Caller supplies a stable event-time byte slice, not a live title pointer.
    pub(super) fn capture(host: &Host, bytes: &[u8]) -> Option<Self> {
        let charge = Charge::reserve(bytes.len())?;
        let (buffer, dst) = host.upload_buffer(bytes.len() as u64)?;
        if dst.is_null() {
            unsafe { buffer.Unmap(0, None); }
            return None;
        }
        // The upload resource is freshly allocated and exclusively mapped.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
            #[cfg(target_arch = "x86_64")]
            std::arch::x86_64::_mm_sfence();
            #[cfg(not(target_arch = "x86_64"))]
            std::sync::atomic::fence(Ordering::SeqCst);
            buffer.Unmap(0, None);
        }
        Some(Self(Arc::new(Storage {
            backing: Backing::Fresh(buffer), len: bytes.len(), _charge: charge,
        })))
    }

    // Diagnostic candidate: reuse the existing send pool with exact capacity
    // accounting. No runtime admission or change to the fresh baseline.
    pub(super) fn capture_pooled(host: &Host, bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() || bytes.len() as u64 > LIMIT { return None; }
        let size = bytes.len().max(GRANULE as usize).checked_next_power_of_two()?;
        let charge = Charge::reserve(size)?;
        let memory = super::send::capture_snapshot(host, bytes, size as u64)?;
        Some(Self(Arc::new(Storage {
            backing: Backing::Pooled(memory), len: bytes.len(), _charge: charge,
        })))
    }

    /// The caller orders this recording before its consumer and provides a
    /// valid COPY_DEST buffer. The list retains both resources until reset
    /// following its last execution; a discarded recording releases them too.
    pub(super) unsafe fn record_copy(&self, list: &HostList, dest: &ID3D12Resource,
        dst: u64, from: usize, len: usize) -> bool {
        if len == 0 || !from.checked_add(len).is_some_and(|end| end <= self.0.len) {
            return false;
        }
        let desc = unsafe { dest.GetDesc() };
        if desc.Dimension != D3D12_RESOURCE_DIMENSION_BUFFER ||
            !dst.checked_add(len as u64).is_some_and(|end| end <= desc.Width) {
            return false;
        }
        list.hold(Box::new((self.0.clone(), dest.clone())));
        unsafe { list.list.CopyBufferRegion(dest, dst, self.0.backing.resource(), from as u64, len as u64); }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_charge_is_bounded_and_released() {
        assert!(Charge::reserve(0).is_none());
        assert!(Charge::reserve(usize::MAX).is_none());
        assert!(Charge::reserve(LIMIT as usize + 1).is_none());
        let before = LIVE.load(Ordering::Acquire);
        let charge = Charge::reserve(1).unwrap();
        assert_eq!(LIVE.load(Ordering::Acquire), before + GRANULE);
        drop(charge);
        assert_eq!(LIVE.load(Ordering::Acquire), before);
    }

    #[test]
    #[ignore = "requires native D3D12; use explicit WARP or physical AMD GPU"]
    fn immutable_snapshots_survive_recording_and_completion() {
        immutable_snapshots_survive_recording_and_completion_with(Snapshot::capture);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; pooled snapshot lifetime"]
    fn pooled_immutable_snapshots_survive_recording_and_completion() {
        immutable_snapshots_survive_recording_and_completion_with(Snapshot::capture_pooled);
    }

    fn immutable_snapshots_survive_recording_and_completion_with(capture: fn(&Host, &[u8]) -> Option<Snapshot>) {
        let host = super::super::host().expect("requires D3D12");
        let list = host.new_list().expect("native command list");
        let n = 64usize << 10;
        let mut bytes: Vec<u8> = (0..n).map(|i| (i ^ (i >> 8)) as u8).collect();
        let original = bytes.clone();
        let first = capture(host, &bytes).unwrap();
        for b in &mut bytes { *b = !*b; }
        let second = capture(host, &bytes).unwrap();
        let expected_second = bytes.clone();
        bytes.fill(0);
        let back = host.read_back_buffer((2 * n) as u64).unwrap();
        let first_weak = Arc::downgrade(&first.0);
        let second_weak = Arc::downgrade(&second.0);
        unsafe {
            assert!(!first.record_copy(&list, &back, 0, n, 1));
            assert!(!first.record_copy(&list, &back, u64::MAX, 0, 1));
            assert!(!first.record_copy(&list, &back, 0, 0, 0));
            assert!(first.record_copy(&list, &back, 0, 0, n));
            assert!(second.record_copy(&list, &back, n as u64, 0, n));
        }
        drop(first);
        drop(second);
        assert!(first_weak.upgrade().is_some() && second_weak.upgrade().is_some());
        let prior = super::super::fence_sent();
        list.close();
        host.execute(&[&list]);
        let sent = super::super::fence_sent();
        let completed = super::super::fence_completed();
        assert!(sent > prior && completed != u64::MAX && completed >= sent);
        unsafe { host.device.GetDeviceRemovedReason().unwrap(); }
        assert!(first_weak.upgrade().is_some() && second_weak.upgrade().is_some());
        unsafe {
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            assert!(!data.is_null());
            let actual = std::slice::from_raw_parts(data.cast::<u8>(), 2 * n);
            assert_eq!(&actual[..n], original.as_slice());
            assert_eq!(&actual[n..], expected_second.as_slice());
            back.Unmap(0, None);
        }
        list.reset();
        assert!(first_weak.upgrade().is_none() && second_weak.upgrade().is_none());
    }

    use super::super::fence_completion_proven;

    #[test]
    fn snapshot_completion_rejects_removed_device_sentinel() {
        assert!(!fence_completion_proven(0, 1, true));
        assert!(!fence_completion_proven(u64::MAX, 1, true));
        assert!(!fence_completion_proven(1, 1, false));
        assert!(!fence_completion_proven(1, 0, true));
        assert!(fence_completion_proven(1, 1, true));
        assert!(fence_completion_proven(2, 1, true));
    }

    #[test]
    #[ignore = "requires native D3D12; isolated exact test"]
    fn discarded_snapshot_recordings_release_ownership() {
        discarded_snapshot_recordings_release_ownership_with(Snapshot::capture);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; pooled snapshot lifetime"]
    fn pooled_discarded_snapshot_recordings_release_ownership() {
        discarded_snapshot_recordings_release_ownership_with(Snapshot::capture_pooled);
    }

    fn discarded_snapshot_recordings_release_ownership_with(capture: fn(&Host, &[u8]) -> Option<Snapshot>) {
        let host = super::super::host().expect("requires D3D12");
        let list = host.new_list().unwrap();
        let data = vec![0x5a; 4096];
        let back = host.read_back_buffer(data.len() as u64).unwrap();
        let before = LIVE.load(Ordering::Acquire);
        let snap = capture(host, &data).unwrap();
        let weak = Arc::downgrade(&snap.0);
        unsafe { assert!(snap.record_copy(&list, &back, 0, 0, data.len())); }
        drop(snap);
        assert!(weak.upgrade().is_some());
        list.close();
        list.reset(); // never submitted
        assert!(weak.upgrade().is_none());
        assert_eq!(LIVE.load(Ordering::Acquire), before);
        let snap = capture(host, &data).unwrap();
        let weak = Arc::downgrade(&snap.0);
        unsafe { assert!(snap.record_copy(&list, &back, 0, 0, data.len())); }
        drop(snap);
        list.close();
        drop(list); // another never-submitted recording
        assert!(weak.upgrade().is_none());
        assert_eq!(LIVE.load(Ordering::Acquire), before);
    }

    #[test]
    #[ignore = "requires native D3D12; isolated queue with delayed completion"]
    fn snapshot_retained_until_delayed_queue_and_replay_complete() {
        snapshot_retained_until_delayed_queue_and_replay_complete_with(Snapshot::capture);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; pooled snapshot lifetime"]
    fn pooled_snapshot_retained_until_delayed_queue_and_replay_complete() {
        snapshot_retained_until_delayed_queue_and_replay_complete_with(Snapshot::capture_pooled);
    }

    fn snapshot_retained_until_delayed_queue_and_replay_complete_with(capture: fn(&Host, &[u8]) -> Option<Snapshot>) {
        use windows::core::Interface;
        use std::time::{Duration, Instant};

        let host = super::super::host().expect("requires D3D12");
        let list = host.new_list().unwrap();
        let n = 64usize << 10;
        let mut data: Vec<u8> = (0..n).map(|i| (i ^ (i >> 7)) as u8).collect();
        let expected = data.clone();
        let before = LIVE.load(Ordering::Acquire);
        let snap = capture(host, &data).unwrap();
        let weak = Arc::downgrade(&snap.0);
        let back = host.read_back_buffer(n as u64).unwrap();
        unsafe { assert!(snap.record_copy(&list, &back, 0, 0, n)); }
        drop(snap);
        data.fill(0x33);
        list.close();
        unsafe {
            // Independent native queue: test actual D3D12 lifetime, not the
            // engine's asynchronous submission/retirement scheduler.
            let queue: ID3D12CommandQueue = host.device.CreateCommandQueue(
                &D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                    ..Default::default() }).unwrap();
            let gate: ID3D12Fence = host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let done: ID3D12Fence = host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let native: ID3D12CommandList = list.list.cast().unwrap();
            let wait_done = |target| {
                let deadline = Instant::now() + Duration::from_secs(10);
                loop {
                    let completed = done.GetCompletedValue();
                    let device_ok = host.device.GetDeviceRemovedReason().is_ok();
                    if fence_completion_proven(completed, target, device_ok) { break; }
                    if !device_ok || completed == u64::MAX || Instant::now() >= deadline {
                        // Fail the isolated test without unwinding in-flight resources.
                        eprintln!("snapshot completion unproven: target={target} completed={completed} device_ok={device_ok}");
                        std::process::abort();
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
            };
            for target in 1..=2 {
                queue.Wait(&gate, target).unwrap();
                queue.ExecuteCommandLists(&[Some(native.clone())]);
                if queue.Signal(&done, target).is_err() { std::process::abort(); }
                std::thread::sleep(Duration::from_millis(20));
                let pending = done.GetCompletedValue() == target - 1;
                let retained = weak.upgrade().is_some() &&
                    LIVE.load(Ordering::Acquire) == before + GRANULE;
                if gate.Signal(target).is_err() { std::process::abort(); }
                wait_done(target);
                assert!(pending && retained, "delayed execution must retain snapshot");
                let mut ptr = std::ptr::null_mut();
                back.Map(0, None, Some(&mut ptr)).unwrap();
                assert!(!ptr.is_null());
                let exact = std::slice::from_raw_parts(ptr.cast::<u8>(), n) == expected.as_slice();
                back.Unmap(0, None);
                assert!(exact, "replay {target} differs");
                assert!(weak.upgrade().is_some());
            }
        }
        list.reset();
        assert!(weak.upgrade().is_none());
        assert_eq!(LIVE.load(Ordering::Acquire), before);
    }


    #[test]
    #[ignore = "requires isolated native D3D12 host and real relay"]
    fn snapshot_retained_until_engine_flight_finishes() {
        snapshot_retained_until_engine_flight_finishes_with(Snapshot::capture);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; pooled snapshot lifetime"]
    fn pooled_snapshot_retained_until_engine_flight_finishes() {
        snapshot_retained_until_engine_flight_finishes_with(Snapshot::capture_pooled);
    }

    fn snapshot_retained_until_engine_flight_finishes_with(capture: fn(&Host, &[u8]) -> Option<Snapshot>) {
        use std::time::{Duration, Instant};
        use super::super::{fence_completed, fence_sent, submissions};

        let host = super::super::host().expect("requires D3D12");
        let list = host.new_list().unwrap();
        let data: Vec<u8> = (0..65536).map(|i| (i ^ (i >> 7)) as u8).collect();
        let before = LIVE.load(Ordering::Acquire);
        let snap = capture(host, &data).unwrap();
        let weak = Arc::downgrade(&snap.0);
        let back = host.read_back_buffer(data.len() as u64).unwrap();
        unsafe { assert!(snap.record_copy(&list, &back, 0, 0, data.len())); }
        drop(snap);
        list.close();

        // The real host queue, not the independent diagnostic queue.
        // Abort the isolated process if a wait unexpectedly blocks rather
        // than unwinding with potentially live GPU resources.
        let (stop, watch) = std::sync::mpsc::channel::<()>();
        let watchdog = std::thread::spawn(move || {
            if watch.recv_timeout(Duration::from_secs(15)).is_err() {
                eprintln!("engine flight completion not proven before timeout");
                std::process::abort();
            }
        });
        let (started_before, finished_before) = submissions();
        assert_eq!(started_before, finished_before);
        let sent_before = fence_sent();
        let gate: ID3D12Fence = unsafe {
            host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap()
        };
        unsafe { host.queue.Wait(&gate, 1).unwrap(); }
        let number = host.execute_own(&list);
        let sent = fence_sent();
        let completed = fence_completed();
        let pending = number > started_before && sent > sent_before &&
            completed != u64::MAX && completed < sent && submissions().1 < number;
        let retained = weak.upgrade().is_some() &&
            LIVE.load(Ordering::Acquire) == before + GRANULE;
        // Release the gate before checking assertions or unwinding.
        if unsafe { gate.Signal(1) }.is_err() { std::process::abort(); }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let device_ok = unsafe { host.device.GetDeviceRemovedReason() }.is_ok();
            let completed = fence_completed();
            if fence_completion_proven(completed, sent, device_ok) &&
                submissions().1 >= number { break; }
            if !device_ok || completed == u64::MAX || Instant::now() >= deadline {
                std::process::abort();
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        stop.send(()).unwrap();
        watchdog.join().unwrap();
        assert!(pending && retained, "engine flight must retain pending snapshot");
        assert!(weak.upgrade().is_some());
        unsafe {
            let mut ptr = std::ptr::null_mut();
            back.Map(0, None, Some(&mut ptr)).unwrap();
            assert!(!ptr.is_null());
            let exact = std::slice::from_raw_parts(ptr.cast::<u8>(), data.len()) == data.as_slice();
            back.Unmap(0, None);
            assert!(exact);
        }
        list.reset();
        assert!(weak.upgrade().is_none());
        assert_eq!(LIVE.load(Ordering::Acquire), before);
    }


    #[test]
    #[ignore = "requires isolated native D3D12 host and automatic list recycler"]
    fn snapshot_retained_until_detached_flight_recycled() {
        snapshot_retained_until_detached_flight_recycled_with(Snapshot::capture);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; pooled snapshot lifetime"]
    fn pooled_snapshot_retained_until_detached_flight_recycled() {
        snapshot_retained_until_detached_flight_recycled_with(Snapshot::capture_pooled);
    }

    fn snapshot_retained_until_detached_flight_recycled_with(capture: fn(&Host, &[u8]) -> Option<Snapshot>) {
        use std::time::{Duration, Instant};
        use super::super::{fence_completed, fence_sent, submissions, BURY_LAG};

        let host = super::super::host().expect("requires D3D12");
        let list = host.new_list().unwrap();
        let data: Vec<u8> = (0..65536).map(|i| (i ^ (i >> 5)) as u8).collect();
        let before = LIVE.load(Ordering::Acquire);
        let snap = capture(host, &data).unwrap();
        let weak = Arc::downgrade(&snap.0);
        let back = host.read_back_buffer(data.len() as u64).unwrap();
        unsafe { assert!(snap.record_copy(&list, &back, 0, 0, data.len())); }
        drop(snap);
        list.close();
        let (stop, watch) = std::sync::mpsc::channel::<()>();
        let watchdog = std::thread::spawn(move || {
            if watch.recv_timeout(Duration::from_secs(30)).is_err() {
                eprintln!("detached flight recycling timed out");
                std::process::abort();
            }
        });
        let (started_before, finished_before) = submissions();
        assert_eq!(started_before, finished_before);
        let gate: ID3D12Fence = unsafe {
            host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap()
        };
        unsafe { host.queue.Wait(&gate, 1).unwrap(); }
        let sent_before = fence_sent();
        host.execute_parts(vec![crate::list::Detached::from_host_for_test(list)], vec![0], &[]);
        let (number, finished) = submissions();
        let sent = fence_sent();
        let completed = fence_completed();
        let pending = number > started_before && finished < number &&
            sent > sent_before && completed != u64::MAX && completed < sent;
        let retained = weak.upgrade().is_some() &&
            LIVE.load(Ordering::Acquire) == before + GRANULE;
        if unsafe { gate.Signal(1) }.is_err() { std::process::abort(); }
        super::super::settle_for_fence();
        assert!(fence_completion_proven(fence_completed(), sent,
            unsafe { host.device.GetDeviceRemovedReason() }.is_ok()));
        assert!(submissions().1 >= number);
        assert!(pending && retained);
        // The normal lag still owns the detached recording after landing.
        assert!(weak.upgrade().is_some());
        unsafe {
            let mut ptr = std::ptr::null_mut();
            back.Map(0, None, Some(&mut ptr)).unwrap();
            assert!(!ptr.is_null());
            let exact = std::slice::from_raw_parts(ptr.cast::<u8>(), data.len()) == data.as_slice();
            back.Unmap(0, None);
            assert!(exact);
        }
        // Advance the actual relay's landed backlog without bypassing its
        // normal lag or directly resetting the detached recording.
        let empty = host.new_list().unwrap();
        empty.close();
        for _ in 0..=BURY_LAG {
            assert_ne!(host.execute_own(&empty), 0);
            super::super::settle_for_fence();
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        // Arc's strong count can reach zero before the resource and Charge
        // destructors finish on the recycler thread. Require both witnesses.
        while weak.upgrade().is_some() || LIVE.load(Ordering::Acquire) != before {
            if Instant::now() >= deadline {
                eprintln!("detached charge still live: {}", LIVE.load(Ordering::Acquire));
                std::process::abort();
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        empty.reset();
        stop.send(()).unwrap();
        watchdog.join().unwrap();
        assert!(weak.upgrade().is_none());
        assert_eq!(LIVE.load(Ordering::Acquire), before);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; exact fresh/pooled replay"]
    fn pooled_snapshot_replay_exact() {
        use std::time::Instant;

        const EVENTS: usize = 8;
        let host = super::super::host().expect("requires D3D12");
        let before = LIVE.load(Ordering::Acquire);
        let full = std::env::var("SGM_SNAPSHOT_BENCH").as_deref() == Ok("1");
        let frames = if full { 6 } else { 1 };
        for size in [4096usize, 65536, 1048576] {
            let list = host.new_list().unwrap();
            let back = host.read_back_buffer((size * EVENTS) as u64).unwrap();
            let mut input = vec![0u8; size];
            let mut expected = vec![0u8; size * EVENTS];
            let mut replay = |pooled: bool, block: &str, position: usize, frame: usize| {
                for (i, b) in expected.iter_mut().enumerate() {
                    *b = (i ^ (i >> 7) ^ (i / size * 31) ^ (frame * 13)) as u8;
                }
                let mut capture_ns = 0u128;
                let start = Instant::now();
                for event in 0..EVENTS {
                    let offset = event * size;
                    input.copy_from_slice(&expected[offset..offset + size]);
                    let began = Instant::now();
                    let snap = if pooled { Snapshot::capture_pooled(host, &input) }
                        else { Snapshot::capture(host, &input) }.expect("capture");
                    capture_ns += began.elapsed().as_nanos();
                    input.fill(0x5a);
                    unsafe { assert!(snap.record_copy(&list, &back, offset as u64, 0, size)); }
                }
                let capacity = size.max(GRANULE as usize).next_power_of_two();
                let charged = if pooled { capacity } else { size.next_multiple_of(GRANULE as usize) };
                assert_eq!(LIVE.load(Ordering::Acquire), before + (charged * EVENTS) as u64);
                let prior = super::super::fence_sent();
                list.close();
                host.execute(&[&list]);
                let total_ns = start.elapsed().as_nanos();
                let sent = super::super::fence_sent();
                assert!(sent > prior && fence_completion_proven(
                    super::super::fence_completed(), sent,
                    unsafe { host.device.GetDeviceRemovedReason() }.is_ok()));
                unsafe {
                    let mut ptr = std::ptr::null_mut();
                    back.Map(0, None, Some(&mut ptr)).unwrap();
                    assert!(!ptr.is_null());
                    let exact = std::slice::from_raw_parts(ptr.cast::<u8>(), expected.len()) == expected;
                    back.Unmap(0, None);
                    assert!(exact);
                }
                let retire = Instant::now();
                list.reset();
                let retire_ns = retire.elapsed().as_nanos();
                assert_eq!(LIVE.load(Ordering::Acquire), before);
                eprintln!("SGM_SNAPSHOT_REPLAY size={size} block={block} pos={position} frame={frame} pooled={} events={EVENTS} capture_ns={capture_ns} total_ns={total_ns} retire_ns={retire_ns} exact=1", pooled as u8);
            };
            for mode in [false, true] {
                for frame in 0..2 { replay(mode, "warmup", mode as usize, frame); }
            }
            for (block, modes) in [
                ("ABBA", [false, true, true, false]),
                ("BAAB", [true, false, false, true]),
                ("AAAA", [false, false, false, false]),
                ("BBBB", [true, true, true, true]),
            ] {
                for (pos, mode) in modes.into_iter().enumerate() {
                    for frame in 0..frames { replay(mode, block, pos, frame); }
                }
            }
        }
        assert_eq!(LIVE.load(Ordering::Acquire), before);
    }
    #[test]
    #[ignore = "requires isolated native D3D12; pooled capacity and exact tail"]
    fn pooled_snapshot_capacity_and_tail_exact() {
        let host = super::super::host().expect("requires D3D12");
        let before = LIVE.load(Ordering::Acquire);
        assert!(Snapshot::capture_pooled(host, &[]).is_none());
        let n = GRANULE as usize + 1;
        let input: Vec<u8> = (0..n).map(|i| (i ^ (i >> 8)) as u8).collect();
        let other: Vec<u8> = input.iter().map(|b| !b).collect();
        let first = Snapshot::capture_pooled(host, &input).unwrap();
        let second = Snapshot::capture_pooled(host, &other).unwrap();
        assert_eq!(LIVE.load(Ordering::Acquire), before + 4 * GRANULE);
        assert_eq!(unsafe { first.0.backing.resource().GetDesc().Width }, 2 * GRANULE);
        assert_eq!(unsafe { second.0.backing.resource().GetDesc().Width }, 2 * GRANULE);
        let list = host.new_list().unwrap();
        let back = host.read_back_buffer((2 * n) as u64).unwrap();
        unsafe {
            assert!(!first.record_copy(&list, &back, 0, n, 1));
            assert!(first.record_copy(&list, &back, 0, 0, n));
            assert!(second.record_copy(&list, &back, n as u64, 0, n));
        }
        drop(first);
        drop(second);
        assert_eq!(LIVE.load(Ordering::Acquire), before + 4 * GRANULE);
        let prior = super::super::fence_sent();
        list.close();
        host.execute(&[&list]);
        let sent = super::super::fence_sent();
        assert!(sent > prior && fence_completion_proven(
            super::super::fence_completed(), sent,
            unsafe { host.device.GetDeviceRemovedReason() }.is_ok()));
        unsafe {
            let mut ptr = std::ptr::null_mut();
            back.Map(0, None, Some(&mut ptr)).unwrap();
            assert!(!ptr.is_null());
            let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), 2 * n);
            assert_eq!(&bytes[..n], input.as_slice());
            assert_eq!(&bytes[n..], other.as_slice());
            back.Unmap(0, None);
        }
        list.reset();
        assert_eq!(LIVE.load(Ordering::Acquire), before);
    }
    #[test]
    #[ignore = "requires isolated native D3D12; mixed allocation budget"]
    fn pooled_snapshot_mixed_budget_exact() {
        use super::super::send::{give_back, test_ordinary_upload, test_upload_pool_counts};
        use std::time::Instant;

        let host = super::super::host().expect("requires D3D12");
        assert_eq!(LIVE.load(Ordering::Acquire), 0);
        let sizes = [32usize << 20, 16 << 20, 8 << 20, 4 << 20,
            2 << 20, 1 << 20, 512 << 10, 256 << 10, 128 << 10,
            4096, 65536];
        let expected_charge: u64 = sizes.iter().map(|&n|
            n.max(GRANULE as usize).next_power_of_two() as u64).sum();
        assert_eq!(expected_charge, LIMIT);
        let bytes: usize = sizes.iter().sum();
        let list = host.new_list().unwrap();
        let back = host.read_back_buffer(bytes as u64).unwrap();
        for round in 0..3 {
            let ordinary = test_ordinary_upload(host, 96 << 10).unwrap();
            let before = test_upload_pool_counts();
            let mut offset = 0usize;
            let mut charge = 0u64;
            let mut capture_ns = 0u128;
            for (index, size) in sizes.into_iter().enumerate() {
                let pattern = (round * 29 + index * 17 + 1) as u8;
                let data = vec![pattern; size];
                let start = Instant::now();
                let snap = Snapshot::capture_pooled(host, &data).expect("within budget");
                capture_ns += start.elapsed().as_nanos();
                charge += size.max(GRANULE as usize).next_power_of_two() as u64;
                assert_eq!(LIVE.load(Ordering::Acquire), charge);
                unsafe { assert!(snap.record_copy(&list, &back, offset as u64, 0, size)); }
                offset += size;
            }
            assert_eq!(offset, bytes);
            assert_eq!(LIVE.load(Ordering::Acquire), LIMIT);
            let full = test_upload_pool_counts();
            assert!(Snapshot::capture_pooled(host, &[1]).is_none());
            assert_eq!(test_upload_pool_counts(), full);
            give_back(ordinary);
            let prior = super::super::fence_sent();
            list.close();
            host.execute(&[&list]);
            let sent = super::super::fence_sent();
            assert!(sent > prior && fence_completion_proven(
                super::super::fence_completed(), sent,
                unsafe { host.device.GetDeviceRemovedReason() }.is_ok()));
            unsafe {
                let mut ptr = std::ptr::null_mut();
                back.Map(0, None, Some(&mut ptr)).unwrap();
                assert!(!ptr.is_null());
                let read = std::slice::from_raw_parts(ptr.cast::<u8>(), bytes);
                let mut off = 0usize;
                for (index, size) in sizes.into_iter().enumerate() {
                    let pattern = (round * 29 + index * 17 + 1) as u8;
                    assert!(read[off..off + size].iter().all(|&b| b == pattern));
                    off += size;
                }
                back.Unmap(0, None);
            }
            let start = Instant::now();
            list.reset();
            let retire_ns = start.elapsed().as_nanos();
            assert_eq!(LIVE.load(Ordering::Acquire), 0);
            let after = test_upload_pool_counts();
            assert!(after.1 <= 768 << 20 && after.1 <= after.0);
            eprintln!("SGM_POOL_BUDGET round={round} active_peak={charge} exact_bytes={bytes} alive_before={} alive_after={} spare_after={} new_allocations={} trim_delta={} capture_ns={capture_ns} retire_ns={retire_ns} exact=1",
                before.0, after.0, after.1, after.2 - before.2, after.3 - before.3);
        }
    }
    #[test]
    #[ignore = "requires isolated native D3D12; concurrent pooled captures"]
    fn pooled_snapshot_concurrent_budget_exact() {
        use super::super::send::{give_back, test_ordinary_upload, test_upload_pool_counts};
        use std::{sync::Barrier, time::Instant};

        const WORKERS: usize = 8;
        const SIZE: usize = 8 << 20;
        assert_eq!((WORKERS * SIZE) as u64, LIMIT);
        let host = super::super::host().expect("requires D3D12");
        assert_eq!(LIVE.load(Ordering::Acquire), 0);
        let list = host.new_list().unwrap();
        let back = host.read_back_buffer(LIMIT).unwrap();
        for round in 0..3 {
            let before = test_upload_pool_counts();
            let start = Barrier::new(WORKERS);
            let captured = std::thread::scope(|scope| {
                let mut jobs = Vec::new();
                for index in 0..WORKERS {
                    let start = &start;
                    jobs.push(scope.spawn(move || {
                        start.wait();
                        let pattern = (round * 31 + index * 19 + 1) as u8;
                        let data = vec![pattern; SIZE];
                        let ordinary = test_ordinary_upload(host, 96 << 10).unwrap();
                        let began = Instant::now();
                        let snap = Snapshot::capture_pooled(host, &data).expect("within concurrent budget");
                        let elapsed = began.elapsed().as_nanos();
                        give_back(ordinary);
                        (snap, elapsed)
                    }));
                }
                jobs.into_iter().map(|job| job.join().unwrap()).collect::<Vec<_>>()
            });
            assert_eq!(captured.len(), WORKERS);
            assert_eq!(LIVE.load(Ordering::Acquire), LIMIT);
            assert!(Snapshot::capture_pooled(host, &[1]).is_none());
            let mut capture_ns = 0u128;
            for (index, (snap, elapsed)) in captured.into_iter().enumerate() {
                capture_ns += elapsed;
                unsafe {
                    assert!(snap.record_copy(&list, &back, (index * SIZE) as u64, 0, SIZE));
                }
            }
            assert_eq!(LIVE.load(Ordering::Acquire), LIMIT);
            let prior = super::super::fence_sent();
            list.close();
            host.execute(&[&list]);
            let sent = super::super::fence_sent();
            assert!(sent > prior && fence_completion_proven(
                super::super::fence_completed(), sent,
                unsafe { host.device.GetDeviceRemovedReason() }.is_ok()));
            unsafe {
                let mut ptr = std::ptr::null_mut();
                back.Map(0, None, Some(&mut ptr)).unwrap();
                assert!(!ptr.is_null());
                let read = std::slice::from_raw_parts(ptr.cast::<u8>(), LIMIT as usize);
                for (index, bytes) in read.chunks_exact(SIZE).enumerate() {
                    let pattern = (round * 31 + index * 19 + 1) as u8;
                    assert!(bytes.iter().all(|&b| b == pattern));
                }
                back.Unmap(0, None);
            }
            assert_eq!(LIVE.load(Ordering::Acquire), LIMIT);
            let began = Instant::now();
            list.reset();
            let retire_ns = began.elapsed().as_nanos();
            assert_eq!(LIVE.load(Ordering::Acquire), 0);
            let after = test_upload_pool_counts();
            assert!(after.1 <= 768 << 20 && after.1 <= after.0);
            eprintln!("SGM_POOL_CONCURRENT round={round} workers={WORKERS} active_peak={LIMIT} exact_bytes={LIMIT} alive_after={} spare_after={} new_allocations={} trim_delta={} capture_sum_ns={capture_ns} retire_ns={retire_ns} exact=1",
                after.0, after.1, after.2 - before.2, after.3 - before.3);
        }
    }

    #[test]
    #[ignore = "requires isolated native D3D12; actual CardPlan capture and retirement"]
    fn production_card_plan_delayed_generations_exact() {
        card_plan_generations(false, false);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; raw immutable fallback"]
    fn production_card_plan_raw_fallback_exact() {
        card_plan_generations(true, false);
    }

    #[test]
    #[ignore = "requires isolated native D3D12; allocation failure fallback"]
    fn production_card_plan_allocation_failure_exact() {
        card_plan_generations(false, true);
    }

    fn card_plan_generations(raw: bool, allocation_failure: bool) {
        use windows::core::Interface;
        use std::time::{Duration, Instant};

        let host = super::super::host().expect("requires D3D12");
        let n = 64usize << 10;
        let first: Vec<u8> = (0..n).map(|i| (i ^ (i >> 7)) as u8).collect();
        let mut second = first.clone();
        second[4096..8192].fill(0x5a);
        second[32768..32772].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);
        let at = first.as_ptr() as usize;
        let shadow = crate::shadow::by_address(at as u64, n as u64).unwrap();
        let back = host.read_back_buffer((2 * n) as u64).unwrap();
        let lists = [host.new_list().unwrap(), host.new_list().unwrap()];
        for (i, list) in lists.iter().enumerate() {
            unsafe { list.list.CopyBufferRegion(&back, (i * n) as u64, &shadow.buffer, 0, n as u64); }
            list.close();
        }
        let native: Vec<ID3D12CommandList> = lists.iter().map(|list| list.list.cast().unwrap()).collect();
        let gate: ID3D12Fence = unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap() };
        let done: ID3D12Fence = unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap() };

        // Hold the real host queue while both generations are captured by
        // card_before. Mutate the CPU-side staging before either can execute.
        unsafe { host.queue.Wait(&gate, 1).unwrap(); }
        shadow.placed_copy(at, &first);
        shadow.resend(0, n);
        let release = allocation_failure.then(|| {
            let gate = gate.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(30));
                unsafe { if gate.Signal(1).is_err() { std::process::abort(); } }
            })
        });
        let capture = || {
            if allocation_failure {
                host.card_before_with(|_, _| None)
            } else if raw {
                host.card_before_with(|host, dirty| super::super::send::take_with(host, dirty, false))
            } else {
                host.card_before()
            }.unwrap_or_else(|| std::process::abort())
        };
        let one = capture();
        let fallback_waited = !allocation_failure || unsafe { gate.GetCompletedValue() } == 1;
        if let Some(release) = release { release.join().unwrap(); }
        unsafe { host.queue.ExecuteCommandLists(&[Some(native[0].clone())]); }
        shadow.placed_copy(at, &second);
        shadow.resend(4096, 8192);
        shadow.resend(32768, 32772);
        let two = capture();
        unsafe {
            host.queue.ExecuteCommandLists(&[Some(native[1].clone())]);
            if host.queue.Signal(&done, 1).is_err() { std::process::abort(); }
        }
        std::thread::sleep(Duration::from_millis(20));
        let pending = allocation_failure || unsafe { done.GetCompletedValue() } == 0;
        let owned = one.sends.is_some() && two.sends.is_some();
        let ownership = if allocation_failure { one.sends.is_none() && two.sends.is_none() } else { owned };
        if !allocation_failure {
            unsafe { if gate.Signal(1).is_err() { std::process::abort(); } }
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let completed = unsafe { done.GetCompletedValue() };
            let device_ok = unsafe { host.device.GetDeviceRemovedReason() }.is_ok();
            if fence_completion_proven(completed, 1, device_ok) { break; }
            if !device_ok || completed == u64::MAX || Instant::now() >= deadline {
                eprintln!("CardPlan completion unproven: completed={completed} device_ok={device_ok}");
                std::process::abort();
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        host.card_done(one);
        host.card_done(two);
        unsafe {
            let mut ptr = std::ptr::null_mut();
            back.Map(0, None, Some(&mut ptr)).unwrap();
            assert!(!ptr.is_null());
            let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), 2 * n);
            let exact = bytes[..n] == first[..] && bytes[n..] == second[..];
            back.Unmap(0, None);
            assert!(pending && ownership && fallback_waited && exact, "CardPlan must preserve both exact generations");
        }
        for list in &lists { list.reset(); }
        if raw || allocation_failure {
            println!("SGM_CORE_CARDPLAN_FALLBACK_EXACT generations=2 bytes={} raw={raw} allocation_failure={allocation_failure} owned={owned} waited={fallback_waited}", 2 * n);
        } else {
            println!("SGM_CORE_CARDPLAN_EXACT generations=2 bytes={} sparse_ranges=2 owned=1 delayed=1", 2 * n);
        }
    }
}
