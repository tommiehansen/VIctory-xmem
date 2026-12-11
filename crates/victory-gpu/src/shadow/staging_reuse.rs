use super::*;
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

fn alloc(bytes: usize) -> usize {
    let at = unsafe {
        VirtualAlloc(std::ptr::null_mut(), bytes, MEM_RESERVE | MEM_COMMIT | 0x20_0000, PAGE_READWRITE) as usize
    };
    assert_ne!(at, 0);
    assert!(!crate::um::covers(at as u64, bytes as u64));
    at
}

fn fresh(at: usize, len: usize) -> Arc<Shadow> {
    register(at, at as u64, len as u64);
    let s = find(at as u64, len as u64).unwrap();
    assert!(s.place.is_none() && !s.window && s.card.as_ref().unwrap().on_card);
    s
}

fn bury_elapsed() {
    let h = host().unwrap();
    let list = h.new_list().unwrap();
    list.close();
    let before = crate::host::submissions().1;
    for _ in 0..128 {
        h.execute(&[&list]);
    }
    assert!(crate::host::submissions().1 >= before + 128);
}

fn wait_gone(weak: &[std::sync::Weak<Shadow>]) {
    let t = Instant::now();
    while weak.iter().any(|w| w.strong_count() != 0) {
        assert!(t.elapsed() < Duration::from_secs(5), "retired shadow still held");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn wait_stock(size: u64, n: usize) {
    let t = Instant::now();
    while staging_pool::count(size) < n {
        assert!(t.elapsed() < Duration::from_secs(5), "exclusive staging stock missing");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn staging_retirement_and_zero_oracle() {
    staging_pool::ENABLED.store(true, Ordering::Relaxed);
    staging_pool::clear();
    let size = 262144usize;
    let at = alloc(size);
    let s = fresh(at, size - 256);
    let id = s.id();
    let data = s.data as usize;
    unsafe { std::ptr::write_bytes(s.data, 0xc3, size); }
    let weak = Arc::downgrade(&s);
    let list = host().unwrap().new_list().unwrap();
    list.keep(&s.card.as_ref().unwrap().staging);
    unregister(at, at as u64);
    drop(s);
    assert!(weak.strong_count() > 0);
    assert_eq!(staging_pool::count(size as u64), 0);
    bury_elapsed();
    wait_gone(&[weak]);
    // The closed-over COM reference must block admission even after burial.
    assert_eq!(staging_pool::count(size as u64), 0);
    drop(list);

    let s = fresh(at, size - 256);
    assert_ne!(s.id(), id);
    let id = s.id();
    let data2 = s.data as usize;
    unsafe { std::ptr::write_bytes(s.data, 0x5a, size); }
    let weak = Arc::downgrade(&s);
    unregister(at, at as u64);
    bury_elapsed();
    // An outstanding Arc blocks reuse even after the host burial horizon.
    assert_eq!(staging_pool::count(size as u64), 0);
    assert_eq!(unsafe { *s.data.add(size-1) }, 0x5a);
    drop(s);
    wait_gone(&[weak]);
    wait_stock(size as u64, 1);
    assert!(staging_pool::take((size*2) as u64).is_none());
    let before = crate::host::MADE[2].load(Ordering::Relaxed);
    let next = fresh(at, size - 256);
    assert_eq!(next.data as usize, data2);
    assert_ne!(next.id(), id);
    assert_eq!(crate::host::MADE[2].load(Ordering::Relaxed), before);
    assert!(unsafe { std::slice::from_raw_parts(next.data, size) }.iter().all(|&b| b == 0));
    assert_ne!(data, 0);
    unregister(at, at as u64);
    drop(next);
    bury_elapsed();
    staging_pool::clear();
    println!("STAGING_LIFETIME_PASS arc=1 com=1 retired=1 exact_size=1 zero_bytes={size} fresh_id=1");
}

#[test]
fn staging_reuse_smoke() {
    run_matrix(1, &[4], &[65536, 262144]);
}

#[test]
#[ignore = "physical paired staging reuse qualification"]
fn staging_reuse_paired() {
    run_matrix(12, &[4, 200], &[65536, 262144]);
}

fn prime(at: usize, size: usize, count: usize, enabled: bool) {
    let mut weak = Vec::new();
    for i in 0..count {
        let start = at+i*size;
        let s = fresh(start, size-256);
        unsafe { std::ptr::write_bytes(s.data, 0xd7, size); }
        weak.push(Arc::downgrade(&s));
        unregister(start, start as u64);
    }
    bury_elapsed();
    wait_gone(&weak);
    if enabled && size == 262144 { wait_stock(size as u64, count); }
    else { assert_eq!(staging_pool::count(size as u64), 0); }
}

fn run_matrix(blocks: usize, counts: &[usize], sizes: &[usize]) {
    let host = host().expect("D3D12 host");
    for warm in [false, true] {
    for &size in sizes {
        for &count in counts {
            let bytes = size*count;
            let source = alloc(bytes);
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
            let mut ids = vec![0u64; count];
            for block in 0..blocks {
                for family in ["ab","aa"] {
                    for leg in 0..4 {
                        let enabled = family=="ab" && ((leg==1 || leg==2) != (block%2==1));
                        staging_pool::ENABLED.store(enabled, Ordering::Relaxed);
                        staging_pool::clear();
                        let priming = Instant::now();
                        if warm { prime(source,size,count,enabled); }
                        let prime_ns = priming.elapsed().as_nanos();
                        let reuse = enabled && warm && size == 262144;
                        assert_eq!(staging_pool::count(size as u64), if reuse {count} else {0});
                        let mut expected = vec![0u8; bytes];
                        for i in 0..count {
                            let value = ((block*13+leg*17+i*7)%251+1) as u8;
                            unsafe { std::ptr::write_bytes((source+i*size) as *mut u8,value,size); }
                            let n = match i%3 { 0=>size-256, 1=>4096, _=>0 };
                            expected[i*size..i*size+n].fill(value);
                        }
                        let list = host.new_list().unwrap();
                        let before = crate::host::MADE[2].load(Ordering::Relaxed);
                        let before_card = crate::host::MADE[4].load(Ordering::Relaxed);
                        let t = Instant::now();
                        let mut held = Vec::with_capacity(count);
                        let mut find_ns=0u128;
                        for i in 0..count {
                            let at=source+i*size;
                            let start=Instant::now();
                            let s=fresh(at,size-256);
                            find_ns+=start.elapsed().as_nanos();
                            assert_ne!(s.id(),ids[i]);
                            ids[i]=s.id();
                            assert_eq!(s.width(),size as u64);
                            let n=match i%3 {0=>size-256,1=>4096,_=>0};
                            if n>0 {s.refresh(&list,at as u64,n as u64);}
                            list.keep(&s.buffer);
                            unsafe { list.list.CopyBufferRegion(&out,(i*size) as u64,&s.buffer,0,size as u64); }
                            held.push(s);
                        }
                        for i in 0..count {let at=source+i*size;unregister(at,at as u64);}
                        list.close();
                        let record_ns=t.elapsed().as_nanos();
                        let shared=crate::host::MADE[2].load(Ordering::Relaxed)-before;
                        let card=crate::host::MADE[4].load(Ordering::Relaxed)-before_card;
                        assert_eq!(shared,if reuse{0}else{count as u64});
                        assert_eq!(card,count as u64);
                        let t=Instant::now();
                        host.execute(&[&list]);
                        let submit_ns=t.elapsed().as_nanos();
                        let mut mapped=std::ptr::null_mut();
                        unsafe {
                            out.Map(0,Some(&D3D12_RANGE{Begin:0,End:bytes}),Some(&mut mapped)).unwrap();
                            assert_eq!(std::slice::from_raw_parts(mapped.cast::<u8>(),bytes),expected.as_slice());
                            out.Unmap(0,Some(&D3D12_RANGE{Begin:0,End:0}));
                        }
                        let weak:Vec<_>=held.iter().map(Arc::downgrade).collect();
                        let retire_start = Instant::now();
                        drop(list);drop(held);
                        bury_elapsed();
                        wait_gone(&weak);
                        if enabled && size == 262144 {wait_stock(size as u64,count);}
                        else {assert_eq!(staging_pool::count(size as u64),0);}
                        let retire_ns = retire_start.elapsed().as_nanos();
                        println!("STAGING256_PAIR warm={warm} size={size} count={count} block={block} family={family} leg={leg} enabled={enabled} reuse={reuse} shared={shared} card={card} prime_ns={prime_ns} find_ns={find_ns} record_ns={record_ns} submit_ns={submit_ns} retire_ns={retire_ns} exact_bytes={bytes}");
                    }
                }
            }
        }
    }
    }
    staging_pool::clear();
    staging_pool::ENABLED.store(true, Ordering::Relaxed);
}

#[test]
fn staging_cap_pressure_and_fallback() {
    let h = host().unwrap();
    staging_pool::ENABLED.store(true, Ordering::Relaxed);
    staging_pool::clear();
    let size = 262144u64;
    let cap = 64u64 << 20;
    for _ in 0..=cap/size {
        let (buffer,data) = h.shared_buffer(size).unwrap();
        staging_pool::give(buffer,data,size);
    }
    assert_eq!(staging_pool::count(size),256);
    assert_eq!(staging_pool::bytes(),cap);
    let (buffer,data) = staging_pool::take(size).unwrap();
    assert_eq!(staging_pool::bytes(),cap-size);
    staging_pool::give(buffer,data,size);
    assert_eq!(staging_pool::bytes(),cap);

    // test-only simulated pressure; exercise the real trim branch
    staging_pool::FORCE_PRESSURE.store(true, Ordering::Relaxed);
    staging_pool::trim();
    staging_pool::FORCE_PRESSURE.store(false, Ordering::Relaxed);
    assert_eq!(staging_pool::bytes(),0);
    for _ in 0..2 {
        let (buffer,data) = h.shared_buffer(size).unwrap();
        staging_pool::give(buffer,data,size);
    }
    staging_pool::age_stock();
    assert!(staging_pool::take(size).is_none());
    assert_eq!(staging_pool::bytes(),size);
    staging_pool::trim();
    assert_eq!(staging_pool::bytes(),0);

    for n in [65536usize,131072,196608,327680,524288] {
        let at = alloc(n);
        let before = crate::host::MADE[2].load(Ordering::Relaxed);
        prime(at,n,1,true);
        assert_eq!(crate::host::MADE[2].load(Ordering::Relaxed),before+1);
        assert_eq!(staging_pool::count(n as u64),0);
        assert!(staging_pool::take(n as u64).is_none());
    }
    assert_eq!(staging_pool::bytes(),0);
    println!("STAGING256_CAP_PASS cap_bytes={cap} admitted=256 refused=1 pressure=1 expiry_take=1 expiry_trim=1 fallback_sizes=5");
}
