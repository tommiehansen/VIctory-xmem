
#[cfg(test)]
static CI_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
pub(crate) fn ci_gpu_begin() {
    assert!(!crate::timeline::on(), "CI timestamps must be isolated");
    crate::queue::before_sync();
    crate::host::settle_for_fence();
    timeline_ready();
    assert!(STAMPS.get().and_then(Option::as_ref).is_some());
    timeline_restart();
    assert!(!CI_ACTIVE.swap(true, Ordering::AcqRel));
}

#[cfg(test)]
pub(crate) fn ci_gpu_finish() -> (u64, u64, usize) {
    crate::queue::before_sync();
    crate::host::settle_for_fence();
    assert!(CI_ACTIVE.swap(false, Ordering::AcqRel));
    let count = NEXT.load(Ordering::Acquire);
    assert!((1..=MOST).contains(&count));
    let stamps = STAMPS.get().unwrap().as_ref().unwrap();
    let host = host().unwrap();
    let frequency = unsafe { host.queue.GetTimestampFrequency().unwrap() };
    assert!(frequency > 0);
    let mut ticks = 0u128;
    let mut previous = 0u64;
    for i in 0..count {
        let start = unsafe { std::ptr::read_volatile((stamps.back as *const u64).add(i)) };
        let end = unsafe { std::ptr::read_volatile((stamps.back as *const u64).add(MOST + i)) };
        assert!(start != 0 && end > start && start >= previous);
        ticks += u128::from(end - start);
        previous = end;
    }
    let ns = u64::try_from(ticks * 1_000_000_000 / u128::from(frequency)).unwrap();
    assert!(ns > 0);
    (ns, frequency, count)
}
