//! What goes up to copies in the card's memory goes up as it was when its
//! submission was prepared.
//!
//! The sends were copies out of the copies' CPU sides, which the card makes
//! when it comes to the submission. By then later submissions are prepared, and
//! their refreshes have written the same CPU sides: the earlier submission's
//! shaders then read a later one's bytes. For what the title's CPU writes that
//! is as on the console (it does not write what the card still reads). But the
//! title's own buffer copies are commands in its lists, and those are done by
//! us when a submission is prepared: "a value to a buffer, a draw that reads
//! it" in one submission and the same with another value in the next is
//! ordinary, and both draws read the second value.
//!
//! So each submission's bytes are taken out of the CPU sides into memory of
//! the submission's own when they are taken from the dirty lists, and the
//! card copies them from there. Runs of a few words, which a refresh that
//! sends only what changed makes many of, go as pairs of offset and value,
//! stored by one dispatch per copy; the others as a copy each.

use super::*;
use crate::shadow::Shadow;

/// Runs up to this many bytes go as pairs.
const SHORT: usize = 256;

/// Whether a run of `len` bytes at offset `at` of a copy goes as pairs.
fn short(at: usize, len: usize) -> bool {
    len <= SHORT && at.is_multiple_of(4) && len.is_multiple_of(4)
}

const SCATTER: &str = r#"
#define RS "RootConstants(num32BitConstants=2, b0), SRV(t0), UAV(u0)"
cbuffer Part : register(b0) { uint at; uint count; };
ByteAddressBuffer pairs : register(t0);
RWByteAddressBuffer card : register(u0);
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= count) return;
    uint2 p = pairs.Load2(at + id.x * 8u);
    card.Store(p.x, p.y);
}
"#;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}

fn pass(host: &Host) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let code = compile(
            SCATTER,
            windows::core::s!("main"),
            windows::core::s!("cs_5_1"),
        )
        .ok()?;
        // SAFETY: the code lives through the calls; the root signature is
        // inside it.
        unsafe {
            let root: ID3D12RootSignature = host.device.CreateRootSignature(0, &code).ok()?;
            let pso: ID3D12PipelineState = host
                .device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: code.as_ptr().cast(),
                        BytecodeLength: code.len(),
                    },
                    ..Default::default()
                })
                .ok()?;
            name(&pso, || "victory: changed words sent to the card".into());
            Some(Pass { root, pso })
        }
    })
    .as_ref()
}

/// Memory a submission's sends come from, mapped.
pub(super) struct Memory {
    buffer: ID3D12Resource,
    data: usize,
    size: u64,
    // only the explicit write-back upload allocation permits CPU comparisons
    readable: bool,
    // initialized prefix from a single contiguous payload, or zero
    snapshot_bytes: usize,
}

// SAFETY: a D3D12 object (free-threaded) and its mapping, with one owner.
unsafe impl Send for Memory {}

impl Drop for Memory {
    fn drop(&mut self) {
        COUNTS[ALIVE].fetch_sub(1, Ordering::Relaxed);
        COUNTS[ALIVE_BYTES].fetch_sub(self.size, Ordering::Relaxed);
    }
}

/// About the memory, for the line ([`report`]): buffers alive and their
/// bytes; of them the spare ones and their bytes (the others are with
/// submissions in flight); the most bytes one submission asked for; the most
/// in flight at once; buffers made since the start; and those let go, by the
/// trim and for being over what is kept ([`kept`]).
static COUNTS: [std::sync::atomic::AtomicU64; 9] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 9];
const ALIVE: usize = 0;
const ALIVE_BYTES: usize = 1;
const SPARE_NOW: usize = 2;
const SPARE_BYTES: usize = 3;
const LARGEST: usize = 4;
const MOST_FLYING: usize = 5;
const MADE: usize = 6;
const TRIMMED: usize = 7;
const OVER: usize = 8;

