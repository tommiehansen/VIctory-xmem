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

// Opt-in candidate: one workgroup per disjoint final destination run.
// Read immutable upload bytes on the GPU; CPU never reads WC staging.
const EVENT_GATHER: &str = r#"
#define RS "SRV(t0), SRV(t1), UAV(u0)"
ByteAddressBuffer source : register(t0);
ByteAddressBuffer plan : register(t1);
RWByteAddressBuffer card : register(u0);
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint3 group : SV_GroupID, uint3 lane : SV_GroupThreadID) {
    uint3 r = plan.Load3(group.x * 16u);
    for (uint at = lane.x * 4u; at < r.z; at += 256u)
        card.Store(r.y + at, source.Load(r.x + at));
}
"#;

fn gather_enabled()->bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SEMANTIC_GATHER").is_some_and(|v|v=="1"))
}

fn gather_pass(host:&Host)->Option<&'static Pass>{
    static PASS:OnceLock<Option<Pass>>=OnceLock::new();
    PASS.get_or_init(||{
        let code=compile(EVENT_GATHER,windows::core::s!("main"),windows::core::s!("cs_5_1")).ok()?;
        unsafe{
            let root:ID3D12RootSignature=host.device.CreateRootSignature(0,&code).ok()?;
            let pso:ID3D12PipelineState=host.device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC{
                pRootSignature:std::mem::transmute_copy(&root),
                CS:D3D12_SHADER_BYTECODE{pShaderBytecode:code.as_ptr().cast(),BytecodeLength:code.len()},
                ..Default::default()
            }).ok()?;
            name(&pso,||"victory: semantic immutable event gather".into());
            Some(Pass{root,pso})
        }
    }).as_ref()
}

/// Memory a submission's sends come from, mapped.
pub(super) struct Memory {
    buffer: ID3D12Resource,
    data: usize,
    size: u64,
    // Cached snapshots request explicit WRITE_BACK system memory. They
    // are never returned to the ordinary upload pool.
    cached_snapshot: bool,
}

// SAFETY: a D3D12 object (free-threaded) and its mapping, with one owner.
unsafe impl Send for Memory {}

impl Drop for Memory {
    fn drop(&mut self) {
        COUNTS[ALIVE].fetch_sub(1, Ordering::Relaxed);
        COUNTS[ALIVE_BYTES].fetch_sub(self.size, Ordering::Relaxed);
        if self.cached_snapshot {
            CACHED_SNAPSHOT_LIVE.fetch_sub(self.size, Ordering::AcqRel);
        }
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
                cached_snapshot:false,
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
    // All queued consumers have retired. Never mix WRITE_BACK snapshots
    // into the ordinary UPLOAD allocation pool.
    if memory.cached_snapshot {return;}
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

// larp-amd HeapFeed/small_send batching (GPL-3.0-or-later): only
// independent, device-local raw buffer runs can join a COPY list.
// The existing packed upload owns the immutable bytes through retirement.
pub(super) fn raw_lane_eligible(dirty:&[(std::sync::Arc<Shadow>,Vec<(usize,usize)>)])->bool {
    !dirty.is_empty() && dirty.iter().all(|(shadow,ranges)|
        shadow.native_card_destination()
            && ranges.iter().all(|&(a,b)|!short(a,b-a)))
}

// The COPY lane admits only raw runs. Do not initialize the scatter
// pipeline or construct pair work for a plan that cannot use it.
pub(super) fn take_raw(
    host: &Host,
    dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)],
) -> Option<Own> {
    debug_assert!(raw_lane_eligible(dirty));
    let began = crate::clock::Instant::now();
    let mut at = 0u64;
    let mut copies = Vec::with_capacity(dirty.len());
    for (_, ranges) in dirty {
        let mut runs = Vec::with_capacity(ranges.len());
        for &(a, b) in ranges {
            runs.push((a, at, b - a));
            at += ((b - a) as u64).next_multiple_of(16);
        }
        copies.push(Copy { runs, pairs: (at, 0) });
    }
    if at == 0 { return None; }
    let memory = memory(host, at)?;
    let mut moves = Vec::new();
    for ((shadow, _), copy) in dirty.iter().zip(&copies) {
        let from = shadow.card_data() as usize;
        moves.extend(copy.runs.iter().map(|&(a, to, n)|
            (from + a, memory.data + to as usize, n)));
    }
    STATS[0].fetch_add(moves.iter().map(|m| m.2 as u64).sum(), Ordering::Relaxed);
    STATS[1].fetch_add(moves.len() as u64, Ordering::Relaxed);
    crate::shadow::copy_all(moves);
    STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    Some(Own { memory, copies })
}

#[cfg(test)]
pub(super) static DR15_SCATTER_DISPATCHES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

impl Own {
    pub(super) fn copy_only(&self)->bool {
        self.copies.iter().all(|copy|copy.pairs.1==0)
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
        unsafe {record_copies(host,list,&self.memory.buffer,dirty.iter().zip(&self.copies).map(|((shadow,_),copy)|(&shadow.buffer,copy)));}
    }

    /// The memory, to be kept until the submission has run.
    pub(super) fn memory(self) -> Memory {
        self.memory
    }
}

