//! Small device-local buffers placed together. Every buffer `Host::uav_buffer`
//! makes is a committed resource, and the AMD driver gives each committed
//! resource in local memory 256 KiB of the card however small it is. An RMV
//! trace of a foxhound run (2026-12-01, RX 7800 XT, Series X profile at 1440p,
//! 2.3 minutes into the world) had 8,622 such allocations, 2,156 MB of the card
//! holding 463 MB of buffers, while the 4 MiB blocks beside them were 90% full.
//! Most were:
//! - title buffers' card copies of 64 KiB (`crate::shadow`, `crate::ahead`);
//! - indirect batch buffers of 64 KiB, two or three per host list
//!   (`HostList::batch_place`);
//! - a list's indirect budget, 256 bytes (`HostList::make_card_budget`);
//! - a card copy's piece hashes, a few dozen bytes.
//!
//! Buffers of [`MOST`] bytes or less are placed in [`BLOCK`]-byte heaps of
//! their own instead, at [`SLOT`] multiples (a buffer's own alignment).
//!
//! The pool keeps a reference to each buffer it placed. A slot is free again
//! once that reference is the last one: no copy, list or heap slot holds the
//! buffer, so no work recorded or in flight can read it ([`Pool::reclaim`]).
//! Owners just drop their buffers, as they did committed ones.
//!
//! `VICTORY_CARD_POOL=0`: every such buffer committed, as before.

use std::collections::HashMap;
use std::sync::Mutex;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::Interface;

/// Bytes of one heap.
const BLOCK: u64 = 4 << 20;
/// Bytes of one slot: a buffer's placement alignment.
const SLOT: u64 = 64 << 10;
/// Slots in a block: one bit each in [`Block::used`].
const SLOTS: u32 = (BLOCK / SLOT) as u32;
/// The largest buffer placed here (four slots).
pub(crate) const MOST: u64 = 256 << 10;
/// Free slots are looked for among buffers nothing holds at most this often,
/// unless there is no room without them.
const RECLAIM_EVERY: std::time::Duration = std::time::Duration::from_secs(1);

struct Block {
    heap: ID3D12Heap,
    used: u64,
}

#[derive(Default)]
struct Pool {
    blocks: Vec<Block>,
    /// Each buffer placed (by raw pointer), the pool's own reference to it,
    /// its block, first slot and slots.
    live: HashMap<usize, (ID3D12Resource, usize, u32, u32)>,
    reclaimed: Option<std::time::Instant>,
}

static POOL: Mutex<Option<Pool>> = Mutex::new(None);

// opt-in real workload census; no overhead in builds without diagnostics.
#[cfg(feature = "diagnostics")]
#[derive(Default)]
struct PoolCensus {
    calls: std::sync::atomic::AtomicU64,
    placed: std::sync::atomic::AtomicU64,
    room_calls: [std::sync::atomic::AtomicU64; 4],
    max_blocks: std::sync::atomic::AtomicU64,
    room_ns: [std::sync::atomic::AtomicU64; 32],
    room_ns_by_n: [[std::sync::atomic::AtomicU64; 32]; 4],
    room_total_ns: std::sync::atomic::AtomicU64,
    wait_ns: [std::sync::atomic::AtomicU64; 32],
    hold_ns: [std::sync::atomic::AtomicU64; 32],
    peak_16ms: std::sync::atomic::AtomicU64,
    burst_window: std::sync::atomic::AtomicU64,
}

#[cfg(feature = "diagnostics")]
static CENSUS: std::sync::OnceLock<PoolCensus> = std::sync::OnceLock::new();

#[cfg(feature = "diagnostics")]
fn census_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_CARD_POOL_CENSUS").is_ok_and(|v| v == "1"))
}

#[cfg(feature = "diagnostics")]
fn pool_census() -> &'static PoolCensus {
    CENSUS.get_or_init(PoolCensus::default)
}

#[cfg(feature = "diagnostics")]
fn census_sample(histogram: &[std::sync::atomic::AtomicU64; 32], elapsed: std::time::Duration) {
    use std::sync::atomic::Ordering::Relaxed;
    let ns = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX).max(1);
    let bucket = ns.ilog2().min(31) as usize;
    histogram[bucket].fetch_add(1, Relaxed);
}

