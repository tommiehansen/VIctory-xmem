//! Immutable meshlet uploads share 64 KiB blocks. Slots are never recycled
//! within a live block: recorded lists and retained inputs may keep the
//! buffer independently of the cache. Dropping the last block owner uses
//! the original retirement path; no GPU address can alias a newer slot.
use super::*;

const BLOCK: u64 = 64 << 10;
static MADE: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

pub(super) struct Stats {
    pub made: u64,
    pub live: u64,
    pub bytes: u64,
}

pub(super) fn stats() -> Stats {
    Stats { made: MADE.load(Ordering::Relaxed), live: LIVE.load(Ordering::Relaxed), bytes: BYTES.load(Ordering::Relaxed) }
}

pub(super) struct MeshletBlock {
    pub buffer: ID3D12Resource,
    pub gpu_va: u64,
    pub charge: u64,
}

// SAFETY: D3D12 resources are free-threaded; mapped writes are serialized
// by the owning cursor and never overlap any previously published slot.
unsafe impl Send for MeshletBlock {}
unsafe impl Sync for MeshletBlock {}

impl Drop for MeshletBlock {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, Ordering::Relaxed);
        BYTES.fetch_sub(self.charge, Ordering::Relaxed);
        retire_resource(self.buffer.clone());
    }
}

struct Writer {
    block: Arc<MeshletBlock>,
    ptr: usize,
    capacity: u64,
    used: u64,
}

impl Writer {
    fn new(device: &ID3D12Device, capacity: u64) -> windows::core::Result<Self> {
        let buffer = create_cpu_buffer(device, D3D12_HEAP_TYPE_UPLOAD, capacity, D3D12_RESOURCE_STATE_GENERIC_READ)?;
        let mut ptr = std::ptr::null_mut();
        let gpu_va = unsafe {
            buffer.Map(0, None, Some(&mut ptr))?;
            buffer.GetGPUVirtualAddress()
        };
        if ptr.is_null() {
            unsafe { buffer.Unmap(0, None); }
            return Err(windows::core::Error::empty());
        }
        let charge = capacity.next_multiple_of(BLOCK);
        MADE.fetch_add(1, Ordering::Relaxed);
        LIVE.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(charge, Ordering::Relaxed);
        Ok(Self { block: Arc::new(MeshletBlock { buffer, gpu_va, charge }), ptr: ptr as usize, capacity, used: 0 })
    }

    fn append(&mut self, bytes: &[u8], width: u64) -> Option<(Arc<MeshletBlock>, u64)> {
        let end = self.used.checked_add(width)?;
        if end > self.capacity || bytes.len() as u64 > width { return None; }
        let off = self.used;
        // SAFETY: range is mapped, in bounds, and has never been published
        // or written before. Later calls write disjoint, aligned slots.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), (self.ptr as *mut u8).add(off as usize), bytes.len()); }
        self.used = end;
        Some((self.block.clone(), self.block.gpu_va + off))
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        // SAFETY: exactly one Map, no later CPU writes through this cursor.
        unsafe { self.block.buffer.Unmap(0, None); }
    }
}

#[derive(Default)]
pub(super) struct MeshletUploads {
    current: Option<Writer>,
}

impl MeshletUploads {
    pub(super) fn upload(&mut self, device: &ID3D12Device, bytes: &[u8]) -> windows::core::Result<(Arc<MeshletBlock>, u64)> {
        let width = (bytes.len() as u64).max(256).next_multiple_of(256);
        if width >= BLOCK {
            return Self::dedicated(device, bytes, width);
        }
        if let Some(slot) = self.current.as_mut().and_then(|w| w.append(bytes, width)) {
            return Ok(slot);
        }
        // At most one extra partial block is owned by the allocation
        // cursor beyond the cache's unique-block budget.
        self.current = None;
        match Writer::new(device, BLOCK) {
            Ok(mut writer) => {
                let slot = writer.append(bytes, width).expect("fresh block fits");
                self.current = Some(writer);
                Ok(slot)
            }
            // Preserve the exact-size path if a shared block cannot be made.
            Err(_) => Self::dedicated(device, bytes, width),
        }
    }

    fn dedicated(device: &ID3D12Device, bytes: &[u8], width: u64) -> windows::core::Result<(Arc<MeshletBlock>, u64)> {
        Ok(Writer::new(device, width)?.append(bytes, width).expect("dedicated block fits"))
    }
}
