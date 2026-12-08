// SPDX-License-Identifier: GPL-3.0-or-later
//! Extracted DR XV immutable singleton staging contract.
//! No title/registry activation until the new-main ownership audit passes.
use super::*;
use std::sync::Arc;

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
