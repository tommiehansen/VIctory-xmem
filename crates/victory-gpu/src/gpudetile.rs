//! Experimental kernel and byte-exact native tests adapted from ReTerryDavis/ReVIctory#89 (GPL-3.0).
//! Bounded direct-prelude detile for the physically screened 16 MiB RGBA8 layout.
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};
use victory_formats::texture::{Dimension, Layout};
#[cfg(test)]
use victory_formats::texture::Swizzle;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC};
use windows::core::s;
use crate::host::transition;

const MICRO: [[&[u8; 16]; 5]; 3] = [
    [
        b"x0x1x2x3y0y1y2y3",
        b"--x0x1x2y0y1y2x3",
        b"----x0x1y0y1y2x2",
        b"------x0y0y1x1x2",
        b"--------y0y1x0x1",
    ],
    [
        b"x0x1x2y1y0y2x3y3",
        b"--x0x1x2y0y1y2x3",
        b"----x0x1y0y1x2y2",
        b"------x0y0x1x2y1",
        b"--------x0y0x1y1",
    ],
    [
        b"x0x1z0y0z1y1x2z2",
        b"--x0z0y0z1y1x1z2",
        b"----x0y0z0y1x1z1",
        b"------x0z0y0x1z1",
        b"--------z0y0x0z1",
    ],
];

/// Packs the per-axis coordinate-bit-to-byte-offset bit indices (4 bits per
/// coordinate bit, up to 8 X bits, 8 Y bits, 5 Z bits) for `(kind, element_log2, block_log2)`.
fn pack_pattern_bits(kind: usize, element_log2: u32, block_log2: u32) -> [u32; 3] {
    let mut axes: [Vec<u32>; 3] = Default::default();
    let micro = MICRO[kind][element_log2 as usize];
    for bit in 0..8u32 {
        let (axis, index) = (micro[2 * bit as usize], micro[2 * bit as usize + 1]);
        let axis = match axis {
            b'x' => 0,
            b'y' => 1,
            b'z' => 2,
            _ => continue,
        };
        let index = usize::from(index - b'0');
        let to = &mut axes[axis];
        if to.len() <= index {
            to.resize(index + 1, 0);
        }
        to[index] = bit;
    }
    let order: &[usize] = if kind == 2 { &[1, 0, 2] } else { &[1, 0] };
    for (bit, &axis) in (8..block_log2).zip(order.iter().cycle()) {
        axes[axis].push(bit);
    }
    let pack = |bits: &[u32]| -> u32 {
        debug_assert!(bits.len() <= 8);
        let mut out = 0u32;
        for (i, &b) in bits.iter().enumerate() {
            debug_assert!(b < 16);
            out |= (b & 0xF) << (i * 4);
        }
        out
    };
    [pack(&axes[0]), pack(&axes[1]), pack(&axes[2])]
}

/// Returns the cached packed bit-scatter tables `[x_bits, y_bits, z_bits]`
/// for `(kind, element_log2, block_log2)`.
fn cached_pattern_bits(kind: usize, element_log2: u32, block_log2: u32) -> [u32; 3] {
    static TABLES: OnceLock<[[[[u32; 3]; 5]; 3]; 3]> = OnceLock::new();
    let tables = TABLES.get_or_init(|| {
        let mut t = [[[[0u32; 3]; 5]; 3]; 3];
        for (k, by_block) in t.iter_mut().enumerate() {
            for (bi, by_elem) in by_block.iter_mut().enumerate() {
                let b_log2 = 8 + (bi as u32) * 4;
                for (el, slot) in by_elem.iter_mut().enumerate() {
                    *slot = pack_pattern_bits(k, el as u32, b_log2);
                }
            }
        }
        t
    });
    let block_index = ((block_log2 - 8) / 4) as usize;
    tables[kind][block_index][element_log2 as usize]
}

/// Universal `cs_5_1` bit-scatter detile kernel covering all `MICRO[0..2]` x
/// `{1,2,4,8,16}B` x `{256B,4K,64K}` swizzle modes, mip tails, odd/NPOT extents,
/// 2D arrays, 3D thick slabs, and optional zero-fill for unheld mips.
///
/// Strictly ZERO `groupshared` and ZERO `GroupMemoryBarrierWithGroupSync()` so
/// FXC `cs_5_1` compiles deterministically across WARP and RX 6800.
const DETILE_CS_HLSL: &str = r#"
#define RS "RootConstants(num32BitConstants=16, b0), SRV(t0), UAV(u0)"