/// The line about the memory submissions' sends come from.
pub(crate) fn report() -> String {
    let c = COUNTS.each_ref().map(|c| c.load(Ordering::Relaxed));
    let mb = |bytes: u64| bytes as f64 / f64::from(1u32 << 20);
    format!(
        "bytes submissions send up: {} buffers alive ({:.1} MB), {} in flight, {} spare ({:.1} MB), \
         largest asked {} KB, most in flight at once {}, made {}, let go by the trim {}, \
         let go over the {} MB kept {}",
        c[ALIVE],
        mb(c[ALIVE_BYTES]),
        c[ALIVE].saturating_sub(c[SPARE_NOW]),
        c[SPARE_NOW],
        mb(c[SPARE_BYTES]),
        c[LARGEST].div_ceil(1 << 10),
        c[MOST_FLYING],
        c[MADE],
        c[TRIMMED],
        kept() >> 20,
        c[OVER],
    )
}

/// The bytes of the buffers alive, for who adds up the upload buffers.
pub(super) fn alive_bytes() -> u64 {
    COUNTS[ALIVE_BYTES].load(Ordering::Relaxed)
}

/// The least a buffer is made with. (It was 8 MiB: every submission in
/// flight at the busiest moment kept 8 MiB on the card, 71 buffers and
/// 568 MB, for 0.1 MB sent a frame. Buffers under 2 MiB the layer below cuts
/// from chunks of its own.)
const LEAST: u64 = 64 << 10;

/// The size a buffer for `asked` bytes is made with: by doubles, so that
/// the next of about this size finds it (what submissions send differs from
/// frame to frame).
fn made_size(asked: u64) -> u64 {
    asked.max(LEAST).next_power_of_two()
}

/// Things of some sizes that nothing holds now, with, for each size, the
/// fewest there were since the last trim: that many nobody needed in all
/// that time, whichever of them were taken and given back meanwhile.
struct Kept<T> {
    things: Vec<(T, u64)>,
    /// By size. A size without an entry had none at the last trim: 0.
    low: std::collections::BTreeMap<u64, usize>,
}

impl<T> Kept<T> {
    const fn new() -> Self {
        Kept {
            things: Vec::new(),
            low: std::collections::BTreeMap::new(),
        }
    }

    fn bytes(&self) -> u64 {
        self.things.iter().map(|(_, size)| size).sum()
    }

    /// One of `size` went: the fewest of that size since the last trim.
    fn fewer(&mut self, size: u64) {
        let now = self.things.iter().filter(|(_, s)| *s == size).count();
        if let Some(low) = self.low.get_mut(&size) {
            *low = (*low).min(now);
        }
    }

    /// The smallest thing of at least `size` bytes, with its size.
    #[cfg(test)]
    fn take(&mut self, size: u64) -> Option<(T, u64)> {
        self.take_matching(size, |_| true)
    }

    fn take_matching(&mut self, size: u64, matches: impl Fn(&T) -> bool) -> Option<(T, u64)> {
        let at = self
            .things
            .iter()
            .enumerate()
            .filter(|(_, (thing, s))| *s >= size && matches(thing))
            .min_by_key(|(_, (_, s))| *s)
            .map(|(i, _)| i)?;
        let taken = self.things.swap_remove(at);
        self.fewer(taken.1);
        Some(taken)
    }

    /// Keeps `thing` (`size` bytes). What comes back is what goes for the
    /// kept bytes being over `most`, the largest first.
    fn give(&mut self, thing: T, size: u64, most: u64) -> Vec<(T, u64)> {
        self.things.push((thing, size));
        let mut over = Vec::new();
        while self.bytes() > most {
            let Some(at) = (0..self.things.len()).max_by_key(|&i| self.things[i].1) else {
                break;
            };
            let gone = self.things.swap_remove(at);
            self.fewer(gone.1);
            over.push(gone);
        }
        over
    }

