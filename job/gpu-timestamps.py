#!/usr/bin/env python3
"""CI-only timestamp adapter for the reviewed #716 fixture and two exact source revisions."""
import pathlib
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
revision = subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip()
hosts = {
	"4642b0028e8e519aa407f69984f9315472faecd0": "3b99f438811961eebaf29d73d0d45e09830b6712",
	"141fdf56c3092953dd1537f573b1960f7fe6b77a": "f2677cbec61c95538ac644e14c18b5f2583624b7",
}
host = root / "crates/victory-gpu/src/host.rs"
stamps = host.parent / "host/stamps.rs"
def blob(path):
	return subprocess.check_output(["git", "-C", str(root), "hash-object", str(path.resolve())], text=True).strip()
assert blob(host) == hosts[revision]
assert blob(stamps) == "81b378b23493e31bb6ec384f82373d7dc02ec3b3"

def replace_one(text, old, new):
	assert text.count(old) == 1, old
	return text.replace(old, new)

s = stamps.read_text(encoding="utf-8")
s = replace_one(s, 'if !crate::timeline::on() || STAMPS.get()?.is_none() {', '''let recording = crate::timeline::on();
    #[cfg(test)]
    let recording = recording || CI_ACTIVE.load(Ordering::Acquire);
    if !recording || STAMPS.get()?.is_none() {''')
s += '''
#[cfg(test)]
static CI_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
pub(crate) fn ci_gpu_begin() {
    assert!(!crate::timeline::on(), "CI timestamps must be isolated");
    crate::queue::before_sync();
    crate::host::settle_for_fence();
    timeline_ready();
    assert!(STAMPS.get().and_then(Option::as_ref).is_some(), "GPU timestamp allocation failed");
    timeline_restart();
    assert!(!CI_ACTIVE.swap(true, Ordering::AcqRel), "nested timestamp sample");
}

#[cfg(test)]
pub(crate) fn ci_gpu_finish() -> (u64, u64, Vec<(u64, u64)>) {
    crate::queue::before_sync();
    crate::host::settle_for_fence();
    assert!(CI_ACTIVE.swap(false, Ordering::AcqRel), "no timestamp sample");
    let count = NEXT.load(Ordering::Acquire);
    assert!((1..=MOST).contains(&count), "missing or overflowing GPU timestamp sample");
    let stamps = STAMPS.get().unwrap().as_ref().unwrap();
    let host = host().unwrap();
    let frequency = unsafe { host.queue.GetTimestampFrequency().unwrap() };
    assert!(frequency > 0);
    let mut ticks = 0u128;
    let mut previous = 0u64;
    let mut raw = Vec::with_capacity(count);
    for i in 0..count {
        let start = unsafe { std::ptr::read_volatile((stamps.back as *const u64).add(i)) };
        let end = unsafe { std::ptr::read_volatile((stamps.back as *const u64).add(MOST + i)) };
        assert!(start != 0 && end > start && start >= previous, "invalid GPU timestamp pair");
        ticks += u128::from(end - start);
        previous = end;
        raw.push((start, end));
    }
    let ns = u64::try_from(ticks * 1_000_000_000 / u128::from(frequency)).unwrap();
    assert!(ns > 0);
    (ns, frequency, raw)
}
'''
h = host.read_text(encoding="utf-8")
h = replace_one(h, "pub(crate) use stamps::{timeline_ready, timeline_restart, timeline_stamps};", """pub(crate) use stamps::{timeline_ready, timeline_restart, timeline_stamps};
#[cfg(all(test, feature = "diagnostics"))]
pub(crate) use stamps::{ci_gpu_begin, ci_gpu_finish};""")
stamps.write_text(s, encoding="utf-8")
host.write_text(h, encoding="utf-8")
