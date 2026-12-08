//! Real D3D12 resource ownership check: GPU reads survive cache eviction.
use super::*;

#[test]
#[ignore = "requires a native D3D12 device or WARP"]
fn evicted_uploads_remain_gpu_readable() {
    let host = host().expect("native D3D12 host");
    let adapter = host.adapter_id();
    if std::env::var_os("VICTORY_D3D12_WARP").is_none() {
        assert_eq!(u32::from_le_bytes(adapter[..4].try_into().unwrap()), 0x1002);
    }
    println!("HWRT_CACHE_DEVICE adapter={adapter:?} driver={}", host.driver());
    const N: usize = 96;
    const SIZE: usize = 4096;
    let mut cache = DecodedCache::new(8 * (64 << 10));
    let list = host.new_list().unwrap();
    let back = host.read_back_buffer((N * SIZE) as u64).unwrap();
    list.keep(&back);
    let mut retained = Vec::new();
    for i in 0..N {
        let buffer = create_cpu_buffer(&host.device, D3D12_HEAP_TYPE_UPLOAD, SIZE as u64, D3D12_RESOURCE_STATE_GENERIC_READ).unwrap();
        let mut ptr = std::ptr::null_mut();
        unsafe {
            buffer.Map(0, None, Some(&mut ptr)).unwrap();
            assert!(!ptr.is_null());
            for j in 0..SIZE {
                ptr.cast::<u8>().add(j).write((i as u8).wrapping_mul(17).wrapping_add(j as u8));
            }
            buffer.Unmap(0, None);
        }
        let gpu_va = unsafe { buffer.GetGPUVirtualAddress() };
        let entry = Arc::new(DecodedIb { buffer, gpu_va, icount: 3, max_index: 2 });
        list.keep(&entry.buffer);
        retained.push(entry.buffer.clone());
        drop(cache.insert(cache.epoch(), (i as u64 * 64, 3, false), entry, 64 << 10, i as u64));
        assert!(cache.stats().bytes <= 8 * (64 << 10));
    }
    assert!(cache.stats().evicted >= (N - 8) as u64);
    assert_eq!(cache.stats().peak, 8 * (64 << 10));
    drop(cache.trim_idle(100_000));
    assert_eq!(cache.stats().bytes, 0);
    let l = list4(&list).unwrap();
    for (i, buffer) in retained.iter().enumerate() {
        unsafe { l.CopyBufferRegion(&back, (i * SIZE) as u64, buffer, 0, SIZE as u64); }
    }
    drop(retained);
    list.close();
    host.execute(&[&list]);
    assert!(unsafe { host.device.GetDeviceRemovedReason() }.is_ok());
    let mut ptr = std::ptr::null_mut();
    unsafe {
        back.Map(0, None, Some(&mut ptr)).unwrap();
        assert!(!ptr.is_null());
        let data = std::slice::from_raw_parts(ptr.cast::<u8>(), N * SIZE);
        for i in 0..N {
            for j in 0..SIZE {
                assert_eq!(data[i * SIZE + j], (i as u8).wrapping_mul(17).wrapping_add(j as u8));
            }
        }
        back.Unmap(0, None);
    }
    assert_eq!(host.log_messages(), None);
    list.reset();
    println!("HWRT_CACHE_GPU_EXACT uploads={N} bytes={} cache_charge=0", N * SIZE);
}