#[cfg(feature = "diagnostics")]
fn census_burst() {
    use std::sync::atomic::Ordering::Relaxed;
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    const COUNT_BITS: u32 = 20;
    const COUNT_MASK: u64 = (1 << COUNT_BITS) - 1;
    let epoch = (START.get_or_init(std::time::Instant::now).elapsed().as_millis() / 16)
        .min(u128::from(u64::MAX >> COUNT_BITS)) as u64;
    let c = pool_census();
    let mut previous = c.burst_window.load(Relaxed);
    loop {
        let old_epoch = previous >> COUNT_BITS;
        if epoch < old_epoch {
            break;
        }
        let count = if epoch == old_epoch {
            (previous & COUNT_MASK).saturating_add(1).min(COUNT_MASK)
        } else {
            1
        };
        let next = (epoch << COUNT_BITS) | count;
        match c.burst_window.compare_exchange_weak(previous, next, Relaxed, Relaxed) {
            Ok(_) => {
                c.peak_16ms.fetch_max(count, Relaxed);
                break;
            }
            Err(actual) => previous = actual,
        }
    }
}

// includes unlock time and covers early returns from allocation.
#[cfg(feature = "diagnostics")]
struct MeasuredPoolGuard {
    guard: Option<std::sync::MutexGuard<'static, Option<Pool>>>,
    held_since: Option<std::time::Instant>,
}

#[cfg(feature = "diagnostics")]
impl MeasuredPoolGuard {
    fn lock(started: Option<std::time::Instant>) -> Self {
        let guard = POOL.lock().unwrap_or_else(|e| e.into_inner());
        let held_since = started.map(|start| {
            census_sample(&pool_census().wait_ns, start.elapsed());
            std::time::Instant::now()
        });
        Self { guard: Some(guard), held_since }
    }
}

#[cfg(feature = "diagnostics")]
impl std::ops::Deref for MeasuredPoolGuard {
    type Target = Option<Pool>;

    fn deref(&self) -> &Self::Target {
        self.guard.as_ref().expect("pool guard")
    }
}

#[cfg(feature = "diagnostics")]
impl std::ops::DerefMut for MeasuredPoolGuard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.guard.as_mut().expect("pool guard")
    }
}

#[cfg(feature = "diagnostics")]
impl Drop for MeasuredPoolGuard {
    fn drop(&mut self) {
        let elapsed = self.held_since.take().map(|started| started.elapsed());
        drop(self.guard.take());
        if let Some(elapsed) = elapsed {
            census_sample(&pool_census().hold_ns, elapsed);
        }
    }
}

#[cfg(feature = "diagnostics")]
fn percentile_upper_ns(histogram: &[u64; 32], percentile: u64) -> u64 {
    let count: u64 = histogram.iter().sum();
    if count == 0 {
        return 0;
    }
    let threshold = count.saturating_mul(percentile).div_ceil(100);
    let mut seen = 0;
    for (bucket, samples) in histogram.iter().enumerate() {
        seen += samples;
        if seen >= threshold {
            return 1u64 << (bucket + 1);
        }
    }
    1u64 << 32
}

/// Sampled each frame-rate interval; 16 ms peak catches short allocation bursts.
#[cfg(feature = "diagnostics")]
pub(crate) fn line(frames: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    if !census_enabled() {
        return;
    }
    let c = pool_census();
    let calls = c.calls.swap(0, Relaxed);
    if calls == 0 {
        return;
    }
    let placed = c.placed.swap(0, Relaxed);
    let room_calls = std::array::from_fn::<_, 4, _>(|i| c.room_calls[i].swap(0, Relaxed));
    let max_blocks = c.max_blocks.swap(0, Relaxed);
    let room = std::array::from_fn::<_, 32, _>(|i| c.room_ns[i].swap(0, Relaxed));
    let room_total_ns = c.room_total_ns.swap(0, Relaxed);
    let by_n: [[u64; 32]; 4] = std::array::from_fn(|n| std::array::from_fn(|i| c.room_ns_by_n[n][i].swap(0, Relaxed)));
    let wait = std::array::from_fn::<_, 32, _>(|i| c.wait_ns[i].swap(0, Relaxed));
    let hold = std::array::from_fn::<_, 32, _>(|i| c.hold_ns[i].swap(0, Relaxed));
    let peak_16ms = c.peak_16ms.swap(0, Relaxed);
    tracing::info!(
        frames, calls, placed, peak_16ms, max_blocks, room_total_ns,
        room_p95_by_n = ?by_n.map(|h| percentile_upper_ns(&h, 95)),
        room_p99_by_n = ?by_n.map(|h| percentile_upper_ns(&h, 99)),
        room_n1 = room_calls[0], room_n2 = room_calls[1],
        room_n3 = room_calls[2], room_n4 = room_calls[3],
        room_p95_upper_ns = percentile_upper_ns(&room, 95),
        room_p99_upper_ns = percentile_upper_ns(&room, 99),
        lock_wait_p95_upper_ns = percentile_upper_ns(&wait, 95),
        lock_wait_p99_upper_ns = percentile_upper_ns(&wait, 99),
        lock_hold_p95_upper_ns = percentile_upper_ns(&hold, 95),
        lock_hold_p99_upper_ns = percentile_upper_ns(&hold, 99),
        "CARD_POOL_ROOM_ACTIVATION_CENSUS"
    );
}