    /// What nobody needed since the last trim, taken out; the time until
    /// the next begins.
    fn trim(&mut self) -> Vec<(T, u64)> {
        let mut out = Vec::new();
        for (size, idle) in std::mem::take(&mut self.low) {
            for _ in 0..idle {
                let Some(at) = self.things.iter().position(|(_, s)| *s == size) else {
                    break;
                };
                out.push(self.things.swap_remove(at));
            }
        }
        for (_, size) in &self.things {
            *self.low.entry(*size).or_insert(0) += 1;
        }
        out
    }
}

/// What submissions that have run gave back.
static SPARE: Mutex<Kept<Memory>> = Mutex::new(Kept::new());

/// At most this much is kept.
fn kept() -> u64 {
    768 << 20
}

/// Between two trims of the spare ones, milliseconds.
const TRIM_EVERY: u64 = 10_000;

/// The spare ones, for the line. Under their lock.
fn note_spare(spare: &Kept<Memory>) {
    COUNTS[SPARE_NOW].store(spare.things.len() as u64, Ordering::Relaxed);
    COUNTS[SPARE_BYTES].store(spare.bytes(), Ordering::Relaxed);
}

// diagnostic pilot: compare and copy arms use the same write-back allocation
// normal uploads retain the original heap and never read its mapping
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReuseMode { Off, Copy, Compare }

fn reuse_mode() -> ReuseMode {
    static MODE: OnceLock<ReuseMode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("VICTORY_IMMUTABLE_SEND_REUSE").as_deref() {
        Ok("copy") => ReuseMode::Copy,
        Ok("compare") => ReuseMode::Compare,
        _ => ReuseMode::Off,
    })
}

static REUSED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(test)]
static TAKE_NANOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn memory(host: &Host, size: u64, readable: bool) -> Option<Memory> {
    COUNTS[LARGEST].fetch_max(size, Ordering::Relaxed);
    let spare = {
        let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
        let taken = spare.take_matching(size, |m| m.readable == readable);
        note_spare(&spare);
        taken
    };
    let memory = match spare {
        Some((memory, _)) => memory,
        None => {
            let size = made_size(size);
            let (buffer, data, readable) = if readable {
                match host.upload_in(size, true) {
                    Some((buffer, data)) => (buffer, data, true),
                    None => {
                        let (buffer, data) = host.upload_buffer(size)?;
                        (buffer, data, false)
                    }
                }
            } else {
                let (buffer, data) = host.upload_buffer(size)?;
                (buffer, data, false)
            };
            name(&buffer, || "bytes a submission sends up".into());
            COUNTS[ALIVE].fetch_add(1, Ordering::Relaxed);
            COUNTS[ALIVE_BYTES].fetch_add(size, Ordering::Relaxed);
            COUNTS[MADE].fetch_add(1, Ordering::Relaxed);
            Memory {
                buffer,
                data: data as usize,
                size,
                readable,
                snapshot_bytes: 0,
            }
        }
    };
    let flying = COUNTS[ALIVE]
        .load(Ordering::Relaxed)
        .saturating_sub(COUNTS[SPARE_NOW].load(Ordering::Relaxed));
    COUNTS[MOST_FLYING].fetch_max(flying, Ordering::Relaxed);
    Some(memory)
}

/// The submission has run: its memory is kept for the next. What is over
/// what is kept ([`kept`]) goes, and every [`TRIM_EVERY`] what no submission
/// needed in that time. Those are spare, with no submission, and the ones
/// they were with have run: dropped here.
pub(super) fn give_back(memory: Memory) {
    let mut gone = Vec::new();
    {
        let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
        let size = memory.size;
        let over = spare.give(memory, size, kept());
        COUNTS[OVER].fetch_add(over.len() as u64, Ordering::Relaxed);
        gone.extend(over);
        static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let now = now_ms();
        let last = LAST.load(Ordering::Relaxed);
        if now >= last + TRIM_EVERY
            && LAST
                .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
        {
            let idle = spare.trim();
            COUNTS[TRIMMED].fetch_add(idle.len() as u64, Ordering::Relaxed);
            gone.extend(idle);
        }
        note_spare(&spare);
    }
    // Let go outside the lock, and like every other object of the host's:
    // once the submissions that could name it have long finished.
    for memory in gone {
        crate::host::retire(memory);
    }
}

