use super::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

#[test]
fn shadow_allocation_churn_smoke() {
    run_churn(1, &[4], &[65536]);
}

#[test]
#[ignore = "physical allocation churn diagnostic"]
fn shadow_allocation_churn_native() {
    run_churn(4, &[4, 200], &[65536, 262144]);
}

fn run_churn(repeats: usize, counts: &[usize], sizes: &[usize]) {
    let host = host().expect("D3D12 host required");
    let made = || {
        let v = &crate::host::MADE;
        (v[2].load(Ordering::Relaxed), v[4].load(Ordering::Relaxed))
    };
    for &size in sizes {
        for &count in counts {
            let bytes = size * count;
            let source = unsafe {
                VirtualAlloc(std::ptr::null_mut(), bytes, MEM_RESERVE | MEM_COMMIT | 0x20_0000, PAGE_READWRITE) as usize
            };
            assert_ne!(source, 0);
            assert!(!crate::um::covers(source as u64, bytes as u64));
            let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER, Width: bytes as u64,
                Height: 1, DepthOrArraySize: 1, MipLevels: 1,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR, ..Default::default()
            };
            let mut out: Option<ID3D12Resource> = None;
            unsafe { host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc,
                D3D12_RESOURCE_STATE_COPY_DEST, None, &mut out).unwrap(); }
            let out = out.unwrap();
            let mut previous_ids = vec![0u64; count];
            for rep in 0..repeats {
                let mut expected = vec![0u8; bytes];
                for i in 0..count {
                    let value = ((rep * 13 + i * 7) % 251 + 1) as u8;
                    unsafe { std::ptr::write_bytes((source + i * size) as *mut u8, value, size); }
                    let upload = match i % 3 { 0 => size, 1 => 4096, _ => 0 };
                    expected[i * size..i * size + upload].fill(value);
                }
                let list = host.new_list().unwrap();
                let started = std::time::Instant::now();
                let before = made();
                let mut find_ns = 0u128;
                let mut local = 0usize;
                let mut held = Vec::with_capacity(count);
                for i in 0..count {
                    let at = (source + i * size) as u64;
                    register(at as usize, at, size as u64);
                    let t = std::time::Instant::now();
                    let shadow = find(at, size as u64).expect("ordinary shadow");
                    find_ns += t.elapsed().as_nanos();
                    assert!(shadow.place.is_none() && !shadow.window);
                    let card = shadow.card.as_ref().expect("two-sided copy");
                    local += usize::from(card.on_card);
                    assert_ne!(shadow.id(), previous_ids[i]);
                    previous_ids[i] = shadow.id();
                    assert_eq!(shadow.width(), size as u64);
                    let upload = match i % 3 { 0 => size, 1 => 4096, _ => 0 };
                    if upload > 0 { shadow.refresh(&list, at, upload as u64); }
                    list.keep(&shadow.buffer);
                    unsafe { list.list.CopyBufferRegion(&out, (i * size) as u64, &shadow.buffer, 0, size as u64); }
                    held.push(shadow);
                }
                // measure the registered warm lookup without making new copies
                let warm_start = std::time::Instant::now();
                let warm_before = made();
                for i in 0..count {
                    let at = (source + i * size) as u64;
                    let again = find(at, size as u64).unwrap();
                    assert!(Arc::ptr_eq(&again, &held[i]));
                }
                let warm_ns = warm_start.elapsed().as_nanos();
                assert_eq!(made(), warm_before);
                // retire before execution; the recorded list and retained references must remain valid
                for i in 0..count {
                    let at = (source + i * size) as u64;
                    unregister(at as usize, at);
                }
                list.close();
                let record_ns = started.elapsed().as_nanos();
                let after = made();
                assert_eq!(after.0 - before.0, (2 * count - local) as u64);
                assert_eq!(after.1 - before.1, local as u64);
                let submission = std::time::Instant::now();
                host.execute(&[&list]);
                let submit_ns = submission.elapsed().as_nanos();
                let mut mapped = std::ptr::null_mut();
                unsafe {
                    out.Map(0, Some(&D3D12_RANGE { Begin: 0, End: bytes }), Some(&mut mapped)).unwrap();
                    let actual = std::slice::from_raw_parts(mapped.cast::<u8>(), bytes);
                    assert_eq!(actual, expected.as_slice(), "size={size} count={count} rep={rep}");
                    out.Unmap(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }));
                }
                drop(list);
                drop(held);
                println!("SHADOW_ALLOC size={size} count={count} rep={rep} local={local} shared_alloc={} card_alloc={} find_ns={find_ns} warm_ns={warm_ns} record_ns={record_ns} submit_ns={submit_ns} exact_bytes={bytes}",
                    after.0 - before.0, after.1 - before.1);
            }
            // keep title addresses stable while retirement may still hold copies
        }
    }
}