cbuffer Params : register(b0) {
    uint mip_width;
    uint mip_height;
    uint mip_depth;
    uint dst_base;
    uint dst_row_pitch;
    uint dst_depth_pitch;
    uint src_mip_offset;
    uint src_slice_size;
    uint first_slice;
    uint blocks_per_row;
    uint tail_xy;
    uint x_bits;
    uint y_bits;
    uint z_bits;
    uint shifts;
    uint x_units;
};

ByteAddressBuffer src_tiled : register(t0);
RWByteAddressBuffer dst_linear : register(u0);

uint scatter8(uint coord, uint bits) {
    uint off = 0u;
    off |= ((coord >> 0u) & 1u) << ((bits >>  0u) & 0xFu);
    off |= ((coord >> 1u) & 1u) << ((bits >>  4u) & 0xFu);
    off |= ((coord >> 2u) & 1u) << ((bits >>  8u) & 0xFu);
    off |= ((coord >> 3u) & 1u) << ((bits >> 12u) & 0xFu);
    off |= ((coord >> 4u) & 1u) << ((bits >> 16u) & 0xFu);
    off |= ((coord >> 5u) & 1u) << ((bits >> 20u) & 0xFu);
    off |= ((coord >> 6u) & 1u) << ((bits >> 24u) & 0xFu);
    off |= ((coord >> 7u) & 1u) << ((bits >> 28u) & 0xFu);
    return off;
}

uint scatter5(uint coord, uint bits) {
    uint off = 0u;
    off |= ((coord >> 0u) & 1u) << ((bits >>  0u) & 0xFu);
    off |= ((coord >> 1u) & 1u) << ((bits >>  4u) & 0xFu);
    off |= ((coord >> 2u) & 1u) << ((bits >>  8u) & 0xFu);
    off |= ((coord >> 3u) & 1u) << ((bits >> 12u) & 0xFu);
    off |= ((coord >> 4u) & 1u) << ((bits >> 16u) & 0xFu);
    return off;
}

uint load_byte(uint byte_off) {
    uint w = src_tiled.Load(byte_off & ~3u);
    return (w >> ((byte_off & 3u) * 8u)) & 0xFFu;
}

