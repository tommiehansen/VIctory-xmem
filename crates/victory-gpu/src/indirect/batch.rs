//! Clamps of many executions in one pass: the arguments of every indirect
//! execution between two points where they may change are bounded together,
//! at the first of them.
//!
//! An execution that asks for a record already in the table (the title's
//! tile classes) reads the same clamped one.
//!
//! What the records charge the list's budget is as for records clamped
//! alone, times the executions that read them.

use windows::Win32::Graphics::Direct3D12::*;

use super::{Around, Clamp, uav_barrier};
mod compact;
use compact::CompactRun;
use crate::host::transition;

/// The jobs of one pass.
pub(crate) const JOBS: u32 = 256;
const _: () = assert!(JOBS == 1 << 8);
/// The bytes of its table in upload memory: the count, then the jobs.
pub(crate) const TABLE: u64 = 16 + 16 * JOBS as u64;
/// The bytes of a clamped record's place in the scratch buffer.
pub(crate) const SLOT: u32 = 32;
/// Native packet coalescing is only admitted for the larger profitable runs.
pub(crate) const NATIVE_MIN: u32 = 24;
/// The source buffers a pass can read.
pub(crate) const SOURCES: usize = 4;
/// The most executions charged by one job: the most a record costs (2^26)
/// as often still fits 32 bits.
pub(crate) const TIMES: u32 = 31;

pub(crate) const SOURCE: &str = r#"
#if COMPACT_SOURCE_ROOT
#define RS "SRV(t0), SRV(t4), UAV(u0), UAV(u1)"
#else
#define RS "SRV(t0), SRV(t1), SRV(t2), SRV(t3), SRV(t4), UAV(u0), UAV(u1)"
#endif
ByteAddressBuffer src0 : register(t0);
#if !COMPACT_SOURCE_ROOT
ByteAddressBuffer src1 : register(t1);
ByteAddressBuffer src2 : register(t2);
ByteAddressBuffer src3 : register(t3);
#endif
ByteAddressBuffer jobs : register(t4);
RWByteAddressBuffer dst_args : register(u0);
RWByteAddressBuffer budget : register(u1);
static const uint BUDGET = 1u << 27;
static const uint GROUPS = 1u << 20;
groupshared uint costs[64];
groupshared uint fits[64];
#if CHUNK_PREFIX && PREFIX
groupshared uint chunk_total[8];
groupshared uint chunk_biggest[8];
groupshared uint chunk_before[8];
#endif
#if PREFIX
groupshared uint group_start;
#if DEFER_PREFIX
groupshared uint group_all_fit;
#endif
#endif
groupshared uint largest_asked;
groupshared uint all_asked;
uint load(uint source, uint at) {
#if SINGLE_SOURCE
    return src0.Load(at);
#else
    if (source == 0) return src0.Load(at);
    if (source == 1) return src1.Load(at);
    if (source == 2) return src2.Load(at);
    return src3.Load(at);
#endif
}
#if VECTOR_ARGUMENT_CLAMP
uint4 load_record(uint source, uint at, uint words) {
    // All supported records are 3, 4 or 5 dwords. Never fetch a fourth
    // dword for the 3-dword dispatch or beyond the indexed fifth dword.
    if (source == 0) {
        if (words == 3) return uint4(src0.Load3(at), 0);
        return src0.Load4(at);
    }
    if (source == 1) {
        if (words == 3) return uint4(src1.Load3(at), 0);
        return src1.Load4(at);
    }
    if (source == 2) {
        if (words == 3) return uint4(src2.Load3(at), 0);
        return src2.Load4(at);
    }
    if (words == 3) return uint4(src3.Load3(at), 0);
    return src3.Load4(at);
}
#endif
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID, uint gi : SV_GroupIndex
#if SKIP_EMPTY_GROUPS || SINGLETON_GROUP || CHUNK_PREFIX
    , uint3 group : SV_GroupID