/// Whether small buffers are placed here (`VICTORY_CARD_POOL=0`: no).
pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_CARD_POOL").is_none_or(|v| v != "0"))
}

/// The bits of `n` slots from `first`.
fn mask(first: u32, n: u32) -> u64 {
    (if n >= 64 { u64::MAX } else { (1u64 << n) - 1 }) << first
}

impl Pool {
    /// The slots of buffers only the pool holds any more are free again.
    fn reclaim(&mut self) {
        self.reclaimed = Some(std::time::Instant::now());
        let blocks = &mut self.blocks;
        self.live.retain(|_, (buffer, block, first, n)| {
            if crate::host::references(buffer) <= 1 {
                blocks[*block].used &= !mask(*first, *n);
                false
            } else {
                true
            }
        });
    }

    /// A block and its first slot of `n` free ones in a row, preferring the
    /// fullest block that fits so sparse blocks empty out and can be freed.
    fn room(&self, n: u32) -> Option<(usize, u32)> {
        #[cfg(feature = "diagnostics")]
        let started = census_enabled().then(std::time::Instant::now);
        let found = self.blocks
            .iter()
            .enumerate()
            .filter_map(|(b, block)| {
                let first = (0..=SLOTS - n).find(|&first| block.used & mask(first, n) == 0)?;
                Some((block.used.count_ones(), b, first))
            })
            .max_by_key(|&(used, _, _)| used)
            .map(|(_, b, first)| (b, first));
        #[cfg(feature = "diagnostics")]
        if let Some(started) = started {
            let elapsed = started.elapsed();
            use std::sync::atomic::Ordering::Relaxed;
            let c = pool_census();
            if (1..=4).contains(&n) {
                c.room_calls[(n - 1) as usize].fetch_add(1, Relaxed);
                census_sample(&c.room_ns_by_n[(n - 1) as usize], elapsed);
            }
            c.max_blocks.fetch_max(self.blocks.len() as u64, Relaxed);
            census_sample(&c.room_ns, elapsed);
            c.room_total_ns.fetch_add(elapsed.as_nanos() as u64, Relaxed);
        }
        found
    }

    /// Drops empty blocks beyond `keep_empty` and remaps `live` block indices.
    fn trim_empty(&mut self, keep_empty: usize) -> Vec<ID3D12Heap> {
        self.reclaim();
        let mut kept_empty = 0usize;
        let mut remap = vec![usize::MAX; self.blocks.len()];
        let mut new_blocks = Vec::with_capacity(self.blocks.len());
        let mut dropped = Vec::new();
        for (old_idx, block) in self.blocks.drain(..).enumerate() {
            if block.used == 0 {
                if kept_empty < keep_empty {
                    kept_empty += 1;
                    remap[old_idx] = new_blocks.len();
                    new_blocks.push(block);
                } else {
                    dropped.push(block.heap);
                }
            } else {
                remap[old_idx] = new_blocks.len();
                new_blocks.push(block);
            }
        }
        self.blocks = new_blocks;
        if !dropped.is_empty() {
            for (_, block_idx, _, _) in self.live.values_mut() {
                *block_idx = remap[*block_idx];
            }
        }
        dropped
    }