uint load_u16(uint byte_off) {
    uint w = src_tiled.Load(byte_off & ~3u);
    return (w >> ((byte_off & 3u) * 8u)) & 0xFFFFu;
}

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint xu = id.x;
    uint y = id.y;
    uint z = id.z;
    if (xu >= x_units || y >= mip_height || z >= mip_depth) {
        return;
    }

    uint elem_log2 = (shifts >> 17u) & 0x7u;
    uint zero_fill = (shifts >> 20u) & 1u;

    uint dst_row = dst_base + z * dst_depth_pitch + y * dst_row_pitch;

    if (zero_fill != 0u) {
        if (elem_log2 == 4u) {
            dst_linear.Store4(dst_row + (xu << 4u), uint4(0u, 0u, 0u, 0u));
        } else if (elem_log2 == 3u) {
            dst_linear.Store2(dst_row + (xu << 3u), uint2(0u, 0u));
        } else {
            dst_linear.Store(dst_row + (xu << 2u), 0u);
        }
        return;
    }

    uint bw_log2 = shifts & 0xFu;
    uint bh_log2 = (shifts >> 4u) & 0xFu;
    uint bd_log2 = (shifts >> 8u) & 0xFu;
    uint block_log2 = (shifts >> 12u) & 0x1Fu;

    uint bw_mask = (1u << bw_log2) - 1u;
    uint bh_mask = (1u << bh_log2) - 1u;
    uint bd_mask = (1u << bd_log2) - 1u;

    uint tail_x = tail_xy & 0xFFFFu;
    uint tail_y = tail_xy >> 16u;

    uint z_global = first_slice + z;
    uint s = z_global >> bd_log2;
    uint z_in = z_global & bd_mask;

    uint ty = y + tail_y;
    uint row_block = (ty >> bh_log2) * blocks_per_row;
    uint row_base = s * src_slice_size
                  + src_mip_offset
                  + (row_block << block_log2)
                  + (scatter8(ty & bh_mask, y_bits) | scatter5(z_in, z_bits));

    if (elem_log2 == 4u) {
        uint tx = xu + tail_x;
        uint src_off = row_base + ((tx >> bw_log2) << block_log2) + scatter8(tx & bw_mask, x_bits);
        dst_linear.Store4(dst_row + (xu << 4u), src_tiled.Load4(src_off));
    } else if (elem_log2 == 3u) {
        uint tx = xu + tail_x;
        uint src_off = row_base + ((tx >> bw_log2) << block_log2) + scatter8(tx & bw_mask, x_bits);
        dst_linear.Store2(dst_row + (xu << 3u), src_tiled.Load2(src_off));
    } else if (elem_log2 == 2u) {
        uint tx = xu + tail_x;
        uint src_off = row_base + ((tx >> bw_log2) << block_log2) + scatter8(tx & bw_mask, x_bits);
        dst_linear.Store(dst_row + (xu << 2u), src_tiled.Load(src_off));
    } else if (elem_log2 == 1u) {
        uint x0 = xu << 1u;
        uint tx0 = x0 + tail_x;
        uint off0 = row_base + ((tx0 >> bw_log2) << block_log2) + scatter8(tx0 & bw_mask, x_bits);
        uint v = load_u16(off0);
        uint x1 = x0 + 1u;
        if (x1 < mip_width) {
            uint tx1 = x1 + tail_x;
            uint off1 = row_base + ((tx1 >> bw_log2) << block_log2) + scatter8(tx1 & bw_mask, x_bits);
            v |= load_u16(off1) << 16u;
        }
        dst_linear.Store(dst_row + (xu << 2u), v);
    } else {
        uint x0 = xu << 2u;
        uint v = 0u;
        [unroll]
        for (uint k = 0u; k < 4u; ++k) {
            uint xk = x0 + k;
            if (xk < mip_width) {
                uint txk = xk + tail_x;
                uint offk = row_base + ((txk >> bw_log2) << block_log2) + scatter8(txk & bw_mask, x_bits);
                v |= load_byte(offk) << (k * 8u);
            }
        }
        dst_linear.Store(dst_row + (xu << 2u), v);
    }
}
"#;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct DispatchConsts {
    mip_width: u32,
    mip_height: u32,
    mip_depth: u32,
    dst_base: u32,
    dst_row_pitch: u32,
    dst_depth_pitch: u32,
    src_mip_offset: u32,
    src_slice_size: u32,
    first_slice: u32,
    blocks_per_row: u32,
    tail_xy: u32,
    x_bits: u32,
    y_bits: u32,
    z_bits: u32,
    shifts: u32,
    x_units: u32,
}

impl DispatchConsts {
    fn from_layout(
        layout: &Layout,
        mip: u32,
        slice: u32,
        dst_base: u32,
        dst_row_pitch: u32,
        dst_depth_pitch: u32,
        zero_fill: bool,
    ) -> Option<Self> {
        let m = layout.mips.get(mip as usize)?;
        let block_log2 = match layout.desc.swizzle.0 {
            1 | 2 => 8,
            5 | 6 => 12,
            9 | 10 => 16,
            _ => return None,
        };
        if !matches!(block_log2, 8 | 12 | 16) || !layout.addressable() {
            return None;
        }
        let elem_log2 = layout.desc.element_bytes.trailing_zeros();
        let kind = if layout.thick {
            2
        } else {
            usize::from(matches!(layout.desc.swizzle.0, 2 | 6 | 10))
        };
        let [x_bits, y_bits, z_bits] = cached_pattern_bits(kind, elem_log2, block_log2);
        let [bw, bh, bd] = layout.block;
        let bw_log2 = bw.trailing_zeros();
        let bh_log2 = bh.trailing_zeros();
        let bd_log2 = bd.trailing_zeros();
        let (tail_x, tail_y) = m.tail.map_or((0u32, 0u32), |t| (t.x, t.y));
        let x_units = match elem_log2 {
            0 => m.width.div_ceil(4),
            1 => m.width.div_ceil(2),
            _ => m.width,
        };
        let shifts = (bw_log2 & 0xF)
            | ((bh_log2 & 0xF) << 4)
            | ((bd_log2 & 0xF) << 8)
            | ((block_log2 & 0x1F) << 12)
            | ((elem_log2 & 0x7) << 17)
            | (u32::from(zero_fill) << 20);
        Some(Self {
            mip_width: m.width,
            mip_height: m.height,
            mip_depth: m.depth,
            dst_base,
            dst_row_pitch,
            dst_depth_pitch,
            src_mip_offset: u32::try_from(m.offset).ok()?,
            src_slice_size: u32::try_from(layout.slice_size).ok()?,
            first_slice: slice,
            blocks_per_row: m.pitch >> bw_log2,
            tail_xy: (tail_x & 0xFFFF) | ((tail_y & 0xFFFF) << 16),
            x_bits,
            y_bits,
            z_bits,
            shifts,
            x_units,
        })
    }

