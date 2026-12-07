//! qualification-only: compare the production dedicated allocation and cache
//! ownership paths; no packing and no test-specific changes to admission.
use super::*;
use std::time::Instant;

type Key = (u64, u32, bool);
const CHARGE: u64 = 64 << 10;
const PAYLOAD: usize = 768;

enum Cache {
    Original(AddressMap<Key, Arc<DecodedIb>>),
    Bounded(MeshletCache<DecodedIb>),
}

impl Cache {
    fn new(bounded: bool, budget: u64) -> Self {
        if bounded { Self::Bounded(MeshletCache::new(true, budget)) }
        else { Self::Original(AddressMap::new(true)) }
    }

    fn read(&mut self, h: &crate::host::Host, list: &HostList, id: usize, bytes: &[u8])
        -> (ID3D12Resource, u64, bool)
    {
        let key = (0x100000 + id as u64 * 256, 3, false);
        let hit = match self {
            Self::Original(map) => map.get(&key).map(Arc::as_ref),
            Self::Bounded(map) => map.get(&key, now_ms()),
        };
        if let Some(entry) = hit {
            list.keep(&entry.buffer);
            return (entry.buffer.clone(), entry.gpu_va, false);
        }
        let width = (bytes.len() as u64).max(256).next_multiple_of(256);
        let buffer = create_cpu_buffer(&h.device, D3D12_HEAP_TYPE_UPLOAD, width,
            D3D12_RESOURCE_STATE_GENERIC_READ).unwrap();
        let gpu_va = unsafe {
            let mut ptr = std::ptr::null_mut();
            buffer.Map(0, None, Some(&mut ptr)).unwrap();
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.cast::<u8>(), bytes.len());
            buffer.Unmap(0, None);
            buffer.GetGPUVirtualAddress()
        };
        let entry = DecodedIb { buffer, gpu_va, icount: 3, max_index: 2 };
        list.keep(&entry.buffer);
        let result = (entry.buffer.clone(), entry.gpu_va, true);
        match self {
            Self::Original(map) => { map.insert(key, Arc::new(entry)); }
            Self::Bounded(map) => {
                drop(map.insert(key, entry, width.next_multiple_of(CHARGE), now_ms()));
            }
        }
        result
    }

    fn free(&mut self, id: usize) {
        let lo = 0x100000 + id as u64 * 256;
        let span = freed::Spans::One((lo, lo + 256));
        match self {
            Self::Original(map) => { map.invalidate(&span, |_,_,_| {}); }
            Self::Bounded(map) => map.invalidate(&span),
        }
    }
}

#[derive(Clone, Copy)]
enum Op { Read(usize), Free(usize) }

fn arm(h: &crate::host::Host, data: &[Vec<u8>], ops: &[Op], warm: usize, budget: u64, bounded: bool)
    -> (u128, usize, u64)
{
    let mut cache = Cache::new(bounded, budget);
    let list = h.new_list().unwrap();
    for id in 0..warm { std::hint::black_box(cache.read(h, &list, id, &data[id])); }
    let mut verify = Vec::with_capacity(ops.len());
    let mut misses = 0;
    let start = Instant::now();
    for (n, &op) in ops.iter().enumerate() {
        match op {
            Op::Read(id) => {
                let (buffer, va, miss) = cache.read(h, &list, id, &data[id]);
                misses += usize::from(miss);
                if miss || n % 32 == 0 { verify.push((buffer, va, id)); }
                else { std::hint::black_box((buffer,va)); }
            }
            Op::Free(id) => cache.free(id),
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let peak = match &cache {
        Cache::Original(_) => 0, // baseline peak is not measured by this path
        Cache::Bounded(map) => {
            let stats = map.stats();
            assert!(stats.peak <= budget);
            stats.peak
        }
    };
    assert!(!verify.is_empty());
    let back = h.read_back_buffer((verify.len()*PAYLOAD) as u64).unwrap();
    let l = list4(&list).unwrap();
    for (i,(buffer,va,_)) in verify.iter().enumerate() {
        let base = unsafe { buffer.GetGPUVirtualAddress() };
        assert_eq!(*va,base);
        list.keep(buffer);
        unsafe { l.CopyBufferRegion(&back,(i*PAYLOAD) as u64,buffer,0,PAYLOAD as u64); }
    }
    let expected:Vec<_> = verify.iter().map(|(_,_,id)|*id).collect();
    drop(verify);
    drop(cache);
    list.keep(&back);
    list.close();
    h.execute(&[&list]);
    assert!(unsafe { h.device.GetDeviceRemovedReason() }.is_ok());
    let mut ptr=std::ptr::null_mut();
    unsafe {
        back.Map(0,None,Some(&mut ptr)).unwrap();
        let actual=std::slice::from_raw_parts(ptr.cast::<u8>(),expected.len()*PAYLOAD);
        for (i,id) in expected.into_iter().enumerate() {
            assert_eq!(&actual[i*PAYLOAD..(i+1)*PAYLOAD],&data[id]);
        }
        back.Unmap(0,None);
    }
    list.reset();
    (elapsed,misses,peak)
}

#[test]
#[ignore = "explicit real D3D12 WARP qualification"]
fn bounded_production_warp() {
    assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));
    let h=host().expect("WARP host");
    assert_eq!(u32::from_le_bytes(h.adapter_id()[..4].try_into().unwrap()),0x1414);
    let data:Vec<Vec<u8>>=(0..512).map(|id|(0..PAYLOAD).map(|j|((id*71+j*31+(id>>8))&255) as u8).collect()).collect();
    let hot=(0..16384).map(|i|Op::Read(i%64)).collect::<Vec<_>>();
    let streaming=(0..256).flat_map(|i|[Op::Read(i),Op::Free(i)]).collect::<Vec<_>>();
    let pressure=(0..256).map(Op::Read).collect::<Vec<_>>();
    let revisit=(0..512).map(|i|Op::Read(i%128)).collect::<Vec<_>>();
    let single=vec![Op::Read(0)];
    for (scenario,ops,warm,budget,equal) in [
        ("single",&single,0,512*CHARGE,true),
        ("hot",&hot,64,512*CHARGE,true),
        ("streaming",&streaming,0,512*CHARGE,true),
        ("pressure",&pressure,0,64*CHARGE,true),
        ("revisit",&revisit,0,64*CHARGE,false),
    ] {
        arm(h,&data,ops,warm,budget,false);
        arm(h,&data,ops,warm,budget,true);
        for block in 0..16 {
            let mut misses=[Vec::new(),Vec::new()];
            for bounded in if block%2==0 {[false,true,true,false]} else {[true,false,false,true]} {
                let (ns,n,peak)=arm(h,&data,ops,warm,budget,bounded);
                misses[usize::from(bounded)].push(n);
                println!("bounded_production,{scenario},{block},{bounded},{ns},{n},{peak}");
            }
            assert_eq!(misses[0][0],misses[0][1]);
            assert_eq!(misses[1][0],misses[1][1]);
            if equal {assert_eq!(misses[0],misses[1]);}
            else {assert!(misses[1][0]>=misses[0][0]);}
        }
    }
}