/// Since the last frame-rate line: bytes copied, runs copied, words stored,
/// microseconds of taking them out of the CPU sides.
pub(super) static STATS: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// One copy's sends: ranges copied (offset in the copy, in the memory,
/// bytes), and its pairs (where in the memory, how many).
struct Copy {
    runs: Vec<(usize, u64, usize)>,
    pairs: (u64, u32),
}

/// Where a submission's bytes are taken to.
pub(super) struct Own {
    memory: Memory,
    copies: Vec<Copy>,
}

/// Runs whose pairs are one piece of work.
const RUNS_AT_A_TIME: usize = 4096;

/// Takes what `dirty` sends up out of the CPU sides.
pub(super) fn take(
    host: &Host,
    dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)],
) -> Option<Own> {
    let began = crate::clock::Instant::now();
    pass(host)?;
    // Runs of whole words of the copy: only those are pairs. (A byte beside
    // them in a word may be the card's.)
    let short = |&(a, b): &(usize, usize)| short(a, b - a);
    let mut at = 0u64;
    let mut copies = Vec::with_capacity(dirty.len());
    for (_, ranges) in dirty {
        let mut runs = Vec::new();
        for &(a, b) in ranges.iter().filter(|r| !short(r)) {
            runs.push((a, at, b - a));
            at += ((b - a) as u64).next_multiple_of(16);
        }
        let words: usize = ranges
            .iter()
            .filter(|r| short(r))
            .map(|r| (r.1 - r.0) / 4)
            .sum();
        copies.push(Copy {
            runs,
            pairs: (at, words as u32),
        });
        at += (words as u64 * 8).next_multiple_of(16);
    }
    if at == 0 {
        return None;
    }
    let mode = reuse_mode();
    let single = if mode != ReuseMode::Off && copies.len() == 1
        && copies[0].pairs.1 == 0 && copies[0].runs.len() == 1
    {
        let (offset, to, n) = copies[0].runs[0];
        (to == 0 && (65536..=1048576).contains(&n)).then_some((offset, n))
    } else {
        None
    };
    let mut memory = memory(host, at, single.is_some())?;
    // The pool only returns allocations retired after their last GPU read.
    // Upload resources cannot be GPU destinations. Compare exact initialized
    // bytes, not a hash, and still record every destination copy below.
    let reused = if let Some((offset, n)) = single {
        if mode == ReuseMode::Compare && memory.readable && memory.snapshot_bytes == n {
            // SAFETY: both mappings cover n initialized bytes; the submission
            // owns this upload allocation and the refresh workers are finished.
            unsafe {
                let incoming = std::slice::from_raw_parts(dirty[0].0.card_data().add(offset), n);
                let held = std::slice::from_raw_parts(memory.data as *const u8, n);
                incoming == held
            }
        } else { false }
    } else { false };
    if reused {
        REUSED.fetch_add(single.unwrap().1 as u64, Ordering::Relaxed);
    }
    memory.snapshot_bytes = 0;
    let mut moves: Vec<(usize, usize, usize)> = Vec::new();
    let mut work: Vec<(usize, &[(usize, usize)], usize)> = Vec::new();
    for ((shadow, ranges), copy) in dirty.iter().zip(&copies) {
        let from = shadow.card_data() as usize;
        if !reused {
            moves.extend(
                copy.runs
                    .iter()
                    .map(|&(a, to, n)| (from + a, memory.data + to as usize, n)),
            );
        }
        // (80,000 runs of some words a frame: in pieces of work.)
        let mut to = memory.data + copy.pairs.0 as usize;
        for ranges in ranges.chunks(RUNS_AT_A_TIME) {
            let words: usize = ranges
                .iter()
                .filter(|r| short(r))
                .map(|r| (r.1 - r.0) / 4)
                .sum();
            if words > 0 {
                work.push((from, ranges, to));
                to += words * 8;
            }
        }
    }
    let one = |i: usize| {
        let (from, ranges, to) = work[i];
        let mut to = to as *mut [u32; 2];
        for &(a, b) in ranges.iter().filter(|r| short(r)) {
            for offset in (a..b).step_by(4) {
                // SAFETY: inside the copy's mapping (its CPU side, which
                // the thread that asked, and waits, alone writes in these
                // ranges) and inside the memory, which has room for every
                // pair, a piece of work's behind the last one's.
                unsafe {
                    let word = ((from + offset) as *const u32).read_unaligned();
                    to.write([offset as u32, word]);
                    to = to.add(1);
                }
            }
        }
    };
    crate::jobs::each_under(work.len(), &one);
    STATS[0].fetch_add(moves.iter().map(|m| m.2 as u64).sum(), Ordering::Relaxed);
    STATS[1].fetch_add(moves.len() as u64, Ordering::Relaxed);
    STATS[2].fetch_add(
        copies.iter().map(|c| u64::from(c.pairs.1)).sum(),
        Ordering::Relaxed,
    );
    crate::shadow::copy_all(moves);
    if memory.readable {
        memory.snapshot_bytes = single.map_or(0, |(_, n)| n);
    }
    #[cfg(test)]
    TAKE_NANOS.fetch_add(began.elapsed().as_nanos() as u64, Ordering::Relaxed);
    STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    Some(Own { memory, copies })
}