    /// Room for `n` slots: in a block there, else after a reclaim, else in a
    /// new block.
    fn place(&mut self, device: &ID3D12Device, n: u32) -> Option<(usize, u32)> {
        if self.reclaimed.is_none_or(|t| t.elapsed() >= RECLAIM_EVERY) {
            self.reclaim();
        }
        if let Some(at) = self.room(n) {
            return Some(at);
        }
        self.reclaim();
        if let Some(at) = self.room(n) {
            return Some(at);
        }
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: BLOCK,
            Properties: D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                ..Default::default()
            },
            Alignment: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT as u64,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        };
        let mut heap: Option<ID3D12Heap> = None;
        // SAFETY: plain creation of a device-local heap.
        if let Err(e) = unsafe { device.CreateHeap(&desc, &mut heap) } {
            tracing::warn!(error = %e, "no heap for small buffers; committed ones are made");
            return None;
        }
        self.blocks.push(Block {
            heap: heap?,
            used: 0,
        });
        if self.blocks.len() % 16 == 1 {
            let used: u64 = self
                .blocks
                .iter()
                .map(|b| u64::from(b.used.count_ones()) * SLOT)
                .sum();
            tracing::info!(
                blocks = self.blocks.len(),
                mb = (self.blocks.len() as u64 * BLOCK) >> 20,
                used_mb = used >> 20,
                buffers = self.live.len(),
                "small device-local buffers: a heap more (VICTORY_CARD_POOL)"
            );
        }
        Some((self.blocks.len() - 1, 0))
    }
}

/// Reclaims dropped buffers and retires empty 4 MiB heaps beyond `keep_empty`.
pub(crate) fn trim(keep_empty: usize) {
    let (dropped, remaining) = {
        let mut guard = POOL.lock().unwrap_or_else(|e| e.into_inner());
        let Some(pool) = guard.as_mut() else {
            return;
        };
        let dropped = pool.trim_empty(keep_empty);
        (dropped, pool.blocks.len())
    };
    if !dropped.is_empty() {
        let freed_mb = (dropped.len() as u64 * BLOCK) >> 20;
        tracing::info!(
            freed_blocks = dropped.len(),
            freed_mb,
            remaining_blocks = remaining,
            remaining_mb = (remaining as u64 * BLOCK) >> 20,
            "small device-local buffers: empty heaps returned (VICTORY_CARD_POOL)"
        );
        for heap in dropped {
            crate::host::retire(heap);
        }
    }
}

/// A buffer of `size` bytes in the card's own memory that shaders may write
/// and indirect execution may read, starting in the common state (as
/// `Host::uav_buffer` makes one), placed in a shared heap; `None` if it is
/// too big for the pool, the pool is off, or the heap or the buffer could
/// not be made (the caller then makes a committed one).
pub(crate) fn buffer(device: &ID3D12Device, size: u64) -> Option<ID3D12Resource> {
    if !on() || size == 0 || size > MOST {
        return None;
    }
    let n = size.div_ceil(SLOT) as u32;
    #[cfg(feature = "diagnostics")]
    let started = census_enabled().then(|| {
        use std::sync::atomic::Ordering::Relaxed;
        pool_census().calls.fetch_add(1, Relaxed);
        census_burst();
        std::time::Instant::now()
    });
    #[cfg(feature = "diagnostics")]
    let mut guard = MeasuredPoolGuard::lock(started);
    #[cfg(not(feature = "diagnostics"))]
    let mut guard = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let pool = guard.get_or_insert_with(Pool::default);
    let (block, first) = pool.place(device, n)?;
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    };
    let mut buffer: Option<ID3D12Resource> = None;
    // SAFETY: a buffer at a 64 KiB multiple of a buffer heap, inside it, over
    // slots no live buffer has.
    let made = unsafe {
        device.CreatePlacedResource(
            &pool.blocks[block].heap,
            u64::from(first) * SLOT,
            &desc,
            D3D12_RESOURCE_STATE_COMMON,
            None,
            &mut buffer,
        )
    };
    if let Err(e) = made {
        tracing::warn!(error = %e, size, "no placed small buffer; a committed one is made");
        return None;
    }
    let buffer = buffer?;
    pool.blocks[block].used |= mask(first, n);
    pool.live
        .insert(buffer.as_raw() as usize, (buffer.clone(), block, first, n));
    #[cfg(feature = "diagnostics")]
    if census_enabled() {
        pool_census().placed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    Some(buffer)
}