/// Common native copy/scatter recording, shared by ordinary shadow sends
/// and semantic event uploads. Destinations start in COMMON.
unsafe fn record_copies<'a>(host:&Host,list:&ID3D12GraphicsCommandList,source:&ID3D12Resource,
    destinations:impl Iterator<Item=(&'a ID3D12Resource,&'a Copy)>+Clone) {
        let write = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let dest = D3D12_RESOURCE_STATE_COPY_DEST;
        let mut first = Vec::new();
        for (dest_buffer, copy) in destinations.clone() {
            for &(a, from, n) in &copy.runs {
                // SAFETY: the caller's; live buffers, ranges inside them.
                unsafe { list.CopyBufferRegion(dest_buffer, a as u64, source, from, n as u64) };
            }
            if copy.pairs.1 > 0 && !copy.runs.is_empty() {
                first.push(transition(dest_buffer, dest, write));
            }
        }
        // SAFETY: the caller's; live objects.
        unsafe {
            if !first.is_empty() {
                list.ResourceBarrier(&first);
            }
            if destinations.clone().any(|(_,c)| c.pairs.1 > 0)
                && let Some(pass) = pass(host)
            {
                list.SetComputeRootSignature(&pass.root);
                list.SetPipelineState(&pass.pso);
                list.SetComputeRootShaderResourceView(1, source.GetGPUVirtualAddress());
                for (dest_buffer, copy) in destinations.filter(|(_,c)|c.pairs.1>0)
                {
                    list.SetComputeRootUnorderedAccessView(2, dest_buffer.GetGPUVirtualAddress());
                    const MOST: u32 = 64 * D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION;
                    let (at, words) = copy.pairs;
                    let mut done = 0;
                    while done < words {
                        let n = (words - done).min(MOST);
                        let constants = [at as u32 + done * 8, n];
                        list.SetComputeRoot32BitConstants(0, 2, constants.as_ptr().cast(), 0);
                        list.Dispatch(n.div_ceil(64), 1, 1);
                        #[cfg(test)]
                        DR15_SCATTER_DISPATCHES.fetch_add(1, Ordering::Relaxed);
                        done += n;
                    }
                }
            }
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

// DR XV: immutable event-time uploads, using the existing send memory pool.

// Adapt Larp AMD a02f9164's staging arena: take title bytes directly
// into an exclusively reserved upload piece. Allocation is outside the
// registry lock; an arena is never recycled while any capture/flight holds it.
// No CPU read from write-combined upload memory.
pub(crate) struct EventStaging {
    memory: std::sync::Arc<Memory>,
    used: usize,
    exhausted: bool,
    direct_read: bool,
}

#[derive(Clone)]
pub(crate) struct StagedCapture {
    memory: std::sync::Arc<Memory>,
    offset: usize,
    len: usize,
}

// Count every live mapped snapshot including pending/historical GPU
// sources, not just entries in the CPU cache. The existing per-event and
// pending-byte limits still apply. No new spare pool.
const CACHED_SNAPSHOT_BUDGET:u64=64<<20;
static CACHED_SNAPSHOT_LIVE:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

pub(crate) fn cached_snapshot(len:usize)->Option<StagedCapture>{
    if !((1<<20)..=(8<<20)).contains(&len){return None;}
    let size=len.checked_next_multiple_of(65536)? as u64;
    let host=super::host()?;
    CACHED_SNAPSHOT_LIVE.fetch_update(Ordering::AcqRel,Ordering::Acquire,|n|
        n.checked_add(size).filter(|&v|v<=CACHED_SNAPSHOT_BUDGET)).ok()?;
    // Request WRITE_BACK explicitly, never use texture_staging's generic
    // upload fallback: the CPU must be able to compare previous bytes.
    let Some((buffer,data))=host.upload_in(size,true)else{
        CACHED_SNAPSHOT_LIVE.fetch_sub(size,Ordering::AcqRel);
        return None;
    };
    if data.is_null() || (data as usize)%64!=0{
        CACHED_SNAPSHOT_LIVE.fetch_sub(size,Ordering::AcqRel);
        return None;
    }
    name(&buffer,||"semantic cached snapshot (write-back host memory)".into());
    COUNTS[LARGEST].fetch_max(size,Ordering::Relaxed);
    COUNTS[ALIVE].fetch_add(1,Ordering::Relaxed);
    COUNTS[ALIVE_BYTES].fetch_add(size,Ordering::Relaxed);
    COUNTS[MADE].fetch_add(1,Ordering::Relaxed);
    let memory=Memory{buffer,data:data as usize,size,cached_snapshot:true};
    Some(StagedCapture{memory:std::sync::Arc::new(memory),offset:0,len:size as usize})
}

impl StagedCapture {
    pub(crate) fn len(&self)->usize { self.len }

    pub(crate) fn retained_bytes(&self)->usize{
        if self.memory.cached_snapshot{self.memory.size as usize}else{self.len}
    }

    pub(crate) fn cached_unique(&self)->bool{
        self.memory.cached_snapshot && std::sync::Arc::strong_count(&self.memory)==1
    }

    pub(crate) fn cached_ptr(&self)->*mut u8{
        assert!(self.memory.cached_snapshot);
        (self.memory.data+self.offset) as *mut u8
    }

    // Only the caller's initialized logical subrange may be exposed.
    // The returned Arc also prohibits mutation/reuse of this allocation
    // until the actual GPU consumer fence has completed.
    pub(crate) fn cached_slice(&self,from:usize,to:usize)->Option<Self>{
        if !self.memory.cached_snapshot || from>=to || to>self.len{return None;}
        #[cfg(target_arch="x86_64")]
        unsafe{std::arch::x86_64::_mm_sfence();}
        #[cfg(not(target_arch="x86_64"))]
        std::sync::atomic::fence(Ordering::SeqCst);
        Some(Self{memory:self.memory.clone(),offset:self.offset.checked_add(from)?,len:to-from})
    }

    /// The reserved slice is exclusively writable until its publication.
    pub(crate) unsafe fn write_snapshot(&self,bytes:&[u8]){
        assert_eq!(self.len,bytes.len());
        let dst=self.memory.data+self.offset;
        unsafe{std::ptr::copy_nonoverlapping(bytes.as_ptr(),dst as *mut u8,bytes.len());}
        #[cfg(target_arch="x86_64")]
        unsafe{std::arch::x86_64::_mm_sfence();}
        #[cfg(not(target_arch="x86_64"))]
        std::sync::atomic::fence(Ordering::SeqCst);
    }

    /// The caller orders this native copy before its first consumer.
    pub(crate) unsafe fn copy_range_to(&self,list:&ID3D12GraphicsCommandList,buffer:&ID3D12Resource,offset:u64,from:usize,len:usize){
        assert!(from.checked_add(len).is_some_and(|end|end<=self.len));
        unsafe{list.CopyBufferRegion(buffer,offset,&self.memory.buffer,(self.offset+from) as u64,len as u64);}
    }

    /// Return the allocation only when its final GPU reader has completed.
    pub(crate) unsafe fn finished(self){
        if let Ok(memory)=std::sync::Arc::try_unwrap(self.memory){give_back(memory);}
    }
}

// DR XVIII / LARP #1309 (GPL-3.0-or-later). Reserve and enqueue a
// disjoint immutable upload slice under the registry lock; finish its
// exact copy before returning to the announcing title thread. Unlike
// the reference, a failed/abandoned copy must poison, not upload zeros.
#[must_use]
pub(crate) struct DeferredEventCopy {
    capture:StagedCapture,
    source:usize,
    direct_read:bool,
    ready:std::sync::Arc<std::sync::OnceLock<bool>>,
}

impl DeferredEventCopy {
    pub(crate) fn completion(&self)->std::sync::Arc<std::sync::OnceLock<bool>>{
        self.ready.clone()
    }

    pub(crate) fn finish(self)->bool{
        let dst=self.capture.memory.data+self.capture.offset;
        let ok=read_event_bytes(self.direct_read,self.source,dst,self.capture.len);
        let _=self.ready.set(ok);
        ok
    }
}

impl Drop for DeferredEventCopy {
    fn drop(&mut self){
        // A drain must not wait forever or submit an uninitialized slice
        // if its producer unwinds or is abandoned.
        let _=self.ready.set(false);
    }
}

#[inline]
fn read_event_bytes(direct_read:bool,src:usize,dst:usize,len:usize)->bool{
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let direct=direct_read && unsafe{crate::safecopy::copy_event(dst as *mut u8,src as *const u8,len)};
    if !direct {
        let mut done=0usize;
        if unsafe{ReadProcessMemory(GetCurrentProcess(),src as *const _,dst as *mut _,len,&mut done)}==0
            || done!=len{return false;}
        // Kernel fallback must publish the same write-combined bytes
        // before readiness becomes visible on another core.
        #[cfg(target_arch="x86_64")]
        unsafe{std::arch::x86_64::_mm_sfence();}
        #[cfg(not(target_arch="x86_64"))]
        std::sync::atomic::fence(Ordering::SeqCst);
    }
    #[cfg(test)]
    if direct{DIRECT_CAPTURE_BYTES.fetch_add(len as u64,Ordering::Relaxed);}
    true
}

impl EventStaging {
    pub(crate) fn reserve_deferred(&mut self,src:usize,len:usize)
        ->Option<(StagedCapture,DeferredEventCopy)>{
        if len==0 || src.checked_add(len).is_none(){return None;}
        let offset=self.cut_offset(len)?;
        let end=offset.checked_add(len)?;
        self.memory.data.checked_add(end)?;
        self.used=end;
        let capture=StagedCapture{memory:self.memory.clone(),offset,len};
        let copy=DeferredEventCopy{capture:capture.clone(),source:src,direct_read:self.direct_read,
            ready:std::sync::Arc::new(std::sync::OnceLock::new())};
        Some((capture,copy))
    }

    pub(super) fn reserve(host:&Host)->Option<Self> {
        Self::reserve_size(host,16<<20)
    }

    // Pack tiny completed value writes into one ordinary upload arena.
    pub(crate) fn reserve_values(host:&Host)->Option<Self>{
        Self::reserve_size(host,64<<10)
    }

    pub(super) fn reserve_initial(host:&Host,len:usize)->Option<Self> {
        // Initial fill should not take a second CPU snapshot. The registry
        // has the same 512 MiB admission bound; allocate outside its lock.
        if len>crate::semantic_heap::MAX_PENDING {return None;}
        // larp-amd uses 16 MiB arenas and dedicated large uploads. The
        // initial snapshot must remain contiguous; retire its oversized
        // allocation after the first consumer rather than keep it warm.
        let mut arena=Self::reserve_size(host,(len as u64).max(16<<20))?;
        arena.exhausted=len>16<<20;
        Some(arena)
    }

    // Allocated before the registry lock; an event >4 MiB does not
    // displace or consume the normal 16 MiB arena.
    pub(crate) fn reserve_dedicated(host:&Host,len:usize)->Option<Self>{
        if len<=4<<20 || len>crate::semantic_heap::MAX_PENDING{return None;}
        Self::reserve_size(host,len as u64)
    }

    pub(crate) fn reserve_piece(host:&Host,len:usize)->Option<Self>{
        if len==0 || len>crate::semantic_heap::MAX_PENDING{return None;}
        Self::reserve_size(host,if len>4<<20{len as u64}else{16<<20})
    }

    pub(crate) fn fits(&self,len:usize)->bool{
        let room=self.used.checked_add(15).map(|n|n&!15).and_then(|n|n.checked_add(len));
        room.is_some_and(|n|n as u64<=self.memory.size)
            || (len as u64<=self.memory.size && std::sync::Arc::strong_count(&self.memory)==1)
    }

    fn reserve_size(host:&Host,size:u64)->Option<Self> {
        // Install the existing fault handler before entering the registry.
        let direct_read=crate::safecopy::on();
        Some(Self{memory:std::sync::Arc::new(memory(host,size)?),used:0,exhausted:false,direct_read})
    }

    pub(crate) fn exhausted(&self)->bool { self.exhausted }

    // Reuse the same hot upload span when the previous batch's consumer
    // actually retired. Do not rotate through a megabyte of cold cache
    // lines on synchronous or shallow-flight workloads. Pending/flight
    // captures retain Arc ownership, so no reset before their fence.
    pub(crate) fn rewind_if_idle(&mut self)->bool {
        if self.used==0{return true;}
        if std::sync::Arc::get_mut(&mut self.memory).is_none(){return false;}
        self.used=0;
        self.exhausted=false;
        true
    }

    // Match Larp's arena lifetime: append across submissions, not one
    // arena checkout per consumer. Reset only with exclusive ownership;
    // pending versions and submitted GPU reads retain strong references.
    fn cut_offset(&mut self,len:usize)->Option<usize> {
        let offset=self.used.checked_add(15)? & !15;
        if offset.checked_add(len)? as u64<=self.memory.size {
            return Some(offset);
        }
        if len as u64<=self.memory.size && std::sync::Arc::get_mut(&mut self.memory).is_some() {
            self.used=0;
            self.exhausted=false;
            return Some(0);
        }
        self.exhausted=true;
        None
    }

    // Reserve without copying while holding the event registry.
    pub(crate) fn reserve_snapshot(&mut self,len:usize)->Option<StagedCapture>{
        if len==0{return None;}
        let offset=self.cut_offset(len)?;
        let end=offset.checked_add(len)?;
        self.memory.data.checked_add(end)?;
        self.used=end;
        Some(StagedCapture{memory:self.memory.clone(),offset,len})
    }

    // Copy an owned event snapshot rather than reading title memory again.
    pub(crate) fn capture_snapshot(&mut self,bytes:&[u8])->Option<StagedCapture>{
        let capture=self.reserve_snapshot(bytes.len())?;
        // This reservation has no other writer or published GPU consumer.
        unsafe{capture.write_snapshot(bytes);}
        Some(capture)
    }

    // Ok(None) means no room: use the existing immutable CPU capture.
    // Err means incomplete read: poison the proof, never publish bytes.
    pub(crate) fn capture(&mut self,src:usize,len:usize)->Result<Option<StagedCapture>,()> {
        self.capture_padded(src,len,len)
    }

    /// The logical title payload is read exactly. Only the placement's
    /// private trailing padding is initialized to zero.
    pub(crate) fn capture_padded(&mut self,src:usize,len:usize,total:usize)->Result<Option<StagedCapture>,()> {
        if total<len || total-len>=256{return Err(());}
        let Some(offset)=self.cut_offset(total) else {return Ok(None);};
        let end=offset.checked_add(total).ok_or(())?;
        let dst=self.memory.data.checked_add(offset).ok_or(())?;
        // SAFETY: this append-only piece is not exposed yet, disjoint from
        // earlier captures and live GPU reads. The dedicated failure exit
        // does not acquire mapping/guard locks; sfence publishes WC writes.
        // On fault or unavailable handler retry the *entire* exact kernel
        // read, never publish a partially copied or zero-filled range.
        if !read_event_bytes(self.direct_read,src,dst,len){return Err(());}
        if total!=len{
            unsafe{std::ptr::write_bytes((dst as *mut u8).add(len),0,total-len);}
            #[cfg(target_arch="x86_64")]
            unsafe{std::arch::x86_64::_mm_sfence();}
            #[cfg(not(target_arch="x86_64"))]
            std::sync::atomic::fence(Ordering::SeqCst);
        }
        self.used=end;
        Ok(Some(StagedCapture{memory:self.memory.clone(),offset,len:total}))
    }
}

#[cfg(test)]
pub(super) static DIRECT_CAPTURE_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

#[cfg(test)]
pub(super) static STAGED_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
#[cfg(test)]
pub(super) static PARALLEL_SNAPSHOT_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
#[cfg(test)]
pub(crate) static CACHED_SNAPSHOT_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
#[cfg(test)]
pub(super) static SERIAL_SNAPSHOT_BYTES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

struct MappedRun {
    at:usize,
    len:usize,
    offset:u64,
    source:Option<StagedCapture>,
}

// DR XVIII / LARP #936 (GPL-3.0-or-later): fuse only exactly adjacent
// destination AND staging intervals. A live title gap may already contain
// a later revision, so neither the ordered nor overlay path reads it.
fn adjacent_copy(at:usize,len:usize,offset:u64,next_at:usize,next_offset:u64)->bool {
    at.checked_add(len)==Some(next_at) && offset.checked_add(len as u64)==Some(next_offset)
}

fn ordered_copy_runs(writes:&[crate::semantic_heap::Capture])
    ->impl Iterator<Item=(&StagedCapture,usize,usize)> {
    let mut iter=writes.iter().peekable();
    std::iter::from_fn(move||{
        let first=iter.next()?;
        let source=first.staged().expect("validated ordered source");
        let mut len=source.len;
        while let Some(next)=iter.peek(){
            let s=next.staged().expect("validated ordered source");
            if !adjacent_copy(first.offset,len,source.offset as u64,next.offset,s.offset as u64) ||
                !std::sync::Arc::ptr_eq(&source.memory,&s.memory){break;}
            len+=s.len;
            iter.next();
        }
        Some((source,first.offset,len))
    })
}

struct GatherUpload {
    meta:Memory,
    pass:&'static Pass,
}

impl GatherUpload {
    fn new(host:&Host,dest:&ID3D12Resource,runs:&[MappedRun],bytes:u64)->Option<Self>{
        if !gather_enabled() || !(8..=128).contains(&runs.len()) || bytes>16<<10{return None;}
        let first=runs.first()?.source.as_ref()?;
        let desc=unsafe{dest.GetDesc()};
        if desc.Flags.0 & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.0==0{return None;}
        // Validate every bound before allocation or GPU publication. All
        // source slices belong to the same retained arena, no CPU reread.
        if !runs.iter().all(|r|{
            r.source.as_ref().is_some_and(|s|std::sync::Arc::ptr_eq(&s.memory,&first.memory))
            && r.len!=0 && r.len<=SHORT && r.at%4==0 && r.offset%4==0 && r.len%4==0
            && r.at.checked_add(r.len).is_some_and(|end|end as u64<=desc.Width && end<=u32::MAX as usize)
            && r.offset.checked_add(r.len as u64).is_some_and(|end|end<=first.memory.size && end<=u32::MAX as u64)
        }){return None;}
        let pass=gather_pass(host)?;
        let meta=memory(host,(runs.len()*16) as u64)?;
        for (i,r) in runs.iter().enumerate(){
            let words=[r.offset as u32,r.at as u32,r.len as u32,0];
            // Exclusive metadata reservation; all four dwords initialized.
            unsafe{std::ptr::copy_nonoverlapping(words.as_ptr().cast::<u8>(),(meta.data+i*16) as *mut u8,16);}
        }
        #[cfg(target_arch="x86_64")]
        unsafe{std::arch::x86_64::_mm_sfence();}
        #[cfg(not(target_arch="x86_64"))]
        std::sync::atomic::fence(Ordering::SeqCst);
        Some(Self{meta,pass})
    }

    unsafe fn record(&self,list:&ID3D12GraphicsCommandList,dest:&ID3D12Resource,runs:&[MappedRun]){
        let source=&runs[0].source.as_ref().expect("gather arena").memory.buffer;
        // Only a separate DIRECT prelude: COMMON buffer promotion and
        // ExecuteCommandLists decay are identical to the existing scatter
        // contract. Never record this on COPY or inline into the consumer.
        unsafe{
            list.SetComputeRootSignature(&self.pass.root);
            list.SetPipelineState(&self.pass.pso);
            list.SetComputeRootShaderResourceView(0,source.GetGPUVirtualAddress());
            list.SetComputeRootShaderResourceView(1,self.meta.buffer.GetGPUVirtualAddress());
            list.SetComputeRootUnorderedAccessView(2,dest.GetGPUVirtualAddress());
            list.Dispatch(runs.len() as u32,1,1);
        }
        #[cfg(test)]
        DR15_GATHER_DISPATCHES.fetch_add(1,Ordering::Relaxed);
    }
}

#[cfg(test)]
pub(super) static DR15_GATHER_DISPATCHES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

struct MappedUpload {
    runs:Vec<MappedRun>,
    gather:Option<GatherUpload>,
    fallback:Option<Memory>,
    bytes:u64,
}

impl MappedUpload {
    fn new(host:&Host,dest:&ID3D12Resource,writes:&[crate::semantic_heap::Capture],ranges:&[crate::semantic_ranges::CopyRange])->Option<Self> {
        let mut runs=Vec::with_capacity(ranges.len());
        let mut needed=0u64;
        let mut bytes=0u64;
        for r in ranges {
            let w=&writes[r.source];
            let len=r.end-r.at;
            let source=w.staged().cloned();
            let offset=if let Some(s)=&source {
                if r.offset.checked_add(len)?>s.len {return None;}
                s.offset.checked_add(r.offset)? as u64
            }else{
                let offset=needed;
                needed=needed.checked_add((len as u64).next_multiple_of(16))?;
                offset
            };
            bytes=bytes.checked_add(len as u64)?;
            runs.push(MappedRun{at:r.at,len,offset,source});
        }
        let fallback=if needed==0 {None}else{Some(memory(host,needed)?)};
        for (r,run) in ranges.iter().zip(&runs) {
            if run.source.is_none() {
                let src=writes[r.source].cpu_bytes()?.get(r.offset..r.offset+run.len)?;
                let dest=fallback.as_ref()?;
                // SAFETY: fallback pieces are exclusive, disjoint and sized.
                unsafe {std::ptr::copy_nonoverlapping(src.as_ptr(),(dest.data+run.offset as usize) as *mut u8,run.len);}
            }
        }
        #[cfg(test)]
        STAGED_BYTES.fetch_add(runs.iter().filter(|r|r.source.is_some()).map(|r|r.len as u64).sum(),Ordering::Relaxed);
        // Count/stage the individual exact slices before joining. The
        // merged command still holds the same source arena through its fence.
        runs.dedup_by(|next,prior|{
            let same=match (&next.source,&prior.source){
                (Some(a),Some(b))=>std::sync::Arc::ptr_eq(&a.memory,&b.memory),
                (None,None)=>true,
                _=>false,
            };
            if same && adjacent_copy(prior.at,prior.len,prior.offset,next.at,next.offset){
                prior.len+=next.len;true
            }else{false}
        });
        let gather=GatherUpload::new(host,dest,&runs,bytes);
        Some(Self{runs,gather,fallback,bytes})
    }

    unsafe fn record(&self,list:&ID3D12GraphicsCommandList,dest:&ID3D12Resource) {
        if let Some(gather)=&self.gather{
            unsafe{gather.record(list,dest,&self.runs);}
            return;
        }
        for r in &self.runs {
            let source=match &r.source {
                Some(s)=>&s.memory.buffer,
                None=>&self.fallback.as_ref().expect("fallback piece").buffer,
            };
            // SAFETY: caller orders this prelude, destinations are disjoint
            // and every source is kept through the real consumer fence.
            unsafe {list.CopyBufferRegion(dest,r.at as u64,source,r.offset,r.len as u64);}
        }
    }

    unsafe fn finished(self) {
        if let Some(gather)=self.gather {give_back(gather.meta);}
        if let Some(memory)=self.fallback {give_back(memory);}
        for r in self.runs {
            if let Some(s)=r.source {
                // A later pending capture or flight can still own the arena.
                // Only its last completed owner returns it to the shared pool.
                if let Ok(memory)=std::sync::Arc::try_unwrap(s.memory) {give_back(memory);}
            }
        }
    }
}

// Larp's queued/cut model is adapted to XMEM's existing submission ownership.
// No separate D3D12 allocator, retirement queue or staging cache is created.
use crate::semantic_ranges::{Copies as EventCopies, CopyRange as EventRange, joined as join_events, outside as outside_events};

/// A pending batch for one persistent replica. The engine adapter must
/// serialize capture and detach under its event lock, with the ownership
/// registry supplying GPU-only exclusions. The batch cannot be reused after
/// submission; its memory remains owned until the consumer fence completes.
pub(super) struct EventBatch {
    width: usize,
    excluded: Vec<(usize,usize)>,
    buffers: Vec<Memory>,
    used: usize,
    copies: EventCopies,
    failed: bool,
}

impl EventBatch {
    pub(super) fn new(width: usize, excluded: &[(usize,usize)]) -> Self {
        Self {
            width, excluded: join_events(excluded), buffers: Vec::new(),
            used: 0, copies: EventCopies::default(),
            failed: excluded.iter().any(|&(a,b)| a >= b || b > width),
        }
    }

    /// The caller provides live bytes at event time (not a deferred pointer).
    /// Allocation/read failure permanently poisons this batch. The consumer
    /// must stop rather than fall back to a stale replica.
    pub(super) fn capture(&mut self, host: &Host, at: usize, bytes: &[u8]) -> bool {
        self.capture_with(at, bytes, |size| memory(host, size))
    }

    fn capture_with(&mut self, at: usize, bytes: &[u8], mut allocate: impl FnMut(u64) -> Option<Memory>) -> bool {
        let Some(end) = at.checked_add(bytes.len()).filter(|&end| end <= self.width) else {
            self.failed = true;
            return false;
        };
        if self.failed { return false; }
        for (a,b) in outside_events(at,end,&self.excluded) {
            let len=b-a;
            let aligned=self.used.checked_add(15).map(|v| v & !15);
            let fits=aligned.and_then(|v| v.checked_add(len))
                .is_some_and(|end| self.buffers.last().is_some_and(|m| end as u64 <= m.size));
            let offset=if fits { aligned.expect("checked alignment") } else {
                // Reuse the existing bounded SPARE pool. Never reuse
                // a buffer still held by another batch or flight.
                let Some(m)=allocate(len as u64) else {
                    self.failed=true;
                    return false;
                };
                self.buffers.push(m);
                0
            };
            let source=self.buffers.len()-1;
            let m=&self.buffers[source];
            // SAFETY: this batch exclusively owns this mapped upload buffer;
            // [offset, offset+len) is checked and never overwritten.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr().add(a-at),
                    (m.data as *mut u8).add(offset),len);
            }
            self.used=offset+len;
            if !self.copies.insert(EventRange{at:a,end:b,source,offset}) {
                self.failed=true;
                return false;
            }
        }
        true
    }

    /// Record only when the exact exclusion set is still current. The
    /// destination starts in COMMON, and the caller orders the list before
    /// all consumers. No command is emitted on a failed or stale batch.
    /// # Safety
    /// Open direct list; live matching replica; caller retains this batch
    /// and replica through the consumer fence. No concurrent GPU access.
    pub(super) unsafe fn record(
        &self, list: &ID3D12GraphicsCommandList, dest: &ID3D12Resource,
        excluded: &[(usize,usize)],
    ) -> bool {
        if self.failed || excluded.iter().any(|&(a,b)| a >= b || b > self.width)
            || self.excluded != join_events(excluded)
            || unsafe { dest.GetDesc() }.Width < self.width as u64 {
            return false;
        }
        for r in self.copies.iter() {
            // SAFETY: disjoint destinations and exclusively held staging.
            unsafe { list.CopyBufferRegion(dest,r.at as u64,
                &self.buffers[r.source].buffer,r.offset as u64,(r.end-r.at) as u64) };
        }
        true
    }

    /// Return the immutable staging buffers to the same pool used by
    /// CardPlan. Call only once the real consumer fence is complete.
    /// # Safety
    /// No submitted GPU work still refers to these buffers.
    pub(super) unsafe fn finished(self) {
        for m in self.buffers { give_back(m); }
    }
}

