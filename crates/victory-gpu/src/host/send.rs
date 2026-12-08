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

// One group per independent destination, using only existing root UAVs.
const FUSED_DESTINATIONS: usize = 16;
const FUSED_SCATTER: &str = r#"
#define RS "RootConstants(num32BitConstants=20, b0), SRV(t0), UAV(u0), UAV(u1), UAV(u2), UAV(u3), UAV(u4), UAV(u5), UAV(u6), UAV(u7), UAV(u8), UAV(u9), UAV(u10), UAV(u11), UAV(u12), UAV(u13), UAV(u14), UAV(u15)"
cbuffer Parts : register(b0) { uint4 offsets[4]; uint4 counts; };
ByteAddressBuffer pairs : register(t0);
RWByteAddressBuffer card0 : register(u0);
RWByteAddressBuffer card1 : register(u1);
RWByteAddressBuffer card2 : register(u2);
RWByteAddressBuffer card3 : register(u3);
RWByteAddressBuffer card4 : register(u4);
RWByteAddressBuffer card5 : register(u5);
RWByteAddressBuffer card6 : register(u6);
RWByteAddressBuffer card7 : register(u7);
RWByteAddressBuffer card8 : register(u8);
RWByteAddressBuffer card9 : register(u9);
RWByteAddressBuffer card10 : register(u10);
RWByteAddressBuffer card11 : register(u11);
RWByteAddressBuffer card12 : register(u12);
RWByteAddressBuffer card13 : register(u13);
RWByteAddressBuffer card14 : register(u14);
RWByteAddressBuffer card15 : register(u15);
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID, uint3 group : SV_GroupID) {
    uint d = group.y;
    uint count = (counts[d >> 2] >> ((d & 3u) * 8u)) & 255u;
    if (id.x >= count) return;
    uint2 p = pairs.Load2(offsets[d >> 2][d & 3u] + id.x * 8u);
    switch (d) {
    case 0: card0.Store(p.x, p.y); break;
    case 1: card1.Store(p.x, p.y); break;
    case 2: card2.Store(p.x, p.y); break;
    case 3: card3.Store(p.x, p.y); break;
    case 4: card4.Store(p.x, p.y); break;
    case 5: card5.Store(p.x, p.y); break;
    case 6: card6.Store(p.x, p.y); break;
    case 7: card7.Store(p.x, p.y); break;
    case 8: card8.Store(p.x, p.y); break;
    case 9: card9.Store(p.x, p.y); break;
    case 10: card10.Store(p.x, p.y); break;
    case 11: card11.Store(p.x, p.y); break;
    case 12: card12.Store(p.x, p.y); break;
    case 13: card13.Store(p.x, p.y); break;
    case 14: card14.Store(p.x, p.y); break;
    case 15: card15.Store(p.x, p.y); break;
    }
}
"#;

fn fused_pass(host: &Host) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let code = compile(FUSED_SCATTER, windows::core::s!("main"), windows::core::s!("cs_5_1")).ok()?;
        // SAFETY: the embedded root signature and shader outlive creation.
        unsafe {
            let root: ID3D12RootSignature = host.device.CreateRootSignature(0, &code).ok()?;
            let pso: ID3D12PipelineState = host.device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            }).ok()?;
            name(&pso, || "victory: fused independent changed-word sends".into());
            Some(Pass { root, pso })
        }
    }).as_ref()
}