/// Blocks made, and the bytes of the slots in use.
#[cfg(test)]
fn census() -> (usize, u64) {
    let guard = POOL.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().map_or((0, 0), |p| {
        (
            p.blocks.len(),
            p.blocks
                .iter()
                .map(|b| u64::from(b.used.count_ones()) * SLOT)
                .sum(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "diagnostics")]
    #[test]
    fn room_census_histogram_reports_upper_bound_for_long_tail() {
        let bins = std::array::from_fn(|_| std::sync::atomic::AtomicU64::new(0));
        for _ in 0..9 {
            census_sample(&bins, std::time::Duration::from_nanos(10));
        }
        census_sample(&bins, std::time::Duration::from_nanos(1000));
        let snapshot = std::array::from_fn::<_, 32, _>(|i| {
            bins[i].load(std::sync::atomic::Ordering::Relaxed)
        });
        assert_eq!(percentile_upper_ns(&snapshot, 50), 16);
        assert_eq!(percentile_upper_ns(&snapshot, 95), 1024);
        assert_eq!(percentile_upper_ns(&snapshot, 99), 1024);
        assert_eq!(percentile_upper_ns(&[0; 32], 99), 0);
    }

    #[test]
    fn masks_cover_the_slots_asked() {
        assert_eq!(mask(0, 1), 1);
        assert_eq!(mask(3, 2), 0b11000);
        assert_eq!(mask(0, 64), u64::MAX);
        assert_eq!(mask(60, 4), 0xf << 60);
    }

    #[test]
    fn room_finds_runs_of_free_slots() {
        let Some(host) = crate::host::host() else {
            return;
        };
        let mut pool = Pool::default();
        assert_eq!(pool.room(1), None, "no blocks");
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: BLOCK,
            Properties: D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                ..Default::default()
            },
            Alignment: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT as u64,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        };
        let mut heap: Option<ID3D12Heap> = None;
        unsafe { host.device.CreateHeap(&desc, &mut heap) }.unwrap();
        pool.blocks.push(Block {
            heap: heap.unwrap(),
            used: 0b1011,
        });
        assert_eq!(pool.room(1), Some((0, 2)));
        assert_eq!(pool.room(2), Some((0, 4)));
        pool.blocks[0].used = u64::MAX >> 1;
        assert_eq!(pool.room(1), Some((0, 63)));
        assert_eq!(pool.room(2), None);
    }

    /// A slot is placed again only once nothing but the pool holds the buffer
    /// that was there.
    #[test]
    fn a_slot_is_taken_again_only_when_nothing_holds_its_buffer() {
        let Some(host) = crate::host::host() else {
            return;
        };
        let at = |r: &ID3D12Resource| unsafe { r.GetGPUVirtualAddress() };
        let held = buffer(&host.device, 64 << 10).expect("placed");
        let place = at(&held);
        // Many more while it is held: none lands on its slot.
        let others: Vec<_> = (0..200)
            .map(|_| buffer(&host.device, 256).expect("placed"))
            .collect();
        assert!(
            others.iter().all(|o| at(o) != place),
            "a held buffer's slot is not given out"
        );
        drop(others);
        drop(held);
        // Not held any more: its slot (and the others') come back.
        let mut guard = POOL.lock().unwrap();
        guard.as_mut().unwrap().reclaim();
        drop(guard);
        assert!(
            census().1 < 200 * SLOT,
            "the dropped buffers' slots are free again"
        );
    }

    #[test]
    fn room_prefers_fullest_block_and_trim_empty_remaps_live_blocks() {
        let Some(host) = crate::host::host() else {
            return;
        };
        let mut pool = Pool::default();
        let make_heap = || {
            let desc = D3D12_HEAP_DESC {
                SizeInBytes: BLOCK,
                Properties: D3D12_HEAP_PROPERTIES {
                    Type: D3D12_HEAP_TYPE_DEFAULT,
                    ..Default::default()
                },
                Alignment: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT as u64,
                Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
            };
            let mut heap: Option<ID3D12Heap> = None;
            unsafe { host.device.CreateHeap(&desc, &mut heap) }.unwrap();
            heap.unwrap()
        };
        // Block 0: empty; Block 1: 1 slot used; Block 2: 3 slots used; Block 3: empty.
        pool.blocks.push(Block { heap: make_heap(), used: 0 });
        pool.blocks.push(Block { heap: make_heap(), used: 0b1 });
        pool.blocks.push(Block { heap: make_heap(), used: 0b111 });
        pool.blocks.push(Block { heap: make_heap(), used: 0 });
        // Fullest fitting block is block 2 (3 slots used), next free slot 3.
        assert_eq!(pool.room(1), Some((2, 3)));
        // Place a real live resource in block 2 so we can verify live index remapping.
        let bdesc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: SLOT,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut buf: Option<ID3D12Resource> = None;
        unsafe {
            host.device
                .CreatePlacedResource(
                    &pool.blocks[2].heap,
                    0,
                    &bdesc,
                    D3D12_RESOURCE_STATE_COMMON,
                    None,
                    &mut buf,
                )
                .unwrap();
        }
        let buf = buf.unwrap();
        let key = buf.as_raw() as usize;
        // Hold an external clone so reclaim() keeps it live during trim_empty.
        pool.live.insert(key, (buf.clone(), 2, 0, 1));
        let dropped = pool.trim_empty(1);
        assert_eq!(dropped.len(), 1, "one of two empty blocks should be dropped");
        assert_eq!(pool.blocks.len(), 3);
        // Block 0 stayed (first empty kept), block 1 stayed, block 2 stayed at index 2, block 3 dropped.
        assert_eq!(pool.live[&key].1, 2);
        // Trimming to keep_empty=0 drops block 0 and shifts block 2 -> index 1.
        let dropped2 = pool.trim_empty(0);
        assert_eq!(dropped2.len(), 1);
        assert_eq!(pool.blocks.len(), 2);
        assert_eq!(pool.live[&key].1, 1);
        drop(buf);
    }
}