/// A detached batch plus the exact persistent destination and exclusion
/// snapshot. No title pointers or mutable staging survive detachment.
// A semantic upload has exactly one destination; no vector of per-copy
// plans is needed. Retain the same shared send-pool memory and recorder.
enum EventData {
    Direct(EventBatch),
    Packed(Memory,Copy,(u64,u64)),
    Mapped(MappedUpload),
    // Larp-style ordered native copies: the detached event records are
    // already the copy plan. Do not allocate a second set of range records.
    Ordered(Vec<crate::semantic_heap::Capture>,u64,u64),
}

pub(super) struct EventUpload {
    data: EventData,
    dest: ID3D12Resource,
    excluded: Vec<(usize,usize)>,
    proof: Option<crate::semantic_heap::HeapProof>,
}

impl EventUpload {
    pub(super) fn new(batch: EventBatch, dest: ID3D12Resource, excluded: &[(usize,usize)]) -> Self {
        Self { data:EventData::Direct(batch), dest, excluded: excluded.to_vec(), proof: None }
    }

    /// Stage detached immutable event bytes into XMEM's existing pool;
    /// no registry/event lock is held during host memory allocation.
    pub(super) fn from_capture(host:&Host, mut captured:crate::semantic_heap::Captured, dest:ID3D12Resource) -> Option<Self> {
        let began=crate::clock::Instant::now();
        // These disjoint reservations belong to this detached submission.
        // Complete the immutable CPU copies outside the registry lock.
        // Only large independent dense slices use the existing bounded
        // worker pool. Small/unaffected submissions allocate no work list.
        // The drain already knows which reservations succeeded. In the
        // ordinary no-reservation path there is no extra walk of the writes.
        let (reserved_count,reserved_bytes)=captured.reserved;
        if reserved_count>=2 && reserved_bytes>4<<20{
            let mut work=Vec::with_capacity(reserved_count);
            work.extend(captured.writes.iter_mut()
                .filter_map(crate::semantic_heap::Capture::take_reserved_snapshot));
            debug_assert_eq!(work.len(),reserved_count);
            debug_assert_eq!(work.iter().map(|w|w.len()).sum::<usize>(),reserved_bytes);
            // wide_each is a synchronous join. Each copy fences its own
            // write-combined stores before signaling worker completion.
            // Neither the registry lock nor live title memory is involved.
            #[cfg(test)]
            {
                let actual=work.iter().map(|w|w.len()).sum::<usize>();
                assert_eq!((work.len(),actual),(reserved_count,reserved_bytes));
                PARALLEL_SNAPSHOT_BYTES.fetch_add(actual as u64,Ordering::Relaxed);
            }
            crate::shadow::wide_each(work.len(),move |i|work[i].finish());
        }else if reserved_count!=0{
            #[cfg(test)]
            SERIAL_SNAPSHOT_BYTES.fetch_add(reserved_bytes as u64,Ordering::Relaxed);
            for write in &mut captured.writes{
                write.finish_reserved_snapshot();
            }
        }
        let proof=captured.proof;
        // The registry has clipped every capture against its immutable
        // exclusions. Recheck exact bounds and disjointness in one pass;
        // preserve announcement order on any overlap by using the overlay.
        let mut previous_end=0usize;
        let mut previous_source:Option<&StagedCapture>=None;
        let mut logical=0u64;
        let mut runs=0u64;
        let ordered=!captured.writes.is_empty() && captured.writes.iter().all(|w| {
            let Some(staged)=w.staged() else{return false;};
            let Some(end)=w.offset.checked_add(staged.len) else{return false;};
            if staged.len==0 || w.offset<previous_end || end>proof.span.len()
                || (w.initial_full && (w.offset!=0 || staged.len!=proof.span.len()))
                || (!w.initial_full && crate::semantic_ranges::intersection(&proof.excluded,w.offset,end).is_some())
                || staged.offset.checked_add(staged.len).is_none_or(|n|n as u64>staged.memory.size) {
                return false;
            }
            // Count fused commands in the existing validation pass;
            // scattered writes never require a second planning walk.
            if w.offset!=previous_end || previous_source.is_none_or(|prior|
                prior.offset.checked_add(prior.len)!=Some(staged.offset) ||
                !std::sync::Arc::ptr_eq(&prior.memory,&staged.memory)){
                runs+=1;
            }
            previous_source=Some(staged);
            previous_end=end;
            logical+=staged.len as u64;
            true
        });
        if ordered && !(gather_enabled() && (8..=128).contains(&runs) && logical<=16<<10) {
            STATS[0].fetch_add(logical,Ordering::Relaxed);
            STATS[1].fetch_add(runs,Ordering::Relaxed);
            STATS[3].fetch_add(began.elapsed().as_micros() as u64,Ordering::Relaxed);
            #[cfg(test)]
            STAGED_BYTES.fetch_add(logical,Ordering::Relaxed);
            return Some(Self{data:EventData::Ordered(captured.writes,logical,runs),dest,excluded:Vec::new(),proof:Some(proof)});
        }
        // Overlay before staging: overwritten bytes are never packed or
        // copied to upload memory. Use the existing native Copy/Own layout.
        let range=|i:usize,w:&crate::semantic_heap::Capture| {
            let end=w.offset.checked_add(w.len())?;
            if w.offset>=end || end>proof.span.len()
                || (w.initial_full && (w.offset!=0 || w.len()!=proof.span.len()))
                || (!w.initial_full && crate::semantic_ranges::intersection(&proof.excluded,w.offset,end).is_some()) {return None;}
            Some(EventRange{at:w.offset,end,source:i,offset:0})
        };
        let single;
        let multiple;
        let final_ranges:&[EventRange]=if let [w]=captured.writes.as_slice() {
            // One immutable interval requires no sorting, overlay or heap
            // allocation for the interval plan.
            single=range(0,w)?;
            std::slice::from_ref(&single)
        }else{
            let ranges=captured.writes.iter().enumerate()
                .map(|(i,w)|range(i,w)).collect::<Option<Vec<_>>>()?;
            multiple=crate::semantic_ranges::final_ranges(ranges)?;
            &multiple
        };
        if captured.writes.iter().any(|w|w.staged().is_some()) {
            let mapped=MappedUpload::new(host,&dest,&captured.writes,final_ranges)?;
            STATS[0].fetch_add(mapped.bytes,Ordering::Relaxed);
            STATS[1].fetch_add(mapped.runs.len() as u64,Ordering::Relaxed);
            STATS[3].fetch_add(began.elapsed().as_micros() as u64,Ordering::Relaxed);
            return Some(Self{data:EventData::Mapped(mapped),dest,excluded:Vec::new(),proof:Some(proof)});
        }
        // larp-amd HeapFeed uses native copies, including CPU fallback
        // bytes. Keep the existing overlay (disjoint final destinations),
        // but never introduce a compute pass on the reference copy lane.
        let mut size=0u64;
        let mut runs=Vec::with_capacity(final_ranges.len());
        let mut logical=0u64;
        for r in final_ranges {
            let len=r.end-r.at;
            runs.push((r.at,size,len));
            size=size.checked_add((len as u64).next_multiple_of(16))?;
            logical=logical.checked_add(len as u64)?;
        }
        if size==0 || size>u32::MAX as u64{return None;}
        let memory=memory(host,size)?;
        for (r,&(_,offset,len)) in final_ranges.iter().zip(&runs) {
            let source=captured.writes[r.source].cpu_bytes()?.get(r.offset..r.offset+len)?;
            unsafe {std::ptr::copy_nonoverlapping(source.as_ptr(),(memory.data+offset as usize) as *mut u8,len);}
        }
        runs.dedup_by(|next,prior|{
            if adjacent_copy(prior.0,prior.2,prior.1,next.0,next.1){
                prior.2+=next.2;true
            }else{false}
        });
        let ranges=runs.len() as u64;
        STATS[0].fetch_add(logical,Ordering::Relaxed);
        STATS[1].fetch_add(ranges,Ordering::Relaxed);
        STATS[3].fetch_add(began.elapsed().as_micros() as u64,Ordering::Relaxed);
        Some(Self{data:EventData::Packed(memory,Copy{runs,pairs:(size,0)},(logical,ranges)),dest,excluded:Vec::new(),proof:Some(proof)})
    }