#endif
) {
    uint count = jobs.Load(0);
#if SKIP_EMPTY_GROUPS
    // Uniform across the group; no lane reaches a barrier in an empty group.
    if (group.x * 64u >= count) return;
#endif
    bool active = id.x < count;
    uint4 job = uint4(0, 0, 0, 0);
    uint record[5] = {0, 0, 0, 0, 0};
    uint cost = 0;
    uint asked = 0;
    uint kind = 0;
    uint words = 0;
#if !SINGLETON_GROUP
    if (gi == 0) {
        largest_asked = 0;
        all_asked = 0;
    }
#endif
    // As the clamp of one execution (`super::SOURCE`) bounds them.
    if (active) {
        job = jobs.Load4(16 + id.x * 16);
        kind = (job.x >> 4) & 15;
        words = min((job.x >> 8) & 15, 5);
#if VECTOR_ARGUMENT_CLAMP
        // The small/mixed batch regression was isolated in DR39. Long
        // batches amortize the vector path; preserve the scalar loads below
        // that threshold and retain all original timing gates.
        bool vector_record = words >= 3 && (!VECTOR_LONG_ONLY || count >= 128);
        if (vector_record) {
            uint4 v = load_record(job.x & 3, job.y, words);
            record[0] = v.x; record[1] = v.y; record[2] = v.z; record[3] = v.w;
            if (words == 5) record[4] = load(job.x & 3, job.y + 16);
        } else {
            for (uint w = 0; w < words; w++) record[w] = load(job.x & 3, job.y + w * 4);
        }
#else
        for (uint w = 0; w < words; w++) {
            record[w] = load(job.x & 3, job.y + w * 4);
        }
#endif
        if (kind <= 1) {
            if (record[0] >= 1u << 23) {
                record[0] = 0;
                record[1] = 0;
            }
#if SMALL_INSTANCE_CLAMP
            // Valid vertex count is strictly below 2^23, so 0..8 instances
            // cannot exceed 2^26. The original quotient is at least eight.
            [branch] if (record[1] > 8u)
                record[1] = min(record[1], (1u << 26) / max(record[0], 1u));
#else
            record[1] = min(record[1], (1u << 26) / max(record[0], 1u));
#endif
            cost = record[0] * record[1];
        } else if (kind == 2) {
            uint3 g = uint3(record[0], record[1], record[2]);
            g = min(g, uint3(g.x <= WIDEST ? WIDEST : 65535u, 65535u, 65535u));
            if ((g.y != 0 && g.x > GROUPS / g.y) || (g.z != 0 && g.x * g.y > GROUPS / g.z)) {
                g = uint3(0, 0, 0);
            }
            cost = g.x * g.y * g.z * 64u;
            record[0] = g.x;
            record[1] = g.y;
            record[2] = g.z;
        } else {
            if (record[0] > 65535u) {
                record[0] = 0;
                record[1] = 0;
                record[2] = 0;
            }
            asked = record[0];
            // The counts after the first mean nothing (`super::one_dim`).
            bool one = ONE_DIM && record[0] > 0;
            record[1] = one ? 1u : min(record[1], 1u);
            record[2] = one ? 1u : min(record[2], 1u);
            cost = record[0] * record[1] * record[2] * 128u;
        }
        cost *= job.x >> 16;
    }
#if SINGLETON_GROUP && PREFIX
    // One active job in this group: no shared prefix, no group atomics
    // and no group synchronization. Reserve exactly the original saturated
    // prefix, including all five budget counters, before writing the record.
    // The branch is group-uniform; inactive lanes perform no work here.
    uint group_first = group.x * 64u;
    [branch] if (count > group_first && count - group_first == 1u) {
        // Only lane zero runs the singleton; no group-sync instruction
        // is reachable from this branch.
        if (gi == 0) {
        uint before = 0;
        uint total = min(BUDGET + 1u, cost);
        if (total > 0) {
            budget.InterlockedOr(0, 0, before);
            [allow_uav_condition]
            while (before < BUDGET) {
                uint prev;
                budget.InterlockedCompareExchange(0, before, min(BUDGET, before + total), prev);
                if (prev == before) break;
                before = prev;
            }
        }
        uint told;
        if (cost >= (1u << 22)) budget.InterlockedMax(16, cost, told);
        if (kind > 2 && asked > 0) {
            budget.InterlockedMax(4, asked, told);
            budget.InterlockedAdd(8, min(asked, 1u << 24), told);
        }
        if (cost > 0 && total > BUDGET - before) {
            budget.InterlockedAdd(12, 1, told);
            record[0] = 0;
            record[1] = 0;
            if (kind > 1) record[2] = 0;
        }
        for (uint s = 0; s < words; s++) dst_args.Store(job.z + s * 4, record[s]);
        }
    } else {
#endif
#if SINGLETON_GROUP
    if (gi == 0) {
        largest_asked = 0;
        all_asked = 0;
    }
#endif
    costs[gi] = cost;
    GroupMemoryBarrierWithGroupSync();
    if (active && kind > 2) {
        uint was;
        InterlockedMax(largest_asked, asked, was);
        InterlockedAdd(all_asked, min(asked, 1u << 24), was);
    }
#if CHUNK_PREFIX && PREFIX
    uint first = group.x * 64u;
#else
    uint first = id.x - gi;
#endif
    uint n = count > first ? min(64u, count - first) : 0u;
#if CHUNK_PREFIX && PREFIX
    // Short tails retain the original one-leader path without an added
    // synchronization. Both the count and GroupID are group-uniform.
    bool parallel_prefix = n >= 8u;
    uint chunks = (n + 7u) / 8u;
    [branch] if (parallel_prefix) {
    // Eight independent eight-job prefixes. Saturating addition is
    // associative for nonnegative costs. Every sum is bounded by BUDGET+1,
    // and a single raw cost is <= 2^26 * 31, so no uint overflow.
    if (gi < chunks) {
        uint total = 0u;
        uint biggest = 0u;
        uint begin = gi * 8u;
        [unroll] for (uint j = 0u; j < 8u; ++j) {
            uint at = begin + j;
            uint c = costs[at];
            total = min(BUDGET + 1u, total + c);
            biggest = max(biggest, c);
            fits[at] = total;
        }
        chunk_total[gi] = total;
        chunk_biggest[gi] = biggest;
    }
    GroupMemoryBarrierWithGroupSync();
    }
#endif
    if (gi == 0 && n > 0) {
#if PREFIX
        uint total = 0;
        uint biggest = 0;
#if CHUNK_PREFIX
        [branch] if (parallel_prefix) {
            total = chunk_total[0];
            biggest = chunk_biggest[0];
            for (uint j = 1u; j < chunks; ++j) {
                chunk_before[j] = total;
                total = min(BUDGET + 1u, total + chunk_total[j]);
                biggest = max(biggest, chunk_biggest[j]);
            }
        } else {
#endif
        for (uint j = 0; j < n; j++) {
            uint c = costs[j];
            biggest = max(biggest, c);
            total = min(BUDGET + 1u, total + c);
#if !DEFER_PREFIX
            fits[j] = total;
#endif
        }
#if CHUNK_PREFIX
        }
#endif
        uint before = 0;
        if (total > 0) {
            budget.InterlockedOr(0, 0, before);
            [allow_uav_condition]
            while (before < BUDGET) {
                uint prev;
                budget.InterlockedCompareExchange(0, before, min(BUDGET, before + total), prev);
                if (prev == before) break;
                before = prev;
            }
        }
        group_start = before;
#if AGGREGATE_REFUSALS
        // Every job costs at most 2^26 * TIMES (31). The saturated
        // prefix is monotonic and its addition cannot overflow uint32.
        // On exhaustion count only the refused suffix; one global
        // atomic replaces an atomic from every refused lane.
        if (total > BUDGET - before) {
            uint refused = 0;
            uint remaining = BUDGET - before;
            for (uint k = n; k > 0; --k) {
                if (fits[k - 1] <= remaining) break;
                refused += costs[k - 1] > 0 ? 1u : 0u;
            }
            if (refused > 0) {
                uint told;
                budget.InterlockedAdd(12, refused, told);
            }
        }
#endif
#if DEFER_PREFIX
        // No per-record prefix stores when the reservation covers every job.
        // On exhaustion, rebuild the identical saturated prefix.
        group_all_fit = total <= BUDGET - before ? 1u : 0u;
        if (group_all_fit == 0) {
            uint prefix = 0;
            for (uint j = 0; j < n; j++) {
                prefix = min(BUDGET + 1u, prefix + costs[j]);
                fits[j] = prefix;
            }
        }
#endif
        if (biggest >= (1u << 22)) {
            uint told;
            budget.InterlockedMax(16, biggest, told);
        }
#else
        uint before;
        budget.InterlockedOr(0, 0, before);
        [allow_uav_condition]
        while (before < BUDGET) {
            uint next = before;
            for (uint j = 0; j < n; j++) {
                uint c = costs[j];
                if (c > 0 && next < BUDGET) {
                    next = (BUDGET - next < c) ? (REST ? BUDGET : next) : (next + c);
                }
            }
            if (next == before) break;
            uint prev;
            budget.InterlockedCompareExchange(0, before, next, prev);
            if (prev == before) break;
            before = prev;
        }
        uint at = before;
        uint refused = 0;
        uint biggest = 0;
        for (uint k = 0; k < n; k++) {
            uint c = costs[k];
            uint fit = 1;
            if (c > 0) {
                fit = (at < BUDGET && BUDGET - at >= c) ? 1u : 0u;
                at = (at >= BUDGET || BUDGET - at < c) ? (REST ? BUDGET : at) : (at + c);
                refused += 1 - fit;
                biggest = max(biggest, c);
            }
            fits[k] = fit;
        }
        // Diagnostics: the records that run empty for want of budget, and
        // the largest cost there was (small ones are not told).
        uint told;
        if (refused > 0) {
            budget.InterlockedAdd(12, refused, told);
        }
        if (biggest >= (1u << 22)) {
            budget.InterlockedMax(16, biggest, told);
        }
#endif
    }
    GroupMemoryBarrierWithGroupSync();
    if (gi == 0 && n > 0 && all_asked > 0) {
        uint was;
        budget.InterlockedMax(4, largest_asked, was);
        budget.InterlockedAdd(8, all_asked, was);
    }
    if (!active) {
        return;
    }
#if PREFIX
#if DEFER_PREFIX
    bool refused = false;
    [branch] if (group_all_fit == 0)
        refused = cost > 0 && fits[gi] > BUDGET - group_start;
    if (refused) {
#else
#if CHUNK_PREFIX
    uint prefix = fits[gi];
    [branch] if (parallel_prefix && gi >= 8u) prefix = min(BUDGET + 1u, chunk_before[gi / 8u] + prefix);
    if (cost > 0 && prefix > BUDGET - group_start) {
#else
    if (cost > 0 && fits[gi] > BUDGET - group_start) {
#endif
#endif
#if !AGGREGATE_REFUSALS
        uint told;
        budget.InterlockedAdd(12, 1, told);
#endif
#else
    if (fits[gi] == 0) {
#endif
        record[0] = 0;
        record[1] = 0;
        if (kind > 1) {
            record[2] = 0;
        }
    }
#if VECTOR_ARGUMENT_CLAMP
    bool vector_store = !VECTOR_LONG_ONLY || count >= 128;
    if (vector_store && words == 3) {
        dst_args.Store3(job.z, uint3(record[0],record[1],record[2]));
    } else if (vector_store && words >= 4) {
        dst_args.Store4(job.z, uint4(record[0],record[1],record[2],record[3]));
        if (words == 5) dst_args.Store(job.z+16, record[4]);
    } else {
        for (uint s = 0; s < words; s++) dst_args.Store(job.z + s * 4, record[s]);
    }
#else
    for (uint s = 0; s < words; s++) {
        dst_args.Store(job.z + s * 4, record[s]);
    }
#endif
#if SINGLETON_GROUP && PREFIX
    }
#endif
}
"#;

/// The words of a record of `kind` (PC argument numbering).
pub(crate) fn words(kind: u32) -> Option<u32> {
    super::min_stride(kind).map(|bytes| bytes / 4)
}

/// A job's first word.
pub(crate) fn job(source: u32, kind: u32, times: u32) -> u32 {
    source | (kind << 4) | (words(kind).unwrap_or(0) << 8) | (times << 16)
}

/// The jobs of a pass as the CPU fills them ([`SOURCE`]), and where it
/// keeps which record is where.
#[derive(Default)]
pub(crate) struct Table {
    /// The table in upload memory ([`TABLE`] bytes).
    at: usize,
    #[cfg(feature = "diagnostics")]
    sized: bool,
    #[cfg(feature = "diagnostics")]
    meshes: u32,
    /// The place of the first clamped record in the scratch buffer.
    base: u32,
    /// The host copies it can read, by number ([`crate::shadow::Shadow::id`];
    /// 0: none).
    sources: [u64; SOURCES],
    /// How many executions each job is charged for so far.
    times: Vec<u32>,
    /// The job index (low 8 bits) and its backward offset from the reserved SLOT.
    /// Keep the offset in CPU metadata, never read write-combined upload memory.
    known: std::collections::HashMap<(u32, u32, u32), u32>,
    compact: Option<CompactRun>,
    compact_enabled: bool,
    pub(crate) single_lookup: bool,
}

#[cfg(test)]
thread_local! {
    pub(crate) static DR41_SINGLE_LOOKUP: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn single_lookup_enabled()->bool{
    #[cfg(test)]
    if let Some(on)=DR41_SINGLE_LOOKUP.get(){return on;}
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||std::env::var_os("VICTORY_CLAMP_SINGLE_LOOKUP").is_some_and(|v|v=="1"))
}

impl Table {
    /// A table at `at`, with no job yet.
    ///
    /// # Safety
    /// `at` is [`TABLE`] bytes of mapped upload memory, 4-byte aligned, that
    /// live until the list that reads them is recorded and is not run
    /// before.
    pub(crate) unsafe fn new(at: *mut u8, base: u32, sources: [u64; SOURCES]) -> Table {
        // SAFETY: the caller's.
        unsafe {
            let header = at.cast::<u32>();
            for (i, v) in [0, 0, 1, 1].into_iter().enumerate() {
                header.add(i).write_volatile(v);
            }
        }
        let mut table = Table::default();
        table.at = at as usize;
        table.base = base;
        table.sources = sources;
        static COMPACT:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        table.compact_enabled=*COMPACT.get_or_init(||std::env::var_os("VICTORY_CLAMP_COMPACT_RUN").is_some_and(|v|v=="1"));
        table
    }

    /// Preflight a run without touching the table or its budget. Only new,
    /// consecutive reserved slots can be packed for one tight-stride signature.
    pub(crate) fn run_place(&self, id: u64, offset: u64, kind: u32, stride: u32, count: u32) -> Option<u64> {
        if !(8..=32).contains(&count) || kind > 1 || stride != words(kind)? * 4
            || self.times.len() + count as usize > JOBS as usize {
            return None;
        }
        let source = self.sources.iter().position(|&s| s == id && s != 0)? as u32;
        let offset = u32::try_from(offset).ok().filter(|o| o.is_multiple_of(4))?;
        offset.checked_add(stride.checked_mul(count)?)?;
        if self.compact.is_some_and(|r|r.overlaps(source,offset,kind,stride,count)){return None;}
        // For a sparse table inspect the occupied keys once, not every
        // proposed slot. Large tables keep the bounded per-record probes.
        if self.known.capacity() <= count as usize {
            let end = offset + stride * count;
            if self.known.keys().any(|&(s, at, k)|
                s == source && k == kind && at >= offset && at < end
                    && (at - offset).is_multiple_of(stride))
            {
                return None;
            }
        } else {
            for i in 0..count {
                if self.known.contains_key(&(source, offset + i * stride, kind)) {
                    return None;
                }
            }
        }
        Some(u64::from(self.base + self.times.len() as u32 * SLOT))
    }

    /// Append the original jobs with tightly packed destination offsets.
    /// Reserved SLOT capacity, job order, budget and repeat accounting remain.
    #[cfg(test)]
    pub(crate) fn place_run(&mut self, id: u64, offset: u64, kind: u32, stride: u32, count: u32) -> Option<u64> {
        self.place_run_if(id, offset, kind, stride, count, true, || Some(())).map(|(at, ())| at)
    }

    /// Reject bad table ranges before the caller performs resource lookup.
    /// The callback cannot mutate this table; rejection never publishes a job.
    pub(crate) fn place_run_if<T>(&mut self, id: u64, offset: u64, kind: u32, stride: u32,
        count: u32, packed: bool, admit: impl FnOnce() -> Option<T>) -> Option<(u64, T)> {
        let first = self.run_place(id, offset, kind, stride, count)?;
        let source = self.sources.iter().position(|&s| s == id)? as u32;
        let offset = u32::try_from(offset).ok()?;
        let accepted = admit()?;
        let initial = self.times.len() as u32;
        let pitch = if packed { stride } else { SLOT };
        self.times.reserve(count as usize);
        // One immutable arithmetic run replaces 8–32 hash insertions.
        // Subsequent runs use the original map; saturated repeats override it.
        let compact=packed && self.compact_enabled && self.compact.is_none();
        if compact {
            self.compact=Some(CompactRun{source,offset,kind,stride,count,first:initial});
        }else{
            self.known.reserve(count as usize);
        }
        let table = self.at as *mut u32;
        // Preflight excludes repeated keys, overflow and insufficient space.
        // Publish the same jobs, but publish the header once for the whole run.
        for i in 0..count {
            let index = initial + i;
            let source_at = offset + i * stride;
            self.times.push(1);
            // JOBS is 256; the packed offset delta is at most 31 * SLOT.
            let delta = i * (SLOT - pitch);
            if !compact {self.known.insert((source, source_at, kind), index | (delta << 8));}
            // SAFETY: preflight checked the complete table extent. The list
            // cannot be submitted until recording and table publication end.
            unsafe {
                let to = table.add(4 + 4 * index as usize);
                to.write_volatile(job(source, kind, 1));
                to.add(1).write_volatile(source_at);
                to.add(2).write_volatile(self.base + initial * SLOT + i * pitch);
                to.add(3).write_volatile(0);
            }
        }
        let end = initial + count;
        unsafe {
            table.add(1).write_volatile(end.div_ceil(64));
            table.write_volatile(end);
        }
        Some((first, accepted))
    }

    /// The place in the scratch buffer of the record of `kind` at `offset`
    /// of the host copy `id`, once the pass has run: a job of it is added if
    /// there is none. `None` if the pass cannot read that copy or has no
    /// room for another job.
    pub(crate) fn place(&mut self, id: u64, offset: u64, kind: u32) -> Option<u64> {
        let source = self.sources.iter().position(|&s| s == id)? as u32;
        let offset = u32::try_from(offset).ok().filter(|o| o.is_multiple_of(4))?;
        offset.checked_add(words(kind)? * 4)?;
        let key = (source, offset, kind);
        if let Some(entry)=self.compact.and_then(|r|r.entry(key))
            && !self.known.contains_key(&key)
            && self.times[(entry&255) as usize]<TIMES
        {
            let i=entry&255;
            self.times[i as usize]+=1;
            // Same repeat word and packed destination as the ordinary map.
            unsafe{(self.at as *mut u32).add(4+4*i as usize).write_volatile(job(source,kind,self.times[i as usize]));}
            return Some(u64::from(self.base+i*SLOT)-u64::from(entry>>8));
        }
        if self.single_lookup {return self.place_entry(key);}
        let table = self.at as *mut u32;
        let place = |i: u32| u64::from(self.base + i * SLOT);
        if let Some(&entry) = self.known.get(&key)
            && self.times[(entry & 255) as usize] < TIMES
        {
            let i = entry & 255;
            self.times[i as usize] += 1;
            // SAFETY: the job's own word of the table ([`Table::new`]).
            unsafe {
                table.add(4 + 4 * i as usize).write_volatile(job(
                    source,
                    kind,
                    self.times[i as usize],
                ))
            };
            #[cfg(feature = "diagnostics")]
            {
                self.meshes += u32::from(kind == 10);
            }
            // The CPU-owned metadata also gives the real packed offset.
            return Some(place(i) - u64::from(entry >> 8));
        }
        let i = self.times.len() as u32;
        if i == JOBS {
            return None;
        }
        self.known.insert(key, i);
        self.publish_single(source,offset,kind,i)
    }

    fn place_entry(&mut self,key:(u32,u32,u32))->Option<u64>{
        use std::collections::hash_map::Entry;
        let (source,offset,kind)=key;
        let next=self.times.len() as u32;
        // A single hash/probe also handles the saturated-repeat replacement.
        match self.known.entry(key){
            Entry::Occupied(mut entry)=>{
                let old=*entry.get();
                let i=old&255;
                if self.times[i as usize]<TIMES {
                    self.times[i as usize]+=1;
                    unsafe{(self.at as *mut u32).add(4+4*i as usize).write_volatile(job(source,kind,self.times[i as usize]));}
                    #[cfg(feature="diagnostics")]
                    {self.meshes+=u32::from(kind==10);}
                    return Some(u64::from(self.base+i*SLOT)-u64::from(old>>8));
                }
                if next==JOBS{return None;}
                *entry.get_mut()=next;
            }
            Entry::Vacant(entry)=>{
                if next==JOBS{return None;}
                entry.insert(next);
            }
        }
        self.publish_single(source,offset,kind,next)
    }

    fn publish_single(&mut self,source:u32,offset:u32,kind:u32,i:u32)->Option<u64>{
        let table=self.at as *mut u32;
        self.times.push(1);
        // SAFETY: inside the table: fewer than [`JOBS`] jobs before it.
        unsafe {
            let to = table.add(4 + 4 * i as usize);
            to.write_volatile(job(source, kind, 1));
            to.add(1).write_volatile(offset);
            to.add(2).write_volatile(self.base + i * SLOT);
            to.add(3).write_volatile(0);
            if i.is_multiple_of(64) {
                table.add(1).write_volatile(i / 64 + 1);
            }
            table.write_volatile(i + 1);
        }
        #[cfg(feature = "diagnostics")]
        {
            self.meshes += u32::from(kind == 10);
        }
        Some(u64::from(self.base+i*SLOT))
    }
}

/// Execute a preflighted contiguous run of the existing clamp's slots.
/// The caller retains the original scratch and signature through the fence.
pub(crate) unsafe fn execute_run(
        list: &ID3D12GraphicsCommandList,
        signature: &ID3D12CommandSignature,
        scratch: &ID3D12Resource,
        offset: u64,
        count: u32,
    ) {
        // SAFETY: the caller proved a live, bound rootless draw signature and
        // contiguous readable slots, and keeps the scratch alive.
        unsafe { list.ExecuteIndirect(signature, count, scratch, offset, None, 0) };
    }

/// Records the pass over the table at `jobs` (a host address) into `dst`,
/// which is in state `before` and left in `INDIRECT_ARGUMENT`: after every
/// earlier shader write (the title's argument passes), before what reads
/// the clamped records.
#[cfg(test)]
pub(super) fn record(
    c: &Clamp,
    l: &ID3D12GraphicsCommandList,
    dst: (&ID3D12Resource, D3D12_RESOURCE_STATES),
    budget: u64,
    sources: [u64; SOURCES],
    jobs: u64,
) {
    record_sized(
        c,
        l,
        dst.0,
        Around::States(dst.1),
        budget,
        sources,
        jobs,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn record_sized(
    c: &Clamp,
    l: &ID3D12GraphicsCommandList,
    dst: &ID3D12Resource,
    around: Around,
    budget: u64,
    sources: [u64; SOURCES],
    jobs: u64,
    dispatch: Option<(&ID3D12CommandSignature, &ID3D12Resource, u64)>,
) {
    // SAFETY: an open list; our root signature and pipeline; live buffers:
    // the sources and the table are read in the common state (promoted).
    unsafe {
        match around {
            Around::States(before) => l.ResourceBarrier(&[
                uav_barrier(),
                transition(dst, before, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
            ]),
            Around::Named(precise, stages) => {
                if stages != 0 {
                    crate::waits::record(precise, &crate::waits::after(stages));
                }
            }
        }
        l.SetComputeRootSignature(&c.root);
        l.SetPipelineState(&c.pso);
        // Compact single-source root signature omits three unused SRVs.
        // The metadata belongs to the immutable PSO, never to a guest job.
        let source_count=c.batch_sources;
        for (i, source) in sources.into_iter().take(source_count).enumerate() {
            l.SetComputeRootShaderResourceView(i as u32, source);
        }
        l.SetComputeRootShaderResourceView(source_count as u32, jobs);
        l.SetComputeRootUnorderedAccessView(source_count as u32 + 1, dst.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(source_count as u32 + 2, budget);
        if let Some((signature, table, offset)) = dispatch {
            l.ExecuteIndirect(signature, 1, table, offset + 4, None::<&ID3D12Resource>, 0);
        } else {
            l.Dispatch(JOBS.div_ceil(64), 1, 1);
        }
        match around {
            Around::States(_) => l.ResourceBarrier(&[transition(
                dst,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT,
            )]),
            Around::Named(precise, _) => crate::waits::record(precise, &crate::waits::CLAMPED),
        }
    }
    #[cfg(feature = "diagnostics")]
    crate::waits::count(match around {
        Around::Named(_, 0) => crate::waits::Count::ClampsAsRecorded,
        _ => crate::waits::Count::ClampsAfterWait,
    });
}

#[cfg(feature = "diagnostics")]
static WORK: [std::sync::atomic::AtomicU64; 3] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 3];

#[cfg(feature = "diagnostics")]
impl Table {
    pub(super) fn count_sized(mut self, sized: bool) -> Self {
        self.sized = sized;
        self
    }
}

#[cfg(feature = "diagnostics")]
impl Drop for Table {
    fn drop(&mut self) {
        if self.sized {
            use std::sync::atomic::Ordering::Relaxed;
            WORK[0].fetch_add(1, Relaxed);
            WORK[1].fetch_add(self.times.len().div_ceil(64) as u64, Relaxed);
            WORK[2].fetch_add(u64::from(self.meshes), Relaxed);
        }
    }
}

#[cfg(feature = "diagnostics")]
pub(crate) fn line(frames: f64) {
    let [batches, groups, meshes] = WORK
        .each_ref()
        .map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / frames);
    if batches > 0.0 {
        let reserve = batches * f64::from(JOBS.div_ceil(64));
        tracing::info!(
            "sized indirect batches per frame: {batches:.1} passes, {groups:.1} of {reserve:.1} GPU groups, {meshes:.1} mesh draws"
        );
    }
}

#[cfg(test)]
mod dr33_tests {
    use super::*;
    #[test]
    fn dr41_single_lookup_table_exact(){
        let mut a=vec![0xfeedfaceu32;TABLE as usize/4];
        let mut b=a.clone();
        let mut old=unsafe{Table::new(a.as_mut_ptr().cast(),4096,[7,9,11,13])};
        let mut new=unsafe{Table::new(b.as_mut_ptr().cast(),4096,[7,9,11,13])};
        new.single_lookup=true;
        let mut checked=0;
        for (id,kind,stride) in [(7u64,0u32,16u32),(9,1,20)]{
            assert_eq!(old.place_run(id,64,kind,stride,24),new.place_run(id,64,kind,stride,24));
            for _ in 0..(TIMES+2){
                for j in 0..24{
                    let at=64+u64::from(j*stride);
                    assert_eq!(old.place(id,at,kind),new.place(id,at,kind));
                    assert_eq!(a,b);checked+=1;
                }
            }
        }
        for j in 0..512u64{
            for (id,kind,at) in [(7,0,8192+j*16),(9,1,8192+j*20),(11,2,8192+j*12),(13,10,8192+j*12),(99,0,0),(7,0,3),(7,0,u64::from(u32::MAX)-3)]{
                assert_eq!(old.place(id,at,kind),new.place(id,at,kind));
                assert_eq!(a,b);checked+=1;
            }
        }
        assert_eq!(old.times,new.times);assert_eq!(old.known,new.known);
        println!("DR41_SINGLE_LOOKUP_EXACT operations={checked} words={}",checked*a.len());
    }
    #[test]
    fn dr53_compact_table_exact(){
        let mut cases=0u64;
        for kind in [0u32,1]{
            let stride=words(kind).unwrap()*4;
            for count in 8..=32{
                for single_lookup in [false,true]{
                    let mut a=vec![0xfeedfaceu32;TABLE as usize/4];
                    let mut b=a.clone();
                    let mut old=unsafe{Table::new(a.as_mut_ptr().cast(),4096,[7,9,0,0])};
                    let mut new=unsafe{Table::new(b.as_mut_ptr().cast(),4096,[7,9,0,0])};
                    old.compact_enabled=false;
                    new.compact_enabled=true;
                    old.single_lookup=single_lookup;
                    new.single_lookup=single_lookup;
                    assert_eq!(old.place(9,0,kind),new.place(9,0,kind));
                    assert_eq!(old.place_run(7,64,kind,stride,count),new.place_run(7,64,kind,stride,count));
                    assert_eq!(a,b);
                    assert_eq!(old.known.len()-new.known.len(),count as usize);
                    assert!(new.compact.is_some());
                    for shift in [0,4,stride,count*stride]{
                        assert_eq!(old.run_place(7,u64::from(64+shift),kind,stride,count),new.run_place(7,u64::from(64+shift),kind,stride,count));
                    }
                    assert_eq!(old.place_run(7,4096,kind,stride,count),new.place_run(7,4096,kind,stride,count));
                    assert_eq!(a,b);
                    for _ in 0..TIMES+2{
                        for i in 0..count{
                            for (id,offset,k) in [(7,64+i*stride,kind),(7,4096+i*stride,kind),(9,64+i*stride,kind),(7,68+i*stride,kind)]{
                                assert_eq!(old.place(id,u64::from(offset),k),new.place(id,u64::from(offset),k));
                                assert_eq!(a,b);
                                assert_eq!(old.times,new.times);
                                cases+=1;
                            }
                        }
                    }
                }
            }
        }
        println!("DR53_COMPACT_TABLE_EXACT operations={cases}");
    }

    #[test]
    fn dr33_run_table_matches_singletons() {
        for kind in [0u32, 1] {
            let stride = words(kind).unwrap()*4;
            for count in [8u32, 9, 16, 24, 31, 32] {
                let mut a = vec![0xfeedfaceu32; TABLE as usize / 4];
                let mut b = a.clone();
                let mut original = unsafe { Table::new(a.as_mut_ptr().cast(), 4096, [7, 9, 0, 0]) };
                let mut run = unsafe { Table::new(b.as_mut_ptr().cast(), 4096, [7, 9, 0, 0]) };
                for table in [&mut original, &mut run] {
                    assert_eq!(table.place(9, 0, kind), Some(4096));
                }
                for i in 0..count {
                    assert_eq!(original.place(7, 64+u64::from(i*stride), kind), Some(4096+u64::from((i+1)*SLOT)));
                }
                assert_eq!(run.place_run(7,64,kind,stride,count),Some(4096+u64::from(SLOT)));
                let mut normalized = b.clone();
                for i in 0..count {
                    let index = i+1;
                    assert_eq!(b[(4+index*4+2) as usize],4096+SLOT+i*stride);
                    normalized[(4+index*4+2) as usize]=4096+index*SLOT;
                }
                assert_eq!(a,normalized,"same jobs, budget order and counters after offset normalization");
                // Repeat every packed entry and the preceding ordinary slot.
                assert_eq!(run.place(9,0,kind),Some(4096));
                assert_eq!(original.place(9,0,kind),Some(4096));
                for i in 0..count {
                    let off=64+u64::from(i*stride);
                    assert_eq!(run.place(7,off,kind),Some(4096+u64::from(SLOT+i*stride)));
                    assert_eq!(original.place(7,off,kind),Some(4096+u64::from((i+1)*SLOT)));
                    assert_eq!(a[(4+(i+1)*4) as usize],b[(4+(i+1)*4) as usize]);
                }

                // Callback refusal and bad table admission are transactional.
                let before=b.clone();
                assert_eq!(run.place_run_if(7,4096,kind,stride,count,true,|| None::<()>),None);
                assert_eq!(b,before);
                assert_eq!(run.place_run_if(7,64,kind,stride,count,true,|| -> Option<()> {
                    panic!("duplicate table key must reject before external admission")
                }),None);
                assert_eq!(b,before);
                // Duplicate keys, partial fit and bad ranges must be rejected transactionally.
                for (id,off,k,s,n) in [
                    (7,64,kind,stride,count),(8,64,kind,stride,count),
                    (7,65,kind,stride,count),(7,u64::from(u32::MAX)-3,kind,stride,count),
                    (7,4096,kind,stride,7),(7,4096,kind,stride,33),
                    (7,4096,kind,stride+4,count),(7,4096,2,12,count)] {
                    assert_eq!(run.place_run(id,off,k,s,n),None);
                    assert_eq!(b,before);
                }
                for i in (count+1)..(JOBS-4) {
                    let off=8192+u64::from(i*stride);
                    assert!(run.place(7,off,kind).is_some());
                }
                let before=b.clone();
                assert_eq!(run.place_run(7,16384,kind,stride,8),None);
                assert_eq!(b,before);
            }
        }
        // A grouped CPU publication with padded slots is byte-identical
        // to the original singleton table, including later reuse.
        for kind in [0u32,1] {
            let stride=words(kind).unwrap()*4;
            for count in [8u32,9,16,24,31,32] {
                let mut a=vec![0xfeedfaceu32;TABLE as usize/4];
                let mut b=a.clone();
                let mut old=unsafe{Table::new(a.as_mut_ptr().cast(),4096,[7,9,0,0])};
                let mut grouped=unsafe{Table::new(b.as_mut_ptr().cast(),4096,[7,9,0,0])};
                for table in [&mut old,&mut grouped] { assert_eq!(table.place(9,0,kind),Some(4096)); }
                for i in 0..count {old.place(7,64+u64::from(i*stride),kind).unwrap();}
                assert_eq!(grouped.place_run_if(7,64,kind,stride,count,false,||Some(())),Some((4096+u64::from(SLOT),())));
                assert_eq!(a,b,"same complete GPU job table");
                for i in 0..count {
                    let off=64+u64::from(i*stride);
                    assert_eq!(old.place(7,off,kind),grouped.place(7,off,kind));
                }
                assert_eq!(a,b,"same repeat budget and destination");
            }
        }
        println!("DR37_PADDED_TABLE_EXACT cases=12");
        println!("DR33_CLAMP_TABLE_EXACT cases=12");
    }
}

#[cfg(test)]
#[test]
fn dr45_sparse_run_preflight_exact() {
    // All comparisons use the existing per-record lookup as the oracle.
    // Include empty/small tables, dense tables, other sources/kinds,
    // boundaries and keys lying between the proposed records.
    let mut cases = 0u32;
    for kind in 0..=1 {
        let stride = words(kind).unwrap() * 4;
        for count in 8..=32u32 {
            for entries in [0u32, 1, 3, 7, 15, 31, 63] {
                for pattern in 0..5u32 {
                    let mut table = Table::default();
                    table.sources = [1, 2, 0, 0];
                    let offset = 256u32;
                    for i in 0..entries {
                        let at = offset - stride + i * stride + if pattern == 1 {4} else {0};
                        let source = if pattern == 2 {1} else {0};
                        let k = if pattern == 3 {1-kind} else {kind};
                        let at = if pattern == 4 {at + count * stride} else {at};
                        table.known.insert((source, at, k), i);
                    }
                    let expected = !(0..count).any(|i| table.known.contains_key(&(0, offset+i*stride, kind)));
                    assert_eq!(table.run_place(1, u64::from(offset), kind, stride, count).is_some(), expected);
                    cases += 1;
                }
            }
        }
    }
    println!("DR45_SPARSE_RUN_EXACT cases={cases}");
}

#[cfg(test)]
#[test]
fn dr49_chunk_prefix_oracle(){
    const LIMIT:u32=(1<<27)+1;
    let sat=|a:u32,b:u32|a.saturating_add(b).min(LIMIT);
    let mut seed=0x5eeda123u32;
    let mut exact=0usize;
    for count in 0..=64usize{
        for _ in 0..256{
            let mut costs=[0u32;64];
            for c in &mut costs[..count]{
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *c=match seed%6{0=>0,1=>1,2=>LIMIT-1,3=>LIMIT,4=>(1<<26)*31,_=>seed&((1<<26)-1)};
            }
            let mut expected=0;
            let mut before=0;
            for part in costs.chunks_exact(8){
                let mut local=0;
                for &c in part{
                    local=sat(local,c);
                    expected=sat(expected,c);
                    assert_eq!(sat(before,local),expected);
                    exact+=1;
                }
                before=sat(before,local);
            }
            assert_eq!(before,expected);
        }
    }
    println!("DR49_CHUNK_PREFIX_ORACLE_EXACT words={exact}");
}
