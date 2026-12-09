//! Bounded per-thread cache of DXR single-geometry storage requirements.
use super::*;
use std::cell::Cell;

const SLOTS: usize = 64;
type Info = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Key {
    epoch: u64,
    count: u64,
    stride: u64,
    build_flags: i32,
    geometry_flags: i32,
    kind: i32,
    index_format: i32,
    vertex_format: i32,
    index_count: u32,
    present: u8,
}

impl Key {
    fn new(epoch: u64, flags: i32, geometry: &D3D12_RAYTRACING_GEOMETRY_DESC) -> Option<Self> {
        // DXR sizing may inspect every scalar and whether each GPU VA is null,
        // never the non-null GPU addresses or their contents.
        // https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12device5-getraytracingaccelerationstructureprebuildinfo
        let mut key = Self {
            epoch, build_flags: flags, geometry_flags: geometry.Flags.0, kind: geometry.Type.0,
            count: 0, stride: 0, index_format: 0, vertex_format: 0, index_count: 0, present: 0,
        };
        match geometry.Type {
            D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES => {
                // SAFETY: the geometry tag selects the triangles member.
                let t = unsafe { &geometry.Anonymous.Triangles };
                key.count = u64::from(t.VertexCount);
                key.stride = t.VertexBuffer.StrideInBytes;
                key.index_format = t.IndexFormat.0;
                key.vertex_format = t.VertexFormat.0;
                key.index_count = t.IndexCount;
                key.present = u8::from(t.Transform3x4 != 0)
                    | (u8::from(t.IndexBuffer != 0) << 1)
                    | (u8::from(t.VertexBuffer.StartAddress != 0) << 2);
            }
            D3D12_RAYTRACING_GEOMETRY_TYPE_PROCEDURAL_PRIMITIVE_AABBS => {
                // SAFETY: the geometry tag selects the AABB member.
                let a = unsafe { &geometry.Anonymous.AABBs };
                key.count = a.AABBCount;
                key.stride = a.AABBs.StrideInBytes;
                key.present = u8::from(a.AABBs.StartAddress != 0);
            }
            _ => return None,
        }
        Some(key)
    }

    fn slot(self) -> usize {
        let v = self.count ^ self.count.rotate_right(8) ^ self.count.rotate_right(16)
            ^ self.stride.rotate_left(11) ^ u64::from(self.index_count).rotate_left(7)
            ^ u64::from(self.build_flags as u32).rotate_left(4)
            ^ u64::from(self.geometry_flags as u32).rotate_left(13)
            ^ u64::from(self.kind as u32).rotate_left(17)
            ^ u64::from(self.vertex_format as u32).rotate_left(21)
            ^ u64::from(self.index_format as u32).rotate_left(25) ^ u64::from(self.present);
        ((v.wrapping_mul(0x9e3779b97f4a7c15) >> 58) as usize) & (SLOTS - 1)
    }
}

#[derive(Clone, Copy)]
struct Entry {
    key: Key,
    info: Info,
}

thread_local! {
    static CACHE: [Cell<Option<Entry>>; SLOTS] = const { [const { Cell::new(None) }; SLOTS] };
}

pub(super) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HW_RT_PREBUILD_CACHE").is_some_and(|v| v == "1"))
}

pub(super) fn next_epoch() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub(super) fn query(epoch: u64, flags: i32, geometry: &D3D12_RAYTRACING_GEOMETRY_DESC, direct: impl FnOnce() -> Info) -> Info {
    let Some(key) = Key::new(epoch, flags, geometry) else { return direct() };
    let slot = key.slot();
    if let Some(entry) = CACHE.try_with(|cache| cache[slot].get()).ok().flatten()
        && entry.key == key
    {
        return entry.info;
    }
    let info = direct();
    // Do not retain an invalid/empty result.
    if info.ResultDataMaxSizeInBytes != 0 && info.ScratchDataSizeInBytes != 0 {
        let _ = CACHE.try_with(|cache| cache[slot].set(Some(Entry { key, info })));
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle() -> D3D12_RAYTRACING_GEOMETRY_DESC {
        D3D12_RAYTRACING_GEOMETRY_DESC {
            Type: D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES,
            Flags: D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE,
            Anonymous: D3D12_RAYTRACING_GEOMETRY_DESC_0 {
                Triangles: D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
                    Transform3x4: 0, IndexFormat: DXGI_FORMAT_UNKNOWN, VertexFormat: DXGI_FORMAT_R32G32B32_FLOAT,
                    IndexCount: 0, VertexCount: 768, IndexBuffer: 0,
                    VertexBuffer: D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE { StartAddress: 4096, StrideInBytes: 12 },
                },
            },
        }
    }

    fn info(n: u64) -> Info {
        Info { ResultDataMaxSizeInBytes: n, ScratchDataSizeInBytes: n*2, UpdateScratchDataSizeInBytes: n*3 }
    }

    #[test]
    fn exact_shape_and_epoch_guard() {
        let epoch = next_epoch();
        let g = triangle();
        let mut changed = g;
        unsafe { changed.Anonymous.Triangles.VertexBuffer.StartAddress = 8192; }
        assert_eq!(Key::new(epoch, 0, &g), Key::new(epoch, 0, &changed));
        assert_eq!(query(epoch, 0, &g, || info(32)).ResultDataMaxSizeInBytes, 32);
        assert_eq!(query(epoch, 0, &changed, || panic!("exact shape must hit")).UpdateScratchDataSizeInBytes, 96);
        assert_eq!(query(next_epoch(), 0, &g, || info(64)).ResultDataMaxSizeInBytes, 64);
        assert_eq!(query(epoch, 1, &g, || info(128)).ScratchDataSizeInBytes, 256);
        let k = Key::new(epoch, 0, &g);
        for variant in 0..8 {
            let mut other = g;
            unsafe {
                let t = &mut other.Anonymous.Triangles;
                match variant {
                    0 => t.Transform3x4 = 16,
                    1 => t.IndexFormat = DXGI_FORMAT_R32_UINT,
                    2 => t.VertexFormat = DXGI_FORMAT_R32G32_FLOAT,
                    3 => t.IndexCount = 3,
                    4 => t.VertexCount = 771,
                    5 => t.IndexBuffer = 4096,
                    6 => t.VertexBuffer.StartAddress = 0,
                    _ => t.VertexBuffer.StrideInBytes = 16,
                }
            }
            assert_ne!(k, Key::new(epoch, 0, &other));
        }
        changed.Flags = D3D12_RAYTRACING_GEOMETRY_FLAG_NONE;
        assert_ne!(k, Key::new(epoch, 0, &changed));
    }

    #[test]
    fn empty_results_are_not_cached() {
        let epoch = next_epoch();
        let g = triangle();
        assert_eq!(query(epoch, 0, &g, || Info::default()).ResultDataMaxSizeInBytes, 0);
        assert_eq!(query(epoch, 0, &g, || info(256)).ResultDataMaxSizeInBytes, 256);
    }
}