    pub(super) fn destination(&self) -> &ID3D12Resource { &self.dest }

    // Copy-only plans end in COPY_DEST. Gather requires its own direct call.
    pub(super) fn copy_only(&self) -> bool {
        matches!(&self.data, EventData::Ordered(..))
            || matches!(&self.data,EventData::Mapped(mapped) if mapped.gather.is_none())
            || matches!(&self.data,EventData::Packed(_,copy,_) if copy.pairs.1==0)
    }

    /// Logical destination bytes and disjoint copy ranges, after overlay.
    pub(super) fn counts(&self)->(u64,u64) {
        match &self.data {
            EventData::Direct(batch)=>batch.copies.iter().fold((0,0),|(bytes,runs),r|(bytes+(r.end-r.at) as u64,runs+1)),
            EventData::Packed(_,_,counts)=>*counts,
            EventData::Mapped(mapped)=>(mapped.bytes,mapped.runs.len() as u64),
            EventData::Ordered(_,bytes,runs)=>(*bytes,*runs),
        }
    }

    /// # Safety
    /// The caller orders this prelude before consumers and keeps this upload
    /// alive until their fence completes.
    pub(super) unsafe fn record(&self, host:&Host,list: &ID3D12GraphicsCommandList) -> bool {
        if self.proof.as_ref().is_some_and(|p| !crate::semantic_observer::graphics_current(p)) { return false; }
        match &self.data {
            EventData::Direct(batch)=>unsafe {batch.record(list,&self.dest,&self.excluded)},
            EventData::Packed(memory,copy,_)=>{
                unsafe {record_copies(host,list,&memory.buffer,std::iter::once((&self.dest,copy)));}
                true
            }
            EventData::Mapped(mapped)=>{unsafe {mapped.record(list,&self.dest);} true}
            EventData::Ordered(writes,..)=>{
                for (s,at,len) in ordered_copy_runs(writes) {
                    // SAFETY: joined ranges are contiguous in the same
                    // retained upload arena and disjoint in the destination.
                    unsafe {list.CopyBufferRegion(&self.dest,at as u64,&s.memory.buffer,s.offset as u64,len as u64);}
                }
                true
            }
        }
    }