/// Memory a submission's sends come from, mapped.
pub(super) struct Memory {
    buffer: ID3D12Resource,
    data: usize,
    size: u64,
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
    fn take(&mut self, size: u64) -> Option<(T, u64)> {
        let at = self
            .things
            .iter()
            .enumerate()
            .filter(|(_, (_, s))| *s >= size)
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

fn memory(host: &Host, size: u64) -> Option<Memory> {
    COUNTS[LARGEST].fetch_max(size, Ordering::Relaxed);
    let spare = {
        let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
        let taken = spare.take(size);
        note_spare(&spare);
        taken
    };
    let memory = match spare {
        Some((memory, _)) => memory,
        None => {
            let size = made_size(size);
            let (buffer, data) = host.upload_buffer(size)?;
            name(&buffer, || "bytes a submission sends up".into());
            COUNTS[ALIVE].fetch_add(1, Ordering::Relaxed);
            COUNTS[ALIVE_BYTES].fetch_add(size, Ordering::Relaxed);
            COUNTS[MADE].fetch_add(1, Ordering::Relaxed);
            Memory {
                buffer,
                data: data as usize,
                size,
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
    let memory = memory(host, at)?;
    let mut moves: Vec<(usize, usize, usize)> = Vec::new();
    let mut work: Vec<(usize, &[(usize, usize)], usize)> = Vec::new();
    for ((shadow, ranges), copy) in dirty.iter().zip(&copies) {
        let from = shadow.card_data() as usize;
        moves.extend(
            copy.runs
                .iter()
                .map(|&(a, to, n)| (from + a, memory.data + to as usize, n)),
        );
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
    STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    Some(Own { memory, copies })
}

#[cfg(test)]
static CENSUS_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(test)]
static CENSUS: Mutex<Vec<(usize, usize, u64, usize, u64, usize, u128)>> = Mutex::new(Vec::new());

impl Own {
    // Only complete groups of small sends to distinct two-sided committed buffers.
    // These are created by two_sided from shared_buffer/uav_buffer, not placed aliases.
    fn fused_eligible(&self, dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)]) -> bool {
        let n = dirty.len();
        if n < FUSED_DESTINATIONS || n > 256 || n != self.copies.len() || n % FUSED_DESTINATIONS != 0 {
            return false;
        }
        let mut spans = [(0u64, 0u64); 256];
        for (i, ((shadow, _), copy)) in dirty.iter().zip(&self.copies).enumerate() {
            let (at, words) = copy.pairs;
            if words == 0 || words > 64 || at > u64::from(u32::MAX) - u64::from(words) * 8
                || shadow.card_side().is_none()
            {
                return false;
            }
            // SAFETY: a live buffer owned by this two-sided shadow.
            let start = unsafe { shadow.buffer.GetGPUVirtualAddress() };
            let Some(end) = start.checked_add(shadow.width()) else { return false };
            if start == 0 || end <= start { return false; }
            spans[i] = (start,end);
        }
        spans[..n].sort_unstable();
        !spans[..n].windows(2).any(|w| w[0].1 > w[1].0)
    }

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
        #[cfg(test)]
        let census_started = CENSUS_ACTIVE.load(Ordering::Relaxed).then(std::time::Instant::now);
        #[cfg(test)]
        let mut actual_dispatches = 0usize;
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
            if self.fused_eligible(dirty) && let Some(fused) = fused_pass(host) {
                list.SetComputeRootSignature(&fused.root);
                list.SetPipelineState(&fused.pso);
                list.SetComputeRootShaderResourceView(1, source.GetGPUVirtualAddress());
                for (destinations, copies) in dirty.chunks_exact(FUSED_DESTINATIONS)
                    .zip(self.copies.chunks_exact(FUSED_DESTINATIONS))
                {
                    let mut constants = [0u32; 20];
                    for (i, ((shadow, _), copy)) in destinations.iter().zip(copies).enumerate() {
                        constants[i] = copy.pairs.0 as u32;
                        constants[16 + i / 4] |= copy.pairs.1 << ((i % 4) * 8);
                        list.SetComputeRootUnorderedAccessView(2 + i as u32, shadow.buffer.GetGPUVirtualAddress());
                    }
                    list.SetComputeRoot32BitConstants(0, 20, constants.as_ptr().cast(), 0);
                    list.Dispatch(1, FUSED_DESTINATIONS as u32, 1);
                    #[cfg(test)]
                    { actual_dispatches += 1; }
                }
            } else if let Some(pass) = pass(host)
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
                        #[cfg(test)]
                    { actual_dispatches += 1; }
                        done += n;
                    }
                }
            }
        }
        #[cfg(test)]
        if let Some(started) = census_started {
            let record_ns = started.elapsed().as_nanos();
            let mut spans = Vec::new();
            let mut words = 0u64;
            let mut runs = 0usize;
            let mut run_bytes = 0u64;
            let dispatches = actual_dispatches;
            for ((shadow, _), copy) in dirty.iter().zip(&self.copies) {
                runs += copy.runs.len();
                run_bytes += copy.runs.iter().map(|r| r.2 as u64).sum::<u64>();
                if copy.pairs.1 == 0 { continue; }
                words += u64::from(copy.pairs.1);
                let start = unsafe { shadow.buffer.GetGPUVirtualAddress() };
                let end = start.checked_add(shadow.width()).expect("buffer span");
                spans.push((start,end));
            }
            spans.sort_unstable();
            let overlaps = spans.windows(2).filter(|w| w[0].1 > w[1].0).count()
                + spans.iter().filter(|s| s.0 == 0 || s.0 >= s.1).count();
            CENSUS.lock().unwrap().push((spans.len(), overlaps, words, runs, run_bytes, dispatches, record_ns));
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

    // Exercise the real card_before -> take -> record path; not a claim about title activation.
    #[test]
    #[ignore = "explicit physical scatter eligibility census"]
    fn batch17_scatter_eligibility_census() {
        use std::time::Instant;
        const BYTES: usize = 4096;
        let gpu = crate::host::host().expect("D3D12 adapter");
        for destinations in [1usize, 8, 32, 128, 256] {
            let mut title: Vec<Vec<u8>> = (0..destinations).map(|_| vec![0xA5; BYTES]).collect();
            let shadows: Vec<_> = title.iter().map(|bytes| {
                let shadow = crate::shadow::by_address(bytes.as_ptr() as u64, BYTES as u64).expect("two-sided shadow");
                assert!(unsafe { shadow.buffer.GetDesc() }.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS));
                assert!(shadow.width() >= BYTES as u64);
                shadow
            }).collect();
            let back = gpu.read_back_buffer((destinations * BYTES) as u64).expect("readback");
            let list = gpu.new_list().expect("host consumer");
            let mut execute = || {
                list.keep(&back);
                for (i,shadow) in shadows.iter().enumerate() {
                    list.keep(&shadow.buffer);
                    unsafe { list.list.CopyBufferRegion(&back, (i*BYTES) as u64, &shadow.buffer, 0, BYTES as u64); }
                }
                list.close();
                gpu.execute(&[&list]);
                list.reset();
            };
            for (shadow,bytes) in shadows.iter().zip(&title) {
                shadow.placed_copy(bytes.as_ptr() as usize, bytes);
                shadow.resend(0,BYTES);
            }
            execute();
            for variant in [0u32,1] {
                for words in [1usize,4,16,64] {
                    for sample in 0..4 {
                        CENSUS.lock().unwrap().clear();
                        CENSUS_ACTIVE.store(true,Ordering::Relaxed);
                        let begin = Instant::now();
                        for (i,(shadow,bytes)) in shadows.iter().zip(title.iter_mut()).enumerate() {
                            let at = bytes.as_ptr() as usize;
                            // Sparse dword writes are separated so the actual path cannot merge into a long run.
                            for j in 0..words {
                                let off = j*16;
                                let val = (0x1234_5678u32 ^ ((i as u32)<<16) ^ (j as u32) ^ ((sample as u32)<<8) ^ (variant<<24)).to_le_bytes();
                                bytes[off..off+4].copy_from_slice(&val);
                                shadow.placed_copy(at+off,&val);
                                shadow.resend(off,off+4);
                            }
                            if variant == 1 {
                                // A separate long copy must stay ordered with the scatter.
                                let off = 2048;
                                bytes[off..off+512].fill(0x20 + sample as u8);
                                shadow.placed_copy(at+off,&bytes[off..off+512]);
                                shadow.resend(off,off+512);
                            }
                        }
                        let prep_ns = begin.elapsed().as_nanos();
                        let start = Instant::now();
                        execute();
                        let submit_ns = start.elapsed().as_nanos();
                        let wall_ns = begin.elapsed().as_nanos();
                        CENSUS_ACTIVE.store(false,Ordering::Relaxed);
                        let rows = CENSUS.lock().unwrap();
                        assert_eq!(rows.len(),1,"expected one actual legacy send");
                        let (d,overlap,pairs,runs,run_bytes,dispatches,record_ns)=rows[0];
                        assert_eq!((d,overlap,pairs,dispatches),(destinations,0,(destinations*words) as u64,if destinations >= FUSED_DESTINATIONS { destinations/FUSED_DESTINATIONS } else { destinations }));
                        assert_eq!(runs,if variant==1 { destinations } else { 0 });
                        assert_eq!(run_bytes,if variant==1 { (destinations*512) as u64 } else { 0 });
                        drop(rows);
                        unsafe {
                            assert!(gpu.device.GetDeviceRemovedReason().is_ok());
                            let mut ptr = std::ptr::null_mut();
                            back.Map(0,None,Some(&mut ptr)).unwrap();
                            assert!(!ptr.is_null());
                            let actual=std::slice::from_raw_parts(ptr.cast::<u8>(),destinations*BYTES);
                            for (i,bytes) in title.iter().enumerate() {
                                assert_eq!(&actual[i*BYTES..(i+1)*BYTES],bytes.as_slice(),"destination {i}");
                            }
                            back.Unmap(0,None);
                        }
                        println!("BATCH17_SCATTER_CENSUS destinations={destinations} words={words} variant={variant} sample={sample} pairs={pairs} long_runs={runs} long_bytes={run_bytes} dispatches={dispatches} overlap={overlap} bytes={} prep_ns={prep_ns} record_ns={record_ns} submit_ns={submit_ns} wall_ns={wall_ns}",destinations*BYTES);
                    }
                }
            }
        }
    }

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
