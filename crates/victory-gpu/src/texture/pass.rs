//! The passes over textures picked by index (`crate::draw::State::heap_textures`)
//! on a thread of their own, with host lists of their own. A pass ran on a
//! thread that records the frame, and the card waits for what that thread
//! records: its time was held to an allowance, and what did not fit waited
//! for later frames (title textures 1.5 s late on average, run
//! `play-20261202-150300`). The pass uses nothing of the list it records
//! into but a place for its uploads and for the notes of when a slot may
//! show its new texture.
//!
//! A list of the thread's goes to the card with the next submission of the
//! title, in the same call and ahead of the title's lists ([`take`],
//! `Host::send_late`): a call of its own would end in a drain of the card.
//! It is reset once that submission has finished.
//!
//! The pass before a bake stays in the list of the bake's draw, which must
//! find its sources uploaded.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};

use crate::host::HostList;

/// A list of the thread's, and the submission it went with (0: none yet).
pub(crate) struct Rider {
    list: HostList,
    sent: AtomicU64,
}

// SAFETY: as a title's host list: recorded by one thread, closed, then read
// by the thread that submits it, and reset by the first once it has run.
unsafe impl Send for Rider {}
unsafe impl Sync for Rider {}

impl Rider {
    pub(crate) fn list(&self) -> &HostList {
        &self.list
    }

    /// It went with submission `number`.
    pub(crate) fn sent(&self, number: u64) {
        self.sent.store(number, Relaxed);
    }
}

/// The lists the thread has at most: enough to stay ahead of the GPU's
/// 2-3 frame submission pipeline during high-speed streaming bursts without
/// stalling in a 1 ms sleep loop.
const LISTS: usize = 12;

/// The passes in a row for one waking at most, each cut for time and
/// followed by the next at once.
const AGAIN: usize = 12;

/// The heaps whose pass is asked for: the title heap at an address, or
/// `None` for the heap of `crate::records::canon`.
static WANTED: (Mutex<Vec<Option<usize>>>, Condvar) = (Mutex::new(Vec::new()), Condvar::new());

/// Closed lists that wait for a submission to go with, oldest first.
static READY: Mutex<Vec<Arc<Rider>>> = Mutex::new(Vec::new());

/// Asks for a pass over the textures of `heap` (a title heap's address;
/// `None`: the heap of `crate::records::canon`): once for each frame, by
/// whoever first records into it.
pub(crate) fn wake(heap: Option<usize>) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        // Without it no texture picked by index is ever uploaded.
        if let Err(e) = std::thread::Builder::new()
            .name("texture pass".into())
            .spawn(run)
        {
            crate::host::fail(format_args!("no thread for the texture passes: {e}"));
        }
    });
    let mut wanted = WANTED.0.lock().unwrap_or_else(|e| e.into_inner());
    if !wanted.contains(&heap) {
        wanted.push(heap);
    }
    WANTED.1.notify_one();
}