    #[inline]
    fn groups(&self) -> (u32, u32, u32) {
        (self.x_units.div_ceil(8), self.mip_height.div_ceil(8), self.mip_depth)
    }
}

struct DetilerPipeline {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}

impl DetilerPipeline {
    fn new(device: &ID3D12Device) -> windows::core::Result<Self> {
        let bytes = crate::host::compile(DETILE_CS_HLSL, s!("main"), s!("cs_5_1"))?;
        // SAFETY: `bytes` is valid FXC `cs_5_1` DXBC with embedded `[RootSignature(RS)]`.
        unsafe {
            let root: ID3D12RootSignature = device.CreateRootSignature(0, &bytes)?;
            let pso: ID3D12PipelineState =
                device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: bytes.as_ptr().cast(),
                        BytecodeLength: bytes.len(),
                    },
                    ..Default::default()
                })?;
            Ok(Self { root, pso })
        }
    }
}

/// The immutable tiled snapshot and a distinct linear UAV for this refresh.
/// Both are kept by the submitting HostList until its last execution.
// Count the aligned committed-buffer requests until all recording and
// staging owners are gone. This is a conservative budget, not measured VRAM.
const STAGING_BUDGET: u64 = 256 << 20;
static STAGING_LIVE: AtomicU64 = AtomicU64::new(0);

struct BudgetLease<'a> {
    counter: &'a AtomicU64,
    bytes: u64,
}

impl<'a> BudgetLease<'a> {
    fn reserve(counter: &'a AtomicU64, bytes: u64, limit: u64) -> Option<Self> {
        counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |used| {
            used.checked_add(bytes).filter(|&next| next <= limit)
        }).ok()?;
        Some(Self { counter, bytes })
    }
}

impl Drop for BudgetLease<'_> {
    fn drop(&mut self) {
        self.counter.fetch_sub(self.bytes, Ordering::AcqRel);
    }
}

fn staging_charge(source: u64, linear: u64) -> Option<u64> {
    let aligned = |n: u64| n.checked_add(65535).map(|v| v & !65535);
    aligned(source)?.checked_add(aligned(linear)?)
}

// The idle pool is part of the existing 256 MiB budget. Only the last
// Prepared owner can return a pair, after all recorded executions retire.
struct Allocation {
    source: ID3D12Resource,
    mapped: usize,
    linear: ID3D12Resource,
    source_bytes: u64,
    linear_bytes: u64,
    budget: BudgetLease<'static>,
}
static IDLE: std::sync::Mutex<Vec<Allocation>> = std::sync::Mutex::new(Vec::new());
static REUSED: AtomicU64 = AtomicU64::new(0);

fn reuse_allocations() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_GPU_DETILE_REUSE").is_some_and(|v| v=="1"))
}

fn take_allocation(source_bytes:u64, linear_bytes:u64) -> Option<Allocation> {
    if reuse_allocations() {
        if let Ok(mut pool)=IDLE.try_lock() {
            if let Some(i)=pool.iter().position(|a|a.source_bytes==source_bytes && a.linear_bytes==linear_bytes) {
                REUSED.fetch_add(1,Ordering::Relaxed);
                return Some(pool.swap_remove(i));
            }
        }
    }
    let charge=staging_charge(source_bytes,linear_bytes)?;
    let budget=BudgetLease::reserve(&STAGING_LIVE,charge,STAGING_BUDGET).or_else(|| {
        // Evict only idle owners on budget pressure; never wait for a live flight.
        if reuse_allocations() {
            let retired=IDLE.try_lock().ok().map(|mut p|std::mem::take(&mut *p));
            drop(retired);
        }
        BudgetLease::reserve(&STAGING_LIVE,charge,STAGING_BUDGET)
    })?;
    let host=crate::host::host()?;
    let (source,ptr)=host.upload_buffer(source_bytes)?;
    let linear=host.uav_buffer(linear_bytes)?;
    Some(Allocation{source,mapped:ptr as usize,linear,source_bytes,linear_bytes,budget})
}

pub(crate) struct Prepared {
    allocation: Option<Allocation>,
    constants: DispatchConsts,
    pipeline: &'static DetilerPipeline,
}

