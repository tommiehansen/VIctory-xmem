//! Diagnostics: when each submission began and ended on the card, for the
//! timeline (`crate::timeline`). Lists made ahead, each a timestamp and its
//! way into memory the PC reads, go ahead of and behind every submission
//! while the timeline records.

use std::sync::atomic::{AtomicUsize, Ordering};

use windows::core::Interface;

use super::*;

/// Submissions stamped (three frames have some hundred and twenty).
const MOST: usize = 1024;

struct Stamps {
    /// The first half the lists that go ahead, then those that go behind.
    lists: Vec<ID3D12CommandList>,
    /// The mapping of what they write, a tick count each.
    back: usize,
    /// Keeps it all.
    _kept: (ID3D12CommandAllocator, ID3D12QueryHeap, ID3D12Resource),
    /// The card's ticks and the PC's counter at one moment.
    calibrated: (u64, u64),
}

// SAFETY: free-threaded objects, and a mapping only read.
unsafe impl Send for Stamps {}
// SAFETY: as above.
unsafe impl Sync for Stamps {}

static STAMPS: OnceLock<Option<Stamps>> = OnceLock::new();
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Makes the lists, before the recording begins.
pub(crate) fn timeline_ready() {
    let Some(host) = host() else {
        return;
    };
    STAMPS.get_or_init(|| match host.make_stamps() {
        Ok(stamps) => Some(stamps),
        Err(e) => {
            tracing::warn!(error = %e, "the timeline is without the card's times");
            None
        }
    });
}

/// The place of the next submission's stamps, if the timeline records.
pub(super) fn take() -> Option<usize> {
    #[cfg(test)]
    let replay=replay_on();
    #[cfg(not(test))]
    let replay=false;
    if !(crate::timeline::on() || replay) || STAMPS.get()?.is_none() {
        return None;
    }
    let at = NEXT.fetch_add(1, Ordering::Relaxed);
    (at < MOST).then_some(at)
}

/// The list that goes ahead of the submission at `at`, and the one behind.
pub(super) fn lists(at: usize) -> Option<(ID3D12CommandList, ID3D12CommandList)> {
    let stamps = STAMPS.get()?.as_ref()?;
    Some((stamps.lists[at].clone(), stamps.lists[MOST + at].clone()))
}

/// By place, from when to when a submission ran on the card, in ticks of
/// the PC's counter. Once the card has run them.
pub(crate) fn timeline_stamps() -> Vec<(u64, u64)> {
    times(NEXT.load(Ordering::Relaxed).min(MOST))
}

/// The stamps are used from the first again, for the next timeline.
pub(crate) fn timeline_restart() {
    if let Some(Some(stamps)) = STAMPS.get() {
        // SAFETY: the mapping holds twice `MOST` tick counts; the card wrote
        // them some frames ago.
        unsafe { std::ptr::write_bytes(stamps.back as *mut u8, 0, 16 * MOST) };
    }
    NEXT.store(0, Ordering::Relaxed);
}

// Use the existing timestamp command lists and readback ring for replay.
// Separate diagnostic runs only; the strict uninstrumented ABBA gate stays.
#[cfg(test)]
thread_local! {
    static REPLAY:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static REPLAY_WAIT:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};
    static REPLAY_QUEUE:std::cell::Cell<[u64;3]>=const{std::cell::Cell::new([0;3])};
}

#[cfg(test)]
pub(super) fn replay_on()->bool {REPLAY.get()}

#[cfg(test)]
pub(super) fn replay_enable(){
    timeline_ready();
    assert!(STAMPS.get().is_some_and(Option::is_some),"timestamp ring required");
    timeline_restart();
    REPLAY.set(true);
}

#[cfg(test)]
pub(super) fn replay_begin()->usize {
    REPLAY_WAIT.set(0);
    REPLAY_QUEUE.set([0;3]);
    NEXT.load(Ordering::Relaxed)
}

#[cfg(test)]
pub(super) fn replay_wait(ns:u64){REPLAY_WAIT.set(ns);}

#[cfg(test)]
pub(super) fn replay_queue(ns:u64,pre:bool){
    let mut m=REPLAY_QUEUE.get();m[usize::from(!pre)]+=ns;REPLAY_QUEUE.set(m);
}
#[cfg(test)]
pub(super) fn replay_signal(ns:u64){let mut m=REPLAY_QUEUE.get();m[2]+=ns;REPLAY_QUEUE.set(m);}
#[cfg(test)]
pub(super) fn replay_cpu()->[u64;3]{REPLAY_QUEUE.get()}

#[cfg(test)]
pub(super) fn replay_end(start:usize)->(u64,u64,u64,u64){
    let end=NEXT.load(Ordering::Relaxed);
    assert!((1..=2).contains(&(end-start)) && end<=MOST);
    let stamps=STAMPS.get().unwrap().as_ref().unwrap();
    let host=host().unwrap();
    let frequency=unsafe{host.queue.GetTimestampFrequency().unwrap()};
    assert!(frequency>0);
    let ticks=|i:usize|unsafe{
        let at=stamps.back as *const u64;
        (at.add(i).read_volatile(),at.add(MOST+i).read_volatile())
    };
    let ns=|delta:u64|((delta as u128*1_000_000_000)/frequency as u128) as u64;
    let (a,b)=ticks(end-1);assert!(a>0 && b>=a);
    let (upload,gap)=if end-start==2{
        let (x,y)=ticks(start);assert!(x>0 && y>=x);
        (ns(y-x),ns(a.saturating_sub(y)))
    }else{(0,0)};
    (upload,ns(b-a),gap,REPLAY_WAIT.get())
}

