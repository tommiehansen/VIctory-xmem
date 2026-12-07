
#[cfg(all(test,windows))]
pub(crate) fn dr23_test_barrier_recording() -> (Vec<Detached>, Vec<usize>) {
    let mut list = boxed(0, std::ptr::null(), false);
    let this: This = std::ptr::from_mut(&mut *list).cast();
    assert_eq!(barrier(this, 1, &UAV_BARRIER), 0);
    close(this);
    detach(&[this])
}