/// The lists that wait for a submission: the caller sends them ahead of its
/// own and tells each which submission that was ([`Rider::sent`]), or puts
/// them back ([`put_back`]).
pub(crate) fn take() -> Vec<Arc<Rider>> {
    std::mem::take(&mut *READY.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Lists taken and not sent after all: they wait again, ahead of the others.
pub(crate) fn put_back(riders: Vec<Arc<Rider>>) {
    READY
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .splice(0..0, riders);
}

// Opt-in baseline census. Only the texture-pass thread owns these counters.
// No timers or counters in the submitting threads; no extra synchronization.
#[derive(Default)]
struct RiderCensus {
    requests: u64,
    full_requests: u64,
    polls: u64,
    wait_ns: u64,
    max_wait_ns: u64,
    unsent_on_first_poll: u64,
    new_lists: u64,
    reset_lists: u64,
    peak_flying: usize,
    lists_with_steps: u64,
    empty_lists: u64,
}

impl RiderCensus {
    fn emit(&self) {
        tracing::info!(
            requests = self.requests, full_requests = self.full_requests,
            polls = self.polls, wait_ns = self.wait_ns,
            max_wait_ns = self.max_wait_ns,
            unsent_on_first_poll = self.unsent_on_first_poll,
            new_lists = self.new_lists, reset_lists = self.reset_lists,
            peak_flying = self.peak_flying,
            lists_with_steps = self.lists_with_steps, empty_lists = self.empty_lists,
            "texture rider census (cumulative baseline)"
        );
    }

    fn finish_wait(&mut self, since: Option<std::time::Instant>) {
        if let Some(since) = since {
            let ns = since.elapsed().as_nanos().min(u64::MAX as u128) as u64;
            self.wait_ns = self.wait_ns.saturating_add(ns);
            self.max_wait_ns = self.max_wait_ns.max(ns);
        }
    }
}

/// An open list for a pass: one that has run, reset; a new one while there
/// are fewer than [`LISTS`]; else the first to come back. `None` if the host
/// makes no list.
fn list(
    host: &crate::host::Host,
    idle: &mut Vec<Arc<Rider>>,
    flying: &mut Vec<Arc<Rider>>,
    mut census: Option<&mut RiderCensus>,
) -> Option<Arc<Rider>> {
    let mut since = None;
    if let Some(c) = census.as_deref_mut() {
        c.requests += 1;
        c.peak_flying = c.peak_flying.max(flying.len());
    }
    loop {
        let finished = crate::host::submissions().1;
        let (landed, still): (Vec<_>, Vec<_>) = std::mem::take(flying).into_iter().partition(|r| {
            let sent = r.sent.load(Relaxed);
            sent != 0 && sent <= finished
        });
        *flying = still;
        if let Some(c) = census.as_deref_mut() {
            c.reset_lists += landed.len() as u64;
        }
        for rider in landed {
            rider.list.reset();
            rider.sent.store(0, Relaxed);
            idle.push(rider);
        }
        if let Some(rider) = idle.pop() {
            if let Some(c) = census.as_deref_mut() { c.finish_wait(since); }
            return Some(rider);
        }
        if flying.len() < LISTS {
            if let Some(c) = census.as_deref_mut() { c.finish_wait(since); }
            let list = host.new_list().ok()?;
            if let Some(c) = census.as_deref_mut() { c.new_lists += 1; }
            return Some(Arc::new(Rider {
                list,
                sent: AtomicU64::new(0),
            }));
        }
        if let Some(c) = census.as_deref_mut() {
            c.polls += 1;
            if since.is_none() {
                c.full_requests += 1;
                c.unsent_on_first_poll += flying.iter()
                    .filter(|r| r.sent.load(Relaxed) == 0).count() as u64;
                since = Some(std::time::Instant::now());
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn run() {
    let (mut idle, mut flying) = (Vec::new(), Vec::new());
    let mut census = (std::env::var("VICTORY_RIDER_CENSUS").as_deref() == Ok("1"))
        .then(RiderCensus::default);
    let mut last_report = 0u64;
    loop {
        let wanted = {
            let mut wanted = WANTED.0.lock().unwrap_or_else(|e| e.into_inner());
            while wanted.is_empty() {
                wanted = WANTED.1.wait(wanted).unwrap_or_else(|e| e.into_inner());
            }
            std::mem::take(&mut *wanted)
        };
        let Some(host) = crate::host::host() else {
            continue;
        };
        // A title heap and the canon's may have one host heap: one pass.
        let mut passed: Vec<usize> = Vec::new();
        for heap in wanted {
            for _ in 0..AGAIN {
                let Some(rider) = list(host, &mut idle, &mut flying, census.as_mut()) else {
                    break;
                };
                let mut pass = |heap: &crate::descriptor::Heap,
                                of: &crate::descriptor::host::HostHeap| {
                    let at = std::ptr::from_ref(of) as usize;
                    if passed.contains(&at) {
                        return false;
                    }
                    let cut = crate::draw::State::heap_textures(&rider.list, heap, of);
                    if !cut {
                        passed.push(at);
                    }
                    cut
                };
                let cut = match heap {
                    None => {
                        let canon = crate::records::canon();
                        pass(canon.heap(), canon.host)
                    }
                    // The title's heap stays while its pass runs.
                    Some(at) => crate::descriptor::with_heap(at, |heap| {
                        heap.host().is_some_and(|of| pass(heap, of))
                    })
                    .unwrap_or(false),
                };
                rider.list.close();
                if rider.list.has_steps() {
                    rider.list.pre_refresh_textures();
                    READY
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(rider.clone());
                    flying.push(rider);
                    if let Some(c) = census.as_mut() { c.lists_with_steps += 1; }
                } else {
                    if let Some(c) = census.as_mut() { c.empty_lists += 1; }
                    rider.list.reset();
                    idle.push(rider);
                }
                if let Some(c) = census.as_ref() {
                    if c.requests == 1 || c.requests.saturating_sub(last_report) >= 128 {
                        c.emit();
                        last_report = c.requests;
                    }
                }
                if !cut {
                    break;
                }
            }
        }
    }
}
