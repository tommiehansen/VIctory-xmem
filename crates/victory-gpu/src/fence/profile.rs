// diagnostic-only fence waiter lock measurements.
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, OnceLock, TryLockError};
use std::time::Instant;

pub(super) const REGISTER: usize = 0;
pub(super) const SIGNAL: usize = 1;
const OPS: [&str; 2] = ["register", "signal"];
const BUCKETS: usize = 18;

static STATS: [[AtomicU64; 7]; 2] = [const { [const { AtomicU64::new(0) }; 7] }; 2];
static WAIT_BUCKETS: [[AtomicU64; BUCKETS]; 2] =
	[const { [const { AtomicU64::new(0) }; BUCKETS] }; 2];
static HELD_BUCKETS: [[AtomicU64; BUCKETS]; 2] =
	[const { [const { AtomicU64::new(0) }; BUCKETS] }; 2];

fn on() -> bool {
	static ON: OnceLock<bool> = OnceLock::new();
	*ON.get_or_init(|| std::env::var_os("VICTORY_FENCE_PROFILE").is_some_and(|v| v == "1"))
}

fn bounded_ns(at: Instant) -> u64 {
	at.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64
}

fn bucket(ns: u64) -> usize {
	let micros = ns / 1_000;
	if micros == 0 { 0 }
	else { (64 - micros.leading_zeros() as usize).min(BUCKETS - 1) }
}

pub(super) struct Guard<'a> {
	inner: MutexGuard<'a, Vec<(u64, usize)>>,
	since: Option<Instant>,
	op: usize,
}

impl Deref for Guard<'_> {
	type Target = Vec<(u64, usize)>;
	fn deref(&self) -> &Self::Target { &self.inner }
}

impl DerefMut for Guard<'_> {
	fn deref_mut(&mut self) -> &mut Self::Target { &mut self.inner }
}

impl Drop for Guard<'_> {
	fn drop(&mut self) {
		let Some(since) = self.since else { return };
		let held = bounded_ns(since);
		let row = &STATS[self.op];
		row[4].fetch_add(held, Relaxed);
		row[5].fetch_max(held, Relaxed);
		row[6].fetch_max(self.inner.len() as u64, Relaxed);
		HELD_BUCKETS[self.op][bucket(held)].fetch_add(1, Relaxed);
	}
}

pub(super) fn lock(mutex: &Mutex<Vec<(u64, usize)>>, op: usize) -> Guard<'_> {
	if !on() {
		return Guard {
			inner: mutex.lock().unwrap_or_else(|e| e.into_inner()),
			since: None,
			op,
		};
	}
	let before = Instant::now();
	let (inner, contended) = match mutex.try_lock() {
		Ok(g) => (g, false),
		Err(TryLockError::Poisoned(g)) => (g.into_inner(), false),
		Err(TryLockError::WouldBlock) => (
			mutex.lock().unwrap_or_else(|e| e.into_inner()), true,
		),
	};
	let waited = bounded_ns(before);
	let row = &STATS[op];
	row[0].fetch_add(1, Relaxed);
	row[1].fetch_add(u64::from(contended), Relaxed);
	row[2].fetch_add(waited, Relaxed);
	row[3].fetch_max(waited, Relaxed);
	WAIT_BUCKETS[op][bucket(waited)].fetch_add(1, Relaxed);
	Guard { inner, since: Some(Instant::now()), op }
}

fn p99_upper_us(hist: &[u64; BUCKETS]) -> u64 {
	let total: u64 = hist.iter().sum();
	if total == 0 { return 0; }
	let target = total.saturating_mul(99).div_ceil(100);
	let mut seen = 0;
	for (i, &count) in hist.iter().enumerate() {
		seen += count;
		if seen >= target { return 1_u64 << i; }
	}
	1_u64 << (BUCKETS - 1)
}

pub(super) fn line(frames: f64) {
	if !on() { return; }
	let frames = frames.max(1.0);
	for op in 0..2 {
		let [calls, contended, wait_ns, max_wait_ns, held_ns, max_held_ns, max_waiters] =
			STATS[op].each_ref().map(|n| n.swap(0, Relaxed));
		let wait_hist = WAIT_BUCKETS[op].each_ref().map(|n| n.swap(0, Relaxed));
		let held_hist = HELD_BUCKETS[op].each_ref().map(|n| n.swap(0, Relaxed));
		if calls == 0 { continue; }
		tracing::info!(
			"fence waiter lock {}: {:.2} calls/frame, {} contended ({:.1}%); wait mean {:.2} us p99<= {} us max {:.2} us; held mean {:.2} us p99<= {} us max {:.2} us; max waiters {}",
			OPS[op], calls as f64 / frames, contended,
			100.0 * contended as f64 / calls as f64,
			wait_ns as f64 / calls as f64 / 1000.0,
			p99_upper_us(&wait_hist), max_wait_ns as f64 / 1000.0,
			held_ns as f64 / calls as f64 / 1000.0,
			p99_upper_us(&held_hist), max_held_ns as f64 / 1000.0, max_waiters
		);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn profile_guard_preserves_waiter_queue_and_early_drop() {
		let waits = Mutex::new(vec![(3, 5)]);
		{
			let mut guard = lock(&waits, REGISTER);
			guard.push((7, 11));
			assert_eq!(guard.len(), 2);
		}
		{
			let mut guard = lock(&waits, SIGNAL);
			guard.retain(|(value, _)| *value > 3);
			assert_eq!(guard.as_slice(), &[(7, 11)]);
		}
		assert_eq!(*waits.lock().unwrap(), vec![(7, 11)]);
	}

	#[test]
	fn percentile_bounds_are_monotone() {
		let mut hist = [0u64; BUCKETS];
		assert_eq!(p99_upper_us(&hist), 0);
		hist[0] = 100;
		assert_eq!(p99_upper_us(&hist), 1);
		hist[8] = 100;
		assert_eq!(p99_upper_us(&hist), 256);
	}
}