#[cfg(test)]
mod room_profile_tests {
	use super::*;
	use std::hint::black_box;
	use std::time::Instant;

	// test-only baseline of the real pool selection with real D3D12 heaps
	#[test]
	#[ignore = "physical pool room selection profiling"]
	fn room_selection_physical_profile() {
		let host = crate::host::host().expect("real D3D12 host required");
		let make_heap = || {
			let desc = D3D12_HEAP_DESC {
				SizeInBytes: BLOCK,
				Properties: D3D12_HEAP_PROPERTIES {
					Type: D3D12_HEAP_TYPE_DEFAULT,
					..Default::default()
				},
				Alignment: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT as u64,
				Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
			};
			let mut heap: Option<ID3D12Heap> = None;
			unsafe { host.device.CreateHeap(&desc, &mut heap) }.expect("real 4MiB heap");
			heap.expect("heap")
		};
		for blocks in [1usize, 2, 4, 8, 16, 32] {
			let mut pool = Pool::default();
			for _ in 0..blocks {
				pool.blocks.push(Block { heap: make_heap(), used: 0 });
			}
			for (scenario, used_bits) in [
				("empty", 0u64),
				("fragmented", 0xaaaa_aaaa_aaaa_aaaau64),
				("dense_one", u64::MAX ^ (1u64 << 63)),
				("full", u64::MAX),
			] {
				for (i, block) in pool.blocks.iter_mut().enumerate() {
					block.used = used_bits.rotate_left(((i * 3) & 63) as u32);
				}
				for slots in 1..=4u32 {
					let mut expected: Option<(u32, usize, u32)> = None;
					for (i, block) in pool.blocks.iter().enumerate() {
						if let Some(first) = (0..=SLOTS - slots)
							.find(|&first| block.used & mask(first, slots) == 0)
						{
							let filled = block.used.count_ones();
							if expected.is_none_or(|(most, _, _)| filled >= most) {
								expected = Some((filled, i, first));
							}
						}
					}
					assert_eq!(
						pool.room(slots),
						expected.map(|(_, i, first)| (i, first)),
						"scenario={scenario} blocks={blocks} slots={slots}"
					);
					const ROUNDS: usize = 4096;
					let mut elapsed = 0u128;
					for _ in 0..4 {
						let start = Instant::now();
						for _ in 0..ROUNDS {
							black_box(pool.room(black_box(slots)));
						}
						elapsed += start.elapsed().as_nanos();
					}
					println!(
						"CARD_ROOM_PROFILE scenario={scenario} blocks={blocks} slots={slots} calls={} ns_per_call={} exact=1",
						4 * ROUNDS,
						elapsed / (4 * ROUNDS) as u128
					);
				}
			}
		}
	}
}

#[cfg(all(test, feature = "diagnostics"))]
mod allocation_burst_tests {
    use super::*;
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::{Duration, Instant};