impl Own {
    /// Records the sends into `list`; the copies start in the common state.
    ///
    /// # Safety
    /// An open list of ours, whose compute state is set anew behind this.
    pub(super) unsafe fn record(
        &self,
        host: &Host,
        list: &ID3D12GraphicsCommandList,
        dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)],
    ) {
        let source = &self.memory.buffer;
        let write = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let dest = D3D12_RESOURCE_STATE_COPY_DEST;
        let mut first = Vec::new();
        for ((shadow, _), copy) in dirty.iter().zip(&self.copies) {
            for &(a, from, n) in &copy.runs {
                // SAFETY: the caller's; live buffers, ranges inside them.
                unsafe { list.CopyBufferRegion(&shadow.buffer, a as u64, source, from, n as u64) };
            }
            if copy.pairs.1 > 0 && !copy.runs.is_empty() {
                first.push(transition(&shadow.buffer, dest, write));
            }
        }
        // SAFETY: the caller's; live objects.
        unsafe {
            if !first.is_empty() {
                list.ResourceBarrier(&first);
            }
            if let Some(pass) = pass(host)
                && self.copies.iter().any(|c| c.pairs.1 > 0)
            {
                list.SetComputeRootSignature(&pass.root);
                list.SetPipelineState(&pass.pso);
                list.SetComputeRootShaderResourceView(1, source.GetGPUVirtualAddress());
                for ((shadow, _), copy) in dirty
                    .iter()
                    .zip(&self.copies)
                    .filter(|(_, c)| c.pairs.1 > 0)
                {
                    list.SetComputeRootUnorderedAccessView(2, shadow.buffer.GetGPUVirtualAddress());
                    const MOST: u32 = 64 * D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION;
                    let (at, words) = copy.pairs;
                    let mut done = 0;
                    while done < words {
                        let n = (words - done).min(MOST);
                        let constants = [at as u32 + done * 8, n];
                        list.SetComputeRoot32BitConstants(0, 2, constants.as_ptr().cast(), 0);
                        list.Dispatch(n.div_ceil(64), 1, 1);
                        done += n;
                    }
                }
            }
        }
    }

    /// The memory, to be kept until the submission has run.
    pub(super) fn memory(self) -> Memory {
        self.memory
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes<T>(things: &[(T, u64)]) -> Vec<u64> {
        let mut sizes: Vec<u64> = things.iter().map(|(_, s)| *s).collect();
        sizes.sort_unstable();
        sizes
    }

    /// A buffer is as large as what is asked, by doubles, and not under the
    /// least: a submission that sends a few KB does not make 8 MiB.
    #[test]
    fn a_buffer_is_made_for_what_is_sent() {
        assert_eq!(made_size(1), 64 << 10);
        assert_eq!(made_size(4000), 64 << 10);
        assert_eq!(made_size(64 << 10), 64 << 10);
        assert_eq!(made_size((64 << 10) + 1), 128 << 10);
        assert_eq!(made_size(100 << 10), 128 << 10);
        assert_eq!(made_size(3 << 20), 4 << 20);
        assert_eq!(made_size(9 << 20), 16 << 20);
    }

    /// The smallest that fits is taken, and nothing if none fits.
    #[test]
    fn the_smallest_that_fits_is_taken() {
        let mut kept = Kept::new();
        for (name, size) in [('a', 256), ('b', 64), ('c', 128)] {
            assert!(kept.give(name, size, u64::MAX).is_empty());
        }
        assert_eq!(kept.take(100), Some(('c', 128)));
        assert_eq!(kept.take(100), Some(('a', 256)));
        assert_eq!(kept.take(100), None);
        assert_eq!(kept.take(1), Some(('b', 64)));
    }

    /// Past the most kept, the largest go until the rest is under it.
    #[test]
    fn over_the_most_kept_the_largest_go() {
        let mut kept = Kept::new();
        assert!(kept.give('a', 64, 200).is_empty());
        assert!(kept.give('b', 128, 200).is_empty());
        assert_eq!(kept.give('c', 64, 200), vec![('b', 128)]);
        assert_eq!(kept.bytes(), 128);
        assert_eq!(kept.give('d', 512, 200), vec![('d', 512)]);
        assert_eq!(sizes(&kept.things), [64, 64]);
    }

    /// Five of a size, of which at most two are out at once between two
    /// trims: three go, whichever were taken. What came back since the last
    /// trim stays one time more.
    #[test]
    fn the_trim_lets_go_what_was_never_needed() {
        let mut kept = Kept::new();
        for i in 0..5 {
            kept.give(i, 64, u64::MAX);
        }
        kept.give(9, 1024, u64::MAX);
        // All came since the last trim: none is known to be idle.
        assert!(kept.trim().is_empty());
        for _ in 0..3 {
            let a = kept.take(10).unwrap();
            let b = kept.take(10).unwrap();
            kept.give(a.0, a.1, u64::MAX);
            kept.give(b.0, b.1, u64::MAX);
        }
        // The large one was never taken; of the small ones three never
        // were needed at once with the others.
        assert_eq!(sizes(&kept.trim()), [64, 64, 64, 1024]);
        assert_eq!(sizes(&kept.things), [64, 64]);
        // The same use again: nothing more to let go.
        let a = kept.take(10).unwrap();
        let b = kept.take(10).unwrap();
        assert_eq!(kept.take(10), None);
        kept.give(a.0, a.1, u64::MAX);
        kept.give(b.0, b.1, u64::MAX);
        assert!(kept.trim().is_empty());
        assert_eq!(sizes(&kept.things), [64, 64]);
    }

    /// A larger one that served a smaller asking was needed: it stays.
    #[test]
    fn a_larger_one_taken_for_want_of_a_smaller_stays() {
        let mut kept = Kept::new();
        kept.give('a', 64, u64::MAX);
        kept.give('b', 256, u64::MAX);
        assert!(kept.trim().is_empty());
        let a = kept.take(10).unwrap();
        let b = kept.take(10).unwrap();
        assert_eq!((a.1, b.1), (64, 256));
        kept.give(a.0, a.1, u64::MAX);
        kept.give(b.0, b.1, u64::MAX);
        assert!(kept.trim().is_empty());
        assert_eq!(kept.things.len(), 2);
    }

    /// After one went for being over the most kept, the trim lets go the
    /// idle one that is left, and not the one that came since.
    #[test]
    fn the_trim_after_one_went_over_the_most_kept() {
        let mut kept = Kept::new();
        kept.give('a', 128, u64::MAX);
        kept.give('b', 128, u64::MAX);
        assert!(kept.trim().is_empty());
        // Now both count as idle; one goes for room.
        assert_eq!(kept.give('c', 64, 200).len(), 1);
        let out = kept.trim();
        assert_eq!(sizes(&out), [128]);
        assert_eq!(sizes(&kept.things), [64]);
    }
}