/// The first `taken` of them.
fn times(taken: usize) -> Vec<(u64, u64)> {
    let (Some(Some(stamps)), Some(host)) = (STAMPS.get(), host()) else {
        return Vec::new();
    };
    let Ok((card, pc)) = calibration(&host.queue) else {
        return Vec::new();
    };
    // SAFETY: plain queries; the mapping holds twice `MOST` tick counts.
    let (frequency, back) = unsafe {
        let frequency = host.queue.GetTimestampFrequency().unwrap_or(0);
        (
            frequency,
            std::slice::from_raw_parts(stamps.back as *const u64, 2 * MOST),
        )
    };
    if frequency == 0 {
        return Vec::new();
    }
    // By the two calibrations, the card's clock as it ran between them.
    let (card0, pc0) = stamps.calibrated;
    let rate = match card.saturating_sub(card0) {
        0 => 1e7 / frequency as f64,
        passed => pc.saturating_sub(pc0) as f64 / passed as f64,
    };
    let place = |ticks: u64| (pc0 as f64 + (ticks as f64 - card0 as f64) * rate) as u64;
    (0..taken)
        .map(|at| match (back[at], back[MOST + at]) {
            (0, _) | (_, 0) => (0, 0),
            (from, to) => (place(from), place(to)),
        })
        .collect()
}

pub(super) fn calibration(queue: &ID3D12CommandQueue) -> windows::core::Result<(u64, u64)> {
    let (mut gpu, mut cpu) = (0, 0);
    if !crate::switch::on("VICTORY_TIMELINE_CLOCK") && !super::spans::feeding() {
        unsafe { queue.GetClockCalibration(&mut gpu, &mut cpu)? };
        return Ok((gpu, cpu));
    }
    let mut best = (u64::MAX, 0, 0, 0);
    for _ in 0..5 {
        let before = crate::timeline::ticks();
        unsafe { queue.GetClockCalibration(&mut gpu, &mut cpu)? };
        let after = crate::timeline::ticks();
        if (before..=after).contains(&cpu) {
            return Ok((gpu, cpu));
        }
        let width = after.saturating_sub(before);
        if width < best.0 {
            best = (width, gpu, before + width / 2, cpu);
        }
    }
    let (window, gpu, qpc, driver) = best;
    tracing::info!(
        window,
        delta = qpc.abs_diff(driver),
        late = qpc > driver,
        "aligned GPU timestamps to the measured QPC window"
    );
    Ok((gpu, qpc))
}

impl Host {
    fn make_stamps(&self) -> windows::core::Result<Stamps> {
        let Some((buffer, back)) = self.shared_buffer(16 * MOST as u64) else {
            return Err(windows::core::Error::from(
                windows::Win32::Foundation::E_OUTOFMEMORY,
            ));
        };
        // SAFETY: plain object creation; a fresh mapping of that size.
        unsafe {
            std::ptr::write_bytes(back, 0, 16 * MOST);
            let mut heap: Option<ID3D12QueryHeap> = None;
            self.device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC {
                    Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                    Count: 2 * MOST as u32,
                    NodeMask: 0,
                },
                &mut heap,
            )?;
            let heap = heap.ok_or_else(windows::core::Error::empty)?;
            let allocator: ID3D12CommandAllocator = self
                .device
                .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let mut lists = Vec::with_capacity(2 * MOST);
            for at in 0..2 * MOST as u32 {
                let list: ID3D12GraphicsCommandList = self.device.CreateCommandList(
                    0,
                    D3D12_COMMAND_LIST_TYPE_DIRECT,
                    &allocator,
                    None,
                )?;
                list.EndQuery(&heap, D3D12_QUERY_TYPE_TIMESTAMP, at);
                list.ResolveQueryData(
                    &heap,
                    D3D12_QUERY_TYPE_TIMESTAMP,
                    at,
                    1,
                    &buffer,
                    u64::from(at) * 8,
                );
                list.Close()?;
                lists.push(list.cast()?);
            }
            let calibrated = calibration(&self.queue)?;
            Ok(Stamps {
                lists,
                back: back as usize,
                _kept: (allocator, heap, buffer),
                calibrated,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What goes ahead of and behind a submission says when it ran, by the
    /// PC's own counter.
    #[test]
    fn a_submissions_times_are_the_pcs() {
        let Some(host) = host() else {
            return;
        };
        timeline_ready();
        let Some((ahead, behind)) = lists(5) else {
            return;
        };
        let sent = crate::timeline::ticks();
        {
            let mut submitted = host.submitted.lock().unwrap_or_else(|e| e.into_inner());
            *submitted += 1;
            // SAFETY: closed lists; the fence and event are the host's, under
            // its lock.
            unsafe {
                host.queue.ExecuteCommandLists(&[Some(ahead), Some(behind)]);
                host.queue.Signal(&host.fence, *submitted).unwrap();
                host.fence
                    .SetEventOnCompletion(*submitted, host.event)
                    .unwrap();
                WaitForSingleObject(host.event, INFINITE);
            }
        }
        let done = crate::timeline::ticks();
        let times = times(6);
        assert_eq!(times[4], (0, 0), "not run");
        let (from, to) = times[5];
        // (The two clocks agree to some tens of microseconds.)
        let near = 2_000;
        assert!(
            from <= to && from + near >= sent && to <= done + near,
            "{sent} {from} {to} {done}"
        );
    }
}