const IDLE_LIMIT: u64 = 32 << 20;
const IDLE_PAIRS: usize = 2;

fn return_allocation(a: Allocation) {
    if reuse_allocations() && let Ok(mut pool)=IDLE.try_lock() {
        let retained:u64=pool.iter().map(|a|a.budget.bytes).sum();
        if pool.len()<IDLE_PAIRS && retained.saturating_add(a.budget.bytes)<=IDLE_LIMIT {
            pool.push(a);
        }
    }
}

impl Drop for Prepared {
    fn drop(&mut self) {
        if let Some(a)=self.allocation.take() {
            return_allocation(a);
        }
    }
}

pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_GPU_DETILE").is_some_and(|v| v == "1"))
}

/// Cache the device decision; software fallback must not allocate a pipeline or snapshot.
pub(crate) fn production_enabled() -> bool {
    if !enabled() { return false; }
    static PHYSICAL: OnceLock<bool> = OnceLock::new();
    *PHYSICAL.get_or_init(|| crate::host::host().is_some_and(|h| u32::from_le_bytes(h.adapter_id()[..4].try_into().unwrap()) == 0x1002))
}

/// Historical allocation and dispatch guard; production is further restricted to one measured layout.
/// Bound extra tiled upload, padding and dispatch count relative to useful bytes.
fn profitable_shape(payload: u64, tiled: u64, linear: u64, groups: u64) -> bool {
    payload >= 2 * 1024 * 1024
        && tiled >= payload && linear >= payload
        && tiled <= payload + payload / 8
        && linear <= payload + payload / 8
        && tiled.saturating_add(linear) <= 64 * 1024 * 1024
        && groups > 0 && groups <= payload / 256
}

fn plan(layout: &Layout, tiled_len: usize, fp: D3D12_PLACED_SUBRESOURCE_FOOTPRINT, rows: u32) -> Option<(DispatchConsts, u64)> {
    let d = layout.desc;
    let m = layout.mips.first()?;
    // First production stage: no array, tail, XOR, MSAA, depth or partial mip.
    // The full layout must be available; the CPU path owns every other case.
    if d.dimension != Dimension::Tex2d || d.depth != 1 || d.mips != 1 || layout.slices != 1
        || d.samples != 1 || layout.thick || layout.pipe_bank_xor != 0
        || !matches!(d.swizzle.0, 1 | 2 | 5 | 6 | 9 | 10)
        || !matches!(d.element_bytes, 1 | 2 | 4 | 8 | 16)
        || m.tail.is_some() || m.depth != 1 || rows != m.height
        || fp.Footprint.Depth != 1 || fp.Offset != 0
        || layout.size < (512 << 10) || layout.size > (64 << 20)
        || layout.size > tiled_len as u64
    { return None; }
    let pitch = fp.Footprint.RowPitch;
    let row_bytes = m.width.checked_mul(d.element_bytes)?.checked_add(3)? & !3;
    if pitch < row_bytes || !pitch.is_multiple_of(256) { return None; }
    let bytes = u64::from(pitch).checked_mul(u64::from(rows))?;
    if bytes == 0 || bytes > (64 << 20) { return None; }
    let c = DispatchConsts::from_layout(layout, 0, 0, 0, pitch, u32::try_from(bytes).ok()?, false)?;
    let (x,y,z) = c.groups();
    if x == 0 || y == 0 || z != 1 || x > 65535 || y > 65535 { return None; }
    Some((c, bytes))
}

/// only the exact cold- and warm-screened shape; other layouts remain CPU.
pub(crate) fn eligible(layout: &Layout, fp: D3D12_PLACED_SUBRESOURCE_FOOTPRINT, rows: u32) -> bool {
    let d = layout.desc;
    d.dimension == Dimension::Tex2d && d.width == 2048 && d.height == 2048
        && d.depth == 1 && d.mips == 1 && d.samples == 1 && d.block == 1 && d.element_bytes == 4
        && d.swizzle.0 == 9 && layout.slices == 1 && !layout.thick && layout.pipe_bank_xor == 0
        && layout.size == 16 << 20 && layout.mips.first().is_some_and(|m| m.offset == 0 && m.tail.is_none()
            && m.width == 2048 && m.height == 2048 && m.pitch == 2048 && m.rows == 2048 && m.depth == 1)
        && fp.Offset == 0 && fp.Footprint.Width == 2048 && fp.Footprint.Height == 2048
        && fp.Footprint.Depth == 1 && fp.Footprint.RowPitch == 8192 && rows == 2048
        && fp.Footprint.Format == windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM
}