#[cfg(all(test, feature = "diagnostics"))]
mod immutable_send_tests {
    use super::*;
    use windows_sys::Win32::System::Memory::*;

    struct Watched { at: usize, size: usize }
    impl Watched {
        fn new(size: usize) -> Self {
            let at = unsafe { VirtualAlloc(std::ptr::null(), size,
                MEM_RESERVE | MEM_COMMIT | 0x20_0000, PAGE_READWRITE) } as usize;
            assert_ne!(at, 0);
            crate::shadow::register(at, at as u64, size as u64);
            Self { at, size }
        }
    }
    impl Drop for Watched {
        fn drop(&mut self) {
            crate::shadow::unregister(self.at, self.at as u64);
            crate::watch::title_memory_unmapping(self.at, self.size);
            unsafe { VirtualFree(self.at as _, 0, MEM_RELEASE); }
        }
    }

    #[test]
    #[ignore = "explicit synthetic D3D12 send source reuse"]
    fn immutable_send_reuse_exact() {
        let mode = reuse_mode();
        assert!(mode != ReuseMode::Off);
        let host = host().expect("D3D12 device");
        assert!(host.upload_in(65536, true).is_some(), "write-back upload required");
        let mut verified = 0u64;
        for size in [65536usize, 1048576] {
            let source = Watched::new(size);
            let shadow = crate::shadow::find(source.at as u64, size as u64).expect("shadow");
            assert!(!shadow.in_place());
            let back = host.read_back_buffer(size as u64).expect("readback");
            let (writer, mapped) = host.shared_buffer(size as u64).expect("writer buffer");
            let list = host.new_list().expect("list");
            let read = |refresh: bool, expected: &[u8]| {
                if refresh {
                    shadow.refresh(&list, source.at as u64, size as u64);
                }
                list.keep(&shadow.buffer);
                list.keep(&back);
                unsafe { list.list.CopyBufferRegion(&back, 0, &shadow.buffer, 0, size as u64); }
                list.close();
                host.execute(&[&list]);
                list.reset();
                let mut p = std::ptr::null_mut();
                unsafe {
                    back.Map(0, None, Some(&mut p)).expect("map");
                    assert!(!p.is_null());
                    assert_eq!(std::slice::from_raw_parts(p.cast::<u8>(), size), expected);
                    back.Unmap(0, None);
                }
            };
            let mut last = vec![0u8; size];
            for frame in 0..4 {
                let payload: Vec<u8> = (0..size).map(|i|
                    (i as u8).wrapping_mul(17).wrapping_add(9 + frame / 2)).collect();
                if frame > 0 {
                    let overwrite: Vec<u8> = last.iter().map(|b| b ^ 0x5a).collect();
                    unsafe { std::ptr::copy_nonoverlapping(overwrite.as_ptr(), mapped, size); }
                    list.keep(&writer);
                    list.keep(&shadow.buffer);
                    unsafe { list.list.CopyBufferRegion(&shadow.buffer, 0, &writer, 0, size as u64); }
                    list.close();
                    host.execute(&[&list]);
                    list.reset();
                    read(false, &overwrite);
                    verified += size as u64;
                }
                let before = REUSED.load(Ordering::Relaxed);
                let sent_before = crate::shadow::CARD_STATS[0].load(Ordering::Relaxed);
                unsafe { std::ptr::copy_nonoverlapping(payload.as_ptr(), source.at as *mut u8, size); }
                read(true, &payload);
                let reused = REUSED.load(Ordering::Relaxed) - before;
                let sent = crate::shadow::CARD_STATS[0].load(Ordering::Relaxed) - sent_before;
                assert_eq!(sent, size as u64, "destination copy must always be recorded");
                let want = if mode == ReuseMode::Compare && frame % 2 == 1 { size as u64 } else { 0 };
                assert_eq!(reused, want);
                last = payload;
                verified += size as u64;
                println!("IMMUTABLE_SEND_EXACT size={size} frame={frame} reused={reused} sent={sent}");
            }
        }
        assert_eq!(host.log_messages(), None);
        assert_eq!(verified, 7798784);
        println!("IMMUTABLE_SEND_COMPLETE cases=8 bytes={verified}");
    }