    fn live_exact(held: &[ID3D12Resource]) {
        let guard = POOL.lock().unwrap();
        let pool = guard.as_ref().unwrap();
        let mut occupied = vec![0u64; pool.blocks.len()];
        for (_, block, first, n) in pool.live.values() {
            assert!(*block < occupied.len() && *n >= 1 && *first + *n <= SLOTS);
            let bits = mask(*first, *n);
            assert_eq!(occupied[*block] & bits, 0, "overlapping pool slots");
            occupied[*block] |= bits;
        }
        for (block, used) in pool.blocks.iter().zip(occupied) {
            assert_eq!(block.used, used);
        }
        for buffer in held {
            assert!(pool.live.contains_key(&(buffer.as_raw() as usize)));
        }
        let mut ranges: Vec<_> = held.iter().map(|b| unsafe {
            let at = b.GetGPUVirtualAddress();
            assert_ne!(at, 0);
            (at, at + b.GetDesc().Width)
        }).collect();
        ranges.sort_unstable();
        assert!(ranges.windows(2).all(|p| p[0].1 <= p[1].0), "overlapping live GPU addresses");
    }

    fn reclaim() {
        POOL.lock().unwrap().as_mut().unwrap().reclaim();
    }

    #[test]
    #[ignore = "physical D3D12 allocation activation census"]
    fn dev8_actual_allocation_bursts() {
        assert!(census_enabled() && on());
        let host = crate::host::host().expect("D3D12 host");
        let device = &host.device;
        let c = pool_census();
        let mut total = 0u64;
        let screen = std::env::var("VICTORY_DEV8_SCREEN").as_deref() == Ok("1");
        let shapes: &[(usize, usize)] = if screen { &[(128, 16)] } else { &[(128, 16), (512, 64), (2048, 256)] };
        for &(resident, burst) in shapes {
            let mut held: Vec<_> = (0..resident).map(|_| buffer(device, SLOT).expect("resident buffer")).collect();
            // fragment live heaps while retaining genuine D3D12 resources
            let mut index = 0usize;
            held.retain(|_| { index += 1; index % 4 != 0 });
            reclaim();
            live_exact(&held);
            std::thread::sleep(Duration::from_millis(20));
            for _ in 0..4 {
                line(1.0);
                let before = c.calls.load(Relaxed);
                let room_before = c.room_total_ns.load(Relaxed);
                let begin = Instant::now();
                let mut new = Vec::with_capacity(burst);
                for i in 0..burst {
                    let slots = if i % 4 == 0 { 1 + (i / 4 % 4) as u64 } else { 1 };
                    new.push(buffer(device, slots * SLOT).expect("placed burst buffer"));
                }
                let elapsed = begin.elapsed();
                let room_ns = c.room_total_ns.load(Relaxed) - room_before;
                assert_eq!(c.calls.load(Relaxed) - before, burst as u64);
                assert!(room_ns > 0);
                held.extend(new);
                live_exact(&held);
                held.truncate(held.len() - burst);
                reclaim();
                live_exact(&held);
                let counts: [u64; 4] = std::array::from_fn(|n| c.room_calls[n].load(Relaxed));
                let p95: [u64; 4] = std::array::from_fn(|n| percentile_upper_ns(&std::array::from_fn(|i| c.room_ns_by_n[n][i].load(Relaxed)), 95));
                let p99: [u64; 4] = std::array::from_fn(|n| percentile_upper_ns(&std::array::from_fn(|i| c.room_ns_by_n[n][i].load(Relaxed)), 99));
                let lock_wait: [u64; 32] = std::array::from_fn(|i| c.wait_ns[i].load(Relaxed));
                let lock_hold: [u64; 32] = std::array::from_fn(|i| c.hold_ns[i].load(Relaxed));
                println!("DEV8_ACTUAL_BURST resident={} burst={} elapsed_ns={} room_ns={} peak_16ms={} max_blocks={} room_calls={:?} p95={:?} p99={:?} wait95={} wait99={} hold95={} hold99={} exact=1",
                    resident, burst, elapsed.as_nanos(), room_ns, c.peak_16ms.load(Relaxed), c.max_blocks.load(Relaxed), counts, p95, p99,
                    percentile_upper_ns(&lock_wait, 95), percentile_upper_ns(&lock_wait, 99), percentile_upper_ns(&lock_hold, 95), percentile_upper_ns(&lock_hold, 99));
                total += burst as u64;
                std::thread::sleep(Duration::from_millis(20));
            }
            drop(held);
            reclaim();
            assert_eq!(census().1, 0);
        }
        assert_eq!(total, if screen { 64 } else { 1344 });
        println!("DEV8_ACTUAL_BURST_PASS allocations={total}");
    }
}