impl Prepared {
    pub(crate) fn prepare(layout: &Layout, tiled: &[u8], fp: D3D12_PLACED_SUBRESOURCE_FOOTPRINT, rows: u32) -> Option<Self> {
        if !production_enabled() || !eligible(layout, fp, rows) || crate::host::card_over_budget_lately() { return None; }
        let (constants, bytes) = plan(layout, tiled.len(), fp, rows)?;
        let mip = layout.mips.first()?;
        let payload = u64::from(mip.width).checked_mul(u64::from(mip.height))?
            .checked_mul(u64::from(layout.desc.element_bytes))?;
        let (x, y, z) = constants.groups();
        let groups = u64::from(x) * u64::from(y) * u64::from(z);
        if !profitable_shape(payload, layout.size, bytes, groups) { return None; }
        Self::prepare_planned(layout, tiled, constants, bytes)
    }

    #[cfg(test)]
    fn prepare_diagnostic(layout: &Layout, tiled: &[u8], fp: D3D12_PLACED_SUBRESOURCE_FOOTPRINT, rows: u32) -> Option<Self> {
        let (constants, bytes) = plan(layout, tiled.len(), fp, rows)?;
        Self::prepare_planned(layout, tiled, constants, bytes)
    }

    fn prepare_planned(layout: &Layout, tiled: &[u8], constants: DispatchConsts, bytes: u64) -> Option<Self> {
        let host = crate::host::host()?;
        static PIPELINE: OnceLock<Option<DetilerPipeline>> = OnceLock::new();
        let pipeline = PIPELINE.get_or_init(|| DetilerPipeline::new(&host.device).ok()).as_ref()?;
        let allocation=take_allocation(layout.size,bytes)?;
        // SAFETY: exclusively owned allocation, all previous GPU users retired.
        unsafe { std::ptr::copy_nonoverlapping(tiled.as_ptr(), allocation.mapped as *mut u8, layout.size as usize) };
        Some(Self { allocation:Some(allocation), constants, pipeline })
    }