    #[test]
    #[ignore = "physical paired send source benchmark"]
    fn immutable_send_reuse_timed() {
        let mode = reuse_mode();
        let arm = match mode { ReuseMode::Off => "off", ReuseMode::Copy => "copy", ReuseMode::Compare => "compare" };
        let host = host().expect("D3D12 device");
        if mode != ReuseMode::Off {
            assert!(host.upload_in(65536, true).is_some(), "write-back upload required");
        }
        let mut count = 0u64;
        let mut checked = 0u64;
        for size in [65536usize, 1048576] {
            let source = Watched::new(size);
            let shadow = crate::shadow::find(source.at as u64, size as u64).expect("shadow");
            assert!(!shadow.in_place());
            let back = host.read_back_buffer(size as u64).expect("readback");
            let list = host.new_list().expect("list");
            for (shape, divisor, seed) in [("changed", 1usize, 11u8), ("mixed", 2, 77), ("repeat", 0, 149)] {
                for frame in 0..36usize {
                    let generation = if divisor == 0 { 0 } else { frame / divisor };
                    let payload: Vec<u8> = (0..size).map(|i|
                        (i as u8).wrapping_mul(17).wrapping_add(seed).wrapping_add(generation as u8)).collect();
                    unsafe { std::ptr::copy_nonoverlapping(payload.as_ptr(), source.at as *mut u8, size); }
                    let before = REUSED.load(Ordering::Relaxed);
                    let sent_before = crate::shadow::CARD_STATS[0].load(Ordering::Relaxed);
                    let take_before = TAKE_NANOS.load(Ordering::Relaxed);
                    let began = std::time::Instant::now();
                    shadow.refresh(&list, source.at as u64, size as u64);
                    list.keep(&shadow.buffer);
                    list.keep(&back);
                    unsafe { list.list.CopyBufferRegion(&back, 0, &shadow.buffer, 0, size as u64); }
                    list.close();
                    host.execute(&[&list]);
                    let wall_ns = began.elapsed().as_nanos() as u64;
                    let take_ns = TAKE_NANOS.load(Ordering::Relaxed) - take_before;
                    let reused = REUSED.load(Ordering::Relaxed) - before;
                    let sent = crate::shadow::CARD_STATS[0].load(Ordering::Relaxed) - sent_before;
                    assert_eq!(sent, size as u64);
                    let want = if mode == ReuseMode::Compare && frame > 0
                        && (divisor == 0 || frame % divisor != 0) { size as u64 } else { 0 };
                    assert_eq!(reused, want, "{arm} {shape} {size} {frame}");
                    assert!(take_ns > 0 && wall_ns >= take_ns);
                    list.reset();
                    let mut p = std::ptr::null_mut();
                    unsafe {
                        back.Map(0, None, Some(&mut p)).expect("map");
                        assert!(!p.is_null());
                        assert_eq!(std::slice::from_raw_parts(p.cast::<u8>(), size), payload.as_slice());
                        back.Unmap(0, None);
                    }
                    if frame >= 4 {
                        count += 1;
                        checked += size as u64;
                        println!("SEND_TIMED arm={arm} shape={shape} size={size} sample={} take_ns={take_ns} wall_ns={wall_ns} reused={reused} sent={sent}", frame - 4);
                    }
                }
            }
        }
        assert_eq!(count, 192);
        assert_eq!(checked, 106954752);
        assert_eq!(host.log_messages(), None);
        println!("SEND_TIMED_COMPLETE arm={arm} samples={count} bytes={checked}");
    }
}