    /// # Safety
    /// The submission that consumed this upload has completed.
    pub(super) unsafe fn finished(self) {
        match self.data {
            EventData::Direct(batch)=>unsafe{batch.finished()},
            EventData::Packed(memory,_,_)=>give_back(memory),
            EventData::Mapped(mapped)=>unsafe{mapped.finished()},
            EventData::Ordered(writes,..)=>{
                for w in writes {
                    let s=w.into_staged().expect("validated mapped piece");
                    if let Ok(memory)=std::sync::Arc::try_unwrap(s.memory) {give_back(memory);}
                }
            }
        }
    }
}

#[cfg(all(test,feature="diagnostics"))]
#[test]
#[ignore = "requires explicit software D3D12 adapter"]
fn dr15_event_upload_warp_exact() {
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let host=host().expect("WARP device");
    let _submission=host.submitted.lock().unwrap_or_else(|e| e.into_inner());
    // A mapped arena with a live piece cannot reset its cursor. Once
    // the last external owner is released, it can reuse the same storage.
    // These are unsubmitted pieces; submitted pieces use the fence path.
    let mut arena=EventStaging::reserve(host).unwrap();
    assert!(arena.direct_read,"native fault handler installed");
    use windows_sys::Win32::System::Memory::{VirtualAlloc,VirtualFree,MEM_RESERVE,MEM_COMMIT,MEM_RELEASE,PAGE_READWRITE};
    let hole=unsafe{VirtualAlloc(std::ptr::null(),8192,MEM_RESERVE,PAGE_READWRITE)};
    assert!(!hole.is_null());
    assert_eq!(unsafe{VirtualAlloc(hole,4096,MEM_COMMIT,PAGE_READWRITE)},hole);
    unsafe{std::ptr::write_bytes(hole.cast::<u8>(),0x71,4096);}
    let before=arena.used;
    // A cross-page partial read must not publish or advance the arena.
    assert!(arena.capture(hole as usize,8192).is_err());
    assert_eq!(arena.used,before);
    // A tiny cross-page capture must also fail without publishing a slice.
    assert!(arena.capture(hole as usize+4096-32,64).is_err());
    assert_eq!(arena.used,before);
    let direct_before=DIRECT_CAPTURE_BYTES.load(Ordering::Relaxed);
    let exact=arena.capture(hole as usize,4096).unwrap().unwrap();
    assert_eq!(DIRECT_CAPTURE_BYTES.load(Ordering::Relaxed)-direct_before,4096);
    drop(exact);
    assert_ne!(unsafe{VirtualFree(hole,0,MEM_RELEASE)},0);
    arena.used=0;
    let size=arena.memory.size as usize;
    let source=vec![0x6au8;size];
    let held=arena.capture(source.as_ptr() as usize,size).unwrap().unwrap();
    assert_eq!(held.offset,0);
    assert!(arena.capture(source.as_ptr() as usize,1).unwrap().is_none());
    assert!(arena.exhausted());
    drop(held);
    let next=arena.capture(source.as_ptr() as usize,64).unwrap().unwrap();
    assert_eq!(next.offset,0);
    assert!(!arena.exhausted());
    let beside=arena.capture(source.as_ptr() as usize,64).unwrap().unwrap();
    assert_eq!(beside.offset,64);
    assert!(std::sync::Arc::ptr_eq(&next.memory,&beside.memory));
    assert!(!arena.rewind_if_idle(),"live pieces prevent early overwrite");
    drop(beside);drop(next);
    assert!(arena.rewind_if_idle());
    let reused=arena.capture(source.as_ptr() as usize,64).unwrap().unwrap();
    assert_eq!(reused.offset,0);
    drop(reused);
    if let Ok(memory)=std::sync::Arc::try_unwrap(arena.memory) {give_back(memory);}
    const N:usize=8192;
    let card=host.uav_buffer(N as u64).expect("persistent replica");
    let back=host.read_back_buffer(N as u64).expect("readback");
    let own=[(2048,3072)];
    let mut expected=vec![0x31u8;N];
    let mut initial=EventBatch::new(N,&[]);
    assert!(initial.capture(host,0,&expected));
    let mut update=EventBatch::new(N,&own);
    let mut title=vec![0x79u8;N];
    assert!(update.capture(host,1024,&title[1024..4096]));
    expected[1024..2048].fill(0x79);
    expected[3072..4096].fill(0x79);
    title[1536..3584].fill(0xab);
    assert!(update.capture(host,1536,&title[1536..3584]));
    expected[1536..2048].fill(0xab);
    expected[3072..3584].fill(0xab);
    // Source changes after announcement must not alter queued bytes.
    title.fill(0xff);
    let mut bad=EventBatch::new(N,&own);
    assert!(!bad.capture(host,N,&[1]));
    let mut allocation_failure=EventBatch::new(N,&own);
    assert!(!allocation_failure.capture_with(0,&[1;64], |_| None));
    assert!(!allocation_failure.capture(host,0,&[1;64]));
    let mut invalid_exclusion=EventBatch::new(N,&[(N,N+1)]);
    assert!(!invalid_exclusion.capture(host,0,&[1;64]));
    let (b,m)=host.make_prelude().expect("negative control list");
    let (c,n)=host.make_prelude().expect("consumer list");
    // SAFETY: independent allocators and lists; keep all resources alive.
    unsafe {
        b.Reset().unwrap(); m.Reset(&b,None).unwrap();
        assert!(!bad.record(&m,&card,&own));
        assert!(!allocation_failure.record(&m,&card,&own));
        assert!(!invalid_exclusion.record(&m,&card,&[(N,N+1)]));
        assert!(!update.record(&m,&card,&[]));
        m.Close().unwrap();
        // Both uploads pass through the same CardPlan path as real shadow
        // submissions; neither staging batch is released before the fence.
        let first=host.card_before_events(Some(EventUpload::new(initial,card.clone(),&[])), false).expect("initial plan");
        let second=host.card_before_events(Some(EventUpload::new(update,card.clone(),&own)), false).expect("update plan");
        c.Reset().unwrap(); n.Reset(&c,None).unwrap();
        n.CopyBufferRegion(&back,0,&card,0,N as u64); n.Close().unwrap();
        // Separate execute calls reuse the existing implicit buffer decay
        // contract. The consumer is queued strictly behind both preludes.
        host.queue.ExecuteCommandLists(&[Some(n.cast().unwrap())]);
        let fence:ID3D12Fence=host.device.CreateFence(0,D3D12_FENCE_FLAG_NONE).unwrap();
        let event=CreateEventW(None,false,false,None).unwrap();
        host.queue.Signal(&fence,1).unwrap();
        fence.SetEventOnCompletion(1,event).unwrap();
        assert_eq!(WaitForSingleObject(event,60_000).0,0);
        let _=windows::Win32::Foundation::CloseHandle(event);
        assert!(host.device.GetDeviceRemovedReason().is_ok());
        let mut data=std::ptr::null_mut();
        back.Map(0,None,Some(&mut data)).unwrap();
        assert!(!data.is_null());
        assert_eq!(std::slice::from_raw_parts(data.cast::<u8>(),N),expected.as_slice());
        back.Unmap(0,None);
        let completed=fence.GetCompletedValue();
        host.card_done(first,1,completed); host.card_done(second,1,completed);
        bad.finished(); allocation_failure.finished(); invalid_exclusion.finished();
    }
    println!("DR15_EVENT_UPLOAD_WARP_EXACT bytes={N} excluded=1024");
}