    /// The prelude owns this compute state. Return the linear buffer in
    /// COPY_SOURCE; the caller copies the texture and restores COMMON.
    pub(crate) fn record(&self, list: &ID3D12GraphicsCommandList) -> &ID3D12Resource {
        let allocation=self.allocation.as_ref().unwrap();
        let c = &self.constants;
        let (x,y,z) = c.groups();
        // SAFETY: prelude is open, snapshot and UAV retained through its flight.
        unsafe {
            list.ResourceBarrier(&[transition(&allocation.linear, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
            list.SetComputeRootSignature(&self.pipeline.root);
            list.SetPipelineState(&self.pipeline.pso);
            list.SetComputeRoot32BitConstants(0, 16, std::ptr::from_ref(c).cast(), 0);
            list.SetComputeRootShaderResourceView(1, allocation.source.GetGPUVirtualAddress());
            list.SetComputeRootUnorderedAccessView(2, allocation.linear.GetGPUVirtualAddress());
            list.Dispatch(x,y,z);
            list.ResourceBarrier(&[transition(&allocation.linear, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
        }
        &allocation.linear
    }

    pub(crate) fn finish(&self, list: &ID3D12GraphicsCommandList) {
        let allocation=self.allocation.as_ref().unwrap();
        // SAFETY: matching record and copy, before any future reuse.
        unsafe { list.ResourceBarrier(&[transition(&allocation.linear, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COMMON)]) };
    }
}

#[cfg(test)]
#[test]
fn gpu_detile_admission_bounds_transfer_and_dispatch() {
    let n = 2 * 1024 * 1024;
    assert!(profitable_shape(n, n, n, n / 256));
    assert!(!profitable_shape(n - 1, n, n, n / 256));
    assert!(!profitable_shape(n, n + n / 8 + 1, n, 1));
    assert!(!profitable_shape(n, n, n + n / 8 + 1, 1));
    assert!(!profitable_shape(n, n, n, n / 256 + 1));
    assert!(!profitable_shape(n, n, n, 0));
    assert!(!profitable_shape(64 * n, 64 * n, 64 * n, 1));
}

#[cfg(test)]
#[test]
fn gpu_detile_budget_rejects_overcommit_and_recovers() {
    let used = AtomicU64::new(0);
    assert_eq!(staging_charge(1, 65537), Some(3 * 65536));
    assert_eq!(staging_charge(u64::MAX, 1), None);
    let first = BudgetLease::reserve(&used, 64, 128).unwrap();
    let second = BudgetLease::reserve(&used, 64, 128).unwrap();
    assert!(BudgetLease::reserve(&used, 1, 128).is_none());
    drop(first);
    let third = BudgetLease::reserve(&used, 64, 128).unwrap();
    drop((second, third));
    assert_eq!(used.load(Ordering::Acquire), 0);
}

#[cfg(test)]
#[test]
fn gpu_detile_budget_concurrent_admission_and_abandonment() {
    use std::sync::Barrier;
    let used = AtomicU64::new(0);
    let admitted = AtomicU64::new(0);
    let enter = Barrier::new(16);
    let held = Barrier::new(16);
    let release = Barrier::new(16);
    std::thread::scope(|scope| {
        for _ in 0..16 {
            let (used, admitted, enter, held, release) = (&used,&admitted,&enter,&held,&release);
            scope.spawn(move || {
                enter.wait();
                let lease = BudgetLease::reserve(used, 64, 256);
                if lease.is_some() { admitted.fetch_add(1, Ordering::AcqRel); }
                held.wait();
                assert_eq!(used.load(Ordering::Acquire), 256);
                assert_eq!(admitted.load(Ordering::Acquire), 4);
                assert!(BudgetLease::reserve(used, 1, 256).is_none());
                release.wait();
                drop(lease);
            });
        }
    });
    assert_eq!(used.load(Ordering::Acquire), 0);
    assert!(BudgetLease::reserve(&used, 256, 256).is_some());
    assert_eq!(used.load(Ordering::Acquire), 0);
}


#[test]
#[ignore = "explicit WARP or physical AMD screen"]
fn dev2_detile_current_screen() {
    use std::time::Instant;
    use victory_formats::texture::Desc;
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;
    let host = crate::host::host().expect("native host");
    let physical = std::env::var("VICTORY_GPU_DETILE_TEST_AMD").as_deref() == Ok("1");
    let reuse = reuse_allocations();
    let adapter = host.adapter_id();
    let vendor = u32::from_le_bytes(adapter[..4].try_into().unwrap());
    assert_eq!(production_enabled(), physical);
    if physical { assert_eq!(vendor, 0x1002); }
    else { assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(), Ok("1")); }
    println!("DETILE_ADAPTER vendor={vendor:04x} id={adapter:?} physical={physical} reuse={reuse}");
    let shape = std::env::var("VICTORY_GPU_DETILE_TEST_SHAPE").unwrap_or_else(|_| "2m".into());
    let (width, height) = match shape.as_str() {
        "2m" => (1024u32, 512u32),
        "8m" => (2048, 1024),
        "16m" => (2048, 2048),
        _ => panic!("unsupported shape"),
    };
    let layout = Layout::new(&Desc {
        dimension: Dimension::Tex2d, width, height, depth: 1,
        mips: 1, element_bytes: 4, block: 1, samples: 1,
        swizzle: Swizzle::SW_64KB_S,
    }).expect("layout");
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(width), Height: height, DepthOrArraySize: 1, MipLevels: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN, Flags: D3D12_RESOURCE_FLAG_NONE,
        ..Default::default()
    };
    let mut fp = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
    let mut rows = 0u32;
    let mut total = 0u64;
    unsafe {
        host.device.GetCopyableFootprints(&desc, 0, 1, 0, Some(&mut fp), Some(&mut rows), None, Some(&mut total));
    }
    let pitch = fp.Footprint.RowPitch as usize;
    assert_eq!(pitch, width as usize * 4);
    assert_eq!(total as usize, pitch * rows as usize);
    assert!(plan(&layout, layout.size as usize, fp, rows).is_some());
    assert!(plan(&layout, layout.size as usize - 1, fp, rows).is_none());
    let admitted = physical && shape == "16m";
    assert_eq!(eligible(&layout, fp, rows), shape == "16m");
    let make_layout = || Layout::new(&Desc {
        dimension: Dimension::Tex2d, width, height, depth: 1,
        mips: 1, element_bytes: 4, block: 1, samples: 1, swizzle: Swizzle::SW_64KB_S,
    }).unwrap();
    let baseline = crate::texture::DetileTestStaging::new(make_layout(), fp, rows, total, false);
    let candidate = crate::texture::DetileTestStaging::new(make_layout(), fp, rows, total, true);
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut tex: Option<ID3D12Resource> = None;
    unsafe { host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc,
        D3D12_RESOURCE_STATE_COPY_DEST, None, &mut tex).unwrap(); }
    let tex = tex.unwrap();
    let readback = host.read_back_buffer(total).unwrap();
    let run = |mode: u8, stamp: u32| -> (u128,u128) {
        let list = host.new_list().unwrap();
        let mut state = stamp | 1;
        let mut input = vec![0u8; layout.size as usize];
        for b in &mut input {
            state ^= state << 13; state ^= state >> 17; state ^= state << 5;
            *b = state as u8;
        }
        let mut expected = vec![0u8; total as usize];
        layout.detile(&input, 0, 0, &mut expected, pitch, total as usize).unwrap();
        let started = Instant::now();
        let prepared = match mode {
            0 => baseline.stage(&input),
            1 => Some(Arc::new(Prepared::prepare_diagnostic(&layout, &input, fp, rows).expect("diagnostic eligibility"))),
            2 => {
                let p = candidate.stage(&input);
                assert_eq!(p.is_some(), admitted, "actual production staging admission");
                p
            }
            _ => unreachable!(),
        };
        let prep = started.elapsed().as_nanos();
        let buffer = if let Some(p) = &prepared { p.record(&list.list) }
            else if mode == 2 { candidate.buffer() } else { baseline.buffer() };
        let charge = STAGING_LIVE.load(Ordering::Acquire);
        unsafe {
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&tex),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(buffer),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: fp },
            };
            list.list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            if let Some(p) = &prepared { p.finish(&list.list); }
        }
        list.close();
        host.execute(&[&list]);
        let elapsed = started.elapsed().as_nanos();
        assert_eq!(STAGING_LIVE.load(Ordering::Acquire), charge);
        // snapshot owner remains live through completion, before exact readback.
        list.reset();
        drop(prepared);
        let verify = host.new_list().unwrap();
        unsafe {
            verify.list.ResourceBarrier(&[transition(&tex, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&tex),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&readback),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: fp },
            };
            verify.list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            verify.list.ResourceBarrier(&[transition(&tex, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST)]);
        }
        verify.close();
        host.execute(&[&verify]);
        unsafe {
            host.device.GetDeviceRemovedReason().unwrap();
            let mut ptr = std::ptr::null_mut();
            readback.Map(0, None, Some(&mut ptr)).unwrap();
            let result = std::slice::from_raw_parts(ptr.cast::<u8>(), total as usize);
            assert_eq!(result, expected.as_slice(), "byte-exact full texture");
            readback.Unmap(0,None);
        }
        verify.reset();
        (prep, elapsed)
    };
    if !physical {
        run(1, 0x12345678);
        run(2, 0x12345678);
        println!("DETILE_WARP_EXACT shape={shape} bytes={total} diagnostic=1 fallback=1");
    } else {
        // a persistent staging keeps the current source; seed the second pair too.
        run(0, 0x12345678);
        run(2, 0x12345678);
        if reuse && admitted { run(2, 0x87654321); }
        let before = REUSED.load(Ordering::Acquire);
        for block in 0..12u32 {
            let order = match block % 4 {
                0 => [0,2,2,0,3,4],
                1 => [2,0,0,2,4,3],
                2 => [3,4,0,2,2,0],
                _ => [4,3,2,0,0,2],
            };
            let mut prep = [0u128;6];
            let mut total_ns = [0u128;6];
            for (i, arm) in order.iter().enumerate() {
                (prep[i],total_ns[i]) = run(if *arm == 2 {2} else {0}, 0x12345678 ^ block);
            }
            println!("DETILE_SCREEN shape={shape} reuse={reuse} block={block} order={order:?} prep_ns={prep:?} total_ns={total_ns:?} exact=1");
        }
        assert_eq!(REUSED.load(Ordering::Acquire)-before, if reuse && admitted {24} else {0});
    }
    drop(candidate);
    drop(baseline);
    let idle = std::mem::take(&mut *IDLE.lock().unwrap());
    drop(idle);
    assert_eq!(STAGING_LIVE.load(Ordering::Acquire),0);
    println!("DETILE_SCREEN_COMPLETE shape={shape} reuse={reuse} physical={physical} bytes={total} admitted={admitted}");
}
