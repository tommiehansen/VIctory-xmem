//! Actual GPU lookup microbenchmark, not a production descriptor mutation.
//! Compare original hashing, #329 carried places, a generation-checked
//! direct table with cuckoo fallback, and pre-resolved immutable indices.
//! The input includes retained old generations, inline placed keys, invalid
//! tags, missing keys and out-of-range IDs. All arms use the same oracle.

use super::*;
use std::collections::HashMap;
use victory_shader::emit::{RECORD_PLACES, RECORD_TAG, RECORD_SLOTS, RECORDS_ENTRIES, record_place_offsets, record_places};
use windows::core::s;

const HLSL: &str = r#"
#define RS "RootConstants(num32BitConstants=3, b0), SRV(t0), SRV(t1), SRV(t2), SRV(t3), SRV(t4), UAV(u0)"
cbuffer C : register(b0) { uint key_mask; uint steps; uint lane_mask; };
ByteAddressBuffer records : register(t0);
ByteAddressBuffer places : register(t1);
ByteAddressBuffer direct_rows : register(t2);
ByteAddressBuffer snapshot : register(t3);
ByteAddressBuffer payload : register(t4);
RWByteAddressBuffer result : register(u0);

uint2 hashes(uint first, uint second) {
    uint x = first * 0x9E3779B1u ^ second * 0x85EBCA77u;
    x = (x ^ (x >> 15)) * 0x2C1B3C6Du;
    uint y = (first ^ (first >> 16)) * 0x7FEB352Du + second * 0x846CA68Bu;
    y = (y ^ (y >> 15)) * 0xC2B2AE3Du;
    return uint2(x >> 10, y >> 10) << 4;
}
uint probe(uint2 key, uint at) {
    uint4 row = places.Load4(at);
    return all(row.xy == key) ? row.z : 0u;
}
uint lookup(uint n, uint mode) {
    if (mode == 3) return snapshot.Load(n * 4);
    uint at = n * 32;
    uint4 record = records.Load4(at);
    if (record.x != 0x45495676u) return 0u;
    uint2 key = record.yz;
    if (mode == 2 && key.y != 0 && key.y < (1u << 30) && key.x < (1u << 20)) {
        uint2 row = direct_rows.Load2(key.x * 8);
        [branch] if (row.x == key.y && row.y != 0) return row.y & 0xFFFFFu;
    }
    if (mode == 4 && key.y != 0 && key.y <= 4095u && key.x < (1u << 20)) {
        uint word = direct_rows.Load(key.x * 4);
        uint slot = word & 0xFFFFFu;
        [branch] if ((word >> 20) == key.y && slot != 0) return slot;
    }
    if (mode == 5) {
        uint slot = record.w & 0xFFFFFu;
        [branch] if (slot != 0 && any(key != 0)) {
            uint2 held_key = direct_rows.Load2(slot * 8);
            [branch] if (all(held_key == key)) return slot;
        }
    }
    uint2 offsets = mode == 0 ? hashes(key.x, key.y) : records.Load2(at + 16);
    return (probe(key, offsets.x) | probe(key, offsets.y)) & 0xFFFFFu;
}
void work(uint3 id, uint lane, uint mode) {
    if (steps == 0) {
        uint index = id.x * 64 + lane;
        result.Store(index * 4, lookup(index & key_mask, mode));
        return;
    }
    uint n = (id.x * 2654435761u + (lane & lane_mask) * 4099u) & key_mask;
    uint acc = 0;
    for (uint i = 0; i < steps; ++i) {
        uint slot = lookup(n, mode);
        uint v = payload.Load(slot * 4);
        acc = (acc ^ v) * 16777619u;
        n = (v ^ (n * 1103515245u + 12345u)) & key_mask;
    }
    result.Store((id.x * 64 + lane) * 4, acc);
}
[RootSignature(RS)] [numthreads(64,1,1)]
void hashed(uint3 id : SV_GroupID, uint lane : SV_GroupIndex) { work(id, lane, 0); }
[RootSignature(RS)] [numthreads(64,1,1)]
void carried(uint3 id : SV_GroupID, uint lane : SV_GroupIndex) { work(id, lane, 1); }
[RootSignature(RS)] [numthreads(64,1,1)]
void hybrid(uint3 id : SV_GroupID, uint lane : SV_GroupIndex) { work(id, lane, 2); }
[RootSignature(RS)] [numthreads(64,1,1)]
void resolved(uint3 id : SV_GroupID, uint lane : SV_GroupIndex) { work(id, lane, 3); }
[RootSignature(RS)] [numthreads(64,1,1)]
void packed(uint3 id : SV_GroupID, uint lane : SV_GroupIndex) { work(id, lane, 4); }
[RootSignature(RS)] [numthreads(64,1,1)]
void hinted(uint3 id : SV_GroupID, uint lane : SV_GroupIndex) { work(id, lane, 5); }
"#;

struct Fixture {
    records: Vec<[u32; 8]>,
    places: Vec<[u32; 4]>,
    direct: Vec<[u32; 2]>,
    packed: Vec<u32>,
    slot_keys: Vec<[u32; 2]>,
    hint_hits: usize,
    resolved: Vec<u32>,
    payload: Vec<u32>,
    direct_hits: usize,
    packed_hits: usize,
}

// Populate the same two choices as the existing production hash. These
// tables are immutable during execution: this does NOT prove that a live
// mutable direct table can safely replace Places during slot recycling.
fn fixture(count: usize, mixed: bool) -> Fixture {
    let mut places = vec![[0u32; 4]; RECORD_PLACES as usize];
    let mut direct = vec![[0u32; 2]; RECORDS_ENTRIES as usize];
    let mut map = HashMap::new();
    let mut payload = vec![0u32; count * 2 + 1];
    let mut insert = |key: [u32; 2], slot: u32| {
        let [a, b] = record_places(key[0], key[1]).map(|v| v as usize);
        let way = |first: usize| {
            let mut path = vec![first];
            while let Some(&at) = path.last() {
                let row = places[at];
                if row[2] == 0 { return Some(path); }
                if path.len() > 64 { return None; }
                let [a,b] = record_places(row[0],row[1]).map(|v| v as usize);
                let next = if at == a { b } else { a };
                if path.contains(&next) { return None; }
                path.push(next);
            }
            None
        };
        let path = if places[a][2] == 0 { vec![a] }
            else if places[b][2] == 0 { vec![b] }
            else { way(a).or_else(||way(b)).expect("fixture cuckoo capacity") };
        for pair in path.windows(2).rev() {
            places[pair[1]] = places[pair[0]];
        }
        places[path[0]] = [key[0], key[1], slot, 0];
        map.insert(key, slot);
        payload[slot as usize] = slot.wrapping_mul(0x9E3779B1).rotate_left(11);
    };
    for n in 0..count {
        let i = n as u32 + 1;
        insert([i, 2], i);
        direct[i as usize] = [2, i];
        if mixed && n % 16 == 0 {
            insert([i, 1], count as u32 + i);
        }
        if mixed && n % 16 == 5 {
            insert([i, 4096], count as u32 + i);
            direct[i as usize] = [4096, count as u32 + i];
        }
    }
    if mixed {
        for n in (1..count).step_by(8) {
            let i = n as u32 + 1;
            // Keep this independent of the retained-old-generation keys.
            insert([0x80000000 | i, 0x80000100], count as u32 + i);
        }
    }
    let packed: Vec<u32> = direct.iter().enumerate().map(|(i,&[g,slot])| crate::records::direct::pack(i as u32,g,slot).unwrap_or(0)).collect();
    // Full slot address space: even the largest masked stale hint is in bounds.
    let mut slot_keys = vec![[0u32; 2]; RECORD_SLOTS as usize + 1];
    for (&key, &slot) in &map {
        assert_eq!(slot_keys[slot as usize], [0, 0], "unique slot per key");
        slot_keys[slot as usize] = key;
    }
    let mut hint_hits = 0;
    let mut packed_hits = 0;
    let mut records = Vec::with_capacity(count);
    let mut resolved = Vec::with_capacity(count);
    let mut direct_hits = 0;
    for n in 0..count {
        let i = n as u32 + 1;
        let (tag, key) = if mixed {
            match n % 16 {
                0 => (RECORD_TAG, [i, 1]),
                1 | 9 => (RECORD_TAG, [0x80000000 | i, 0x80000100]),
                2 => (RECORD_TAG, [i, 99]),
                3 => (0, [i, 2]),
                4 => (RECORD_TAG, [RECORDS_ENTRIES + i, 2]),
                5 => (RECORD_TAG, [i,4096]),
                7 => (RECORD_TAG, [0,0]),
                _ => (RECORD_TAG, [i, 2]),
            }
        } else {
            (RECORD_TAG, [i, 2])
        };
        let [a,b] = record_place_offsets(key[0], key[1]);
        let slot = if tag == RECORD_TAG { map.get(&key).copied().unwrap_or(0) } else { 0 };
        // Mix valid hints, stale generations, other occupied slots, zero and
        // an unoccupied maximum slot. The original arms ignore word 3.
        let hint = if !mixed { slot } else {
            match n % 16 {
                0 => i, // current-generation slot for an old-generation record
                2 | 4 => i, // missing keys with an occupied hint
                6 => 0,
                7 => RECORD_SLOTS,
                8 => (i % count as u32) + 1,
                _ => slot,
            }
        };
        let valid_hint = tag == RECORD_TAG && hint != 0 && key != [0, 0] && slot_keys[hint as usize] == key;
        if valid_hint {
            assert_eq!(hint, slot, "hint must agree with independent oracle");
            hint_hits += 1;
        }
        records.push([tag,key[0],key[1],hint | (1 << 31),a,b,0,0]);
        resolved.push(slot);
        if tag == RECORD_TAG && key[1] < (1 << 30) && direct.get(key[0] as usize).is_some_and(|r| r[0] == key[1] && r[1] != 0) {
            direct_hits += 1;
        }
        if tag == RECORD_TAG && packed.get(key[0] as usize).and_then(|&word|crate::records::direct::decode(word,key[1])).is_some() {
            packed_hits += 1;
        }
    }
    Fixture { records, places, direct, packed, slot_keys, hint_hits, resolved, payload, direct_hits, packed_hits }
}

#[test]
#[ignore = "native GPU descriptor lookup benchmark"]
fn phase10_record_lookup_execution() {
    let host = super::super::host().expect("native D3D12 device");
    let device = &host.device;
    let standard = std::env::var_os("VICTORY_PHASE10_STANDARD").is_some_and(|v| v == "1");
    let blocks = if standard { 8 } else { 4 };
    let count = if standard { 1 << 16 } else { 1 << 12 };
    let groups = if standard { 2048u32 } else { 256u32 };
    assert!(count * 2 < RECORD_SLOTS as usize);
    // SAFETY: all bindings live through each completed fence; no descriptor
    // table or upload is mutated while a dispatch can access it.
    unsafe {
        let programs: Vec<Vec<u8>> = [s!("hashed"),s!("carried"),s!("hybrid"),s!("resolved"),s!("packed"),s!("hinted")].into_iter()
            .map(|entry| compile(HLSL, entry, s!("cs_5_1")).expect("lookup shader")).collect();
        let root: ID3D12RootSignature = device.CreateRootSignature(0,&programs[0]).unwrap();
        let psos: Vec<ID3D12PipelineState> = programs.iter().map(|code| device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        }).unwrap()).collect();
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() }).unwrap();
        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
        let list: ID3D12GraphicsCommandList = device.CreateCommandList(0,D3D12_COMMAND_LIST_TYPE_DIRECT,&allocator,None).unwrap();
        let fence: ID3D12Fence = device.CreateFence(0,D3D12_FENCE_FLAG_NONE).unwrap();
        let event = CreateEventW(None,false,false,None).unwrap();
        let frequency = queue.GetTimestampFrequency().unwrap();
        assert_ne!(frequency,0);
        let mut done = 0u64;
        let run = |done: &mut u64| {
            list.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
            *done += 1;
            queue.Signal(&fence,*done).unwrap();
            fence.SetEventOnCompletion(*done,event).unwrap();
            assert_eq!(WaitForSingleObject(event,INFINITE),windows::Win32::Foundation::WAIT_OBJECT_0);
            device.GetDeviceRemovedReason().unwrap();
            allocator.Reset().unwrap();
            list.Reset(&allocator,None).unwrap();
        };
        let local = |bytes: &[u8]| {
            let size = bytes.len() as u64;
            let (upload, ptr) = host.upload_buffer(size).unwrap();
            std::ptr::copy_nonoverlapping(bytes.as_ptr(),ptr,bytes.len());
            let buffer = host.uav_buffer(size).unwrap();
            list.CopyBufferRegion(&buffer,0,&upload,0,size);
            list.ResourceBarrier(&[transition(&buffer,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)]);
            (buffer,upload)
        };
        fn bytes<T>(v: &[T]) -> &[u8] {
            // SAFETY: fixture elements are initialized integer arrays only.
            unsafe { std::slice::from_raw_parts(v.as_ptr().cast(),std::mem::size_of_val(v)) }
        }
        let mut stamps: Option<ID3D12QueryHeap> = None;
        device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type:D3D12_QUERY_HEAP_TYPE_TIMESTAMP,Count:2,NodeMask:0 },&mut stamps).unwrap();
        let stamps = stamps.unwrap();
        let timing = host.read_back_buffer(16).unwrap();
        let words = groups as usize * 64;
        let size = (words * 4) as u64;
        let output = host.uav_buffer(size).unwrap();
        let readback = host.read_back_buffer(size).unwrap();
        let (initial,ptr) = host.upload_buffer(size).unwrap();
        std::ptr::write_bytes(ptr,0xA5,size as usize);

        for mixed in [false,true] {
            let fixture = fixture(count,mixed);
            assert!(fixture.direct_hits > 0);
            if mixed { assert!(fixture.direct_hits < count); }
            // Preserve the Phase 10 cost oracle; it excludes production leases/uploads.
            for sample in 0..blocks * 2 {
                let start = std::time::Instant::now();
                let resolved: Vec<u32> = fixture.records.iter().map(|record| {
                    if record[0] != RECORD_TAG { return 0; }
                    let probe = |offset: u32| {
                        let row = fixture.places[(offset / 16) as usize];
                        if row[0] == record[1] && row[1] == record[2] { row[2] } else { 0 }
                    };
                    (probe(record[4]) | probe(record[5])) & 0xFFFFF
                }).collect();
                let elapsed = start.elapsed().as_nanos();
                assert_eq!(resolved, fixture.resolved);
                println!("PHASE10_PREP mixed={mixed} count={count} sample={sample} cpu_ns={elapsed} bytes={} oracle=exact", count * 4);
            }
            let buffers = [
                local(bytes(&fixture.records)),local(bytes(&fixture.places)),local(bytes(&fixture.direct)),
                local(bytes(&fixture.resolved)),local(bytes(&fixture.payload))
            ];
            let packed_buffer = local(bytes(&fixture.packed));
            let hint_buffer = local(bytes(&fixture.slot_keys));
            assert!(fixture.hint_hits > 0);
            if mixed { assert!(fixture.hint_hits < count); } else { assert_eq!(fixture.hint_hits, count); }
            run(&mut done);
            for steps in [0u32,4,16] {
                for lane_mask in [0u32,63] {
                    if steps == 0 && lane_mask != 0 { continue; }
                    let mask = count as u32 - 1;
                    let expected: Vec<u32> = (0..words as u32).map(|id| {
                        if steps == 0 { return fixture.resolved[(id & mask) as usize]; }
                        let mut n = ((id/64).wrapping_mul(2654435761).wrapping_add((id%64 & lane_mask).wrapping_mul(4099))) & mask;
                        let mut acc = 0u32;
                        for _ in 0..steps {
                            let slot = fixture.resolved[n as usize];
                            let v = fixture.payload[slot as usize];
                            acc = (acc ^ v).wrapping_mul(16777619);
                            n = (v ^ n.wrapping_mul(1103515245).wrapping_add(12345)) & mask;
                        }
                        acc
                    }).collect();
                    let mut measure = |mode: usize| {
                        list.CopyBufferRegion(&output,0,&initial,0,size);
                        list.ResourceBarrier(&[transition(&output,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                        list.SetComputeRootSignature(&root);
                        list.SetPipelineState(&psos[mode]);
                        list.SetComputeRoot32BitConstants(0,3,[mask,steps,lane_mask].as_ptr().cast(),0);
                        for (i,(buffer,_)) in buffers.iter().enumerate() {
                            let buffer = if i == 2 && mode == 4 { &packed_buffer.0 } else if i == 2 && mode == 5 { &hint_buffer.0 } else { buffer };
                            list.SetComputeRootShaderResourceView(i as u32+1,buffer.GetGPUVirtualAddress());
                        }
                        list.SetComputeRootUnorderedAccessView(6,output.GetGPUVirtualAddress());
                        list.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0);
                        list.Dispatch(groups,1,1);
                        list.EndQuery(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,1);
                        list.ResolveQueryData(&stamps,D3D12_QUERY_TYPE_TIMESTAMP,0,2,&timing,0);
                        list.ResourceBarrier(&[transition(&output,D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE)]);
                        list.CopyBufferRegion(&readback,0,&output,0,size);
                        run(&mut done);
                        let mut ptr = std::ptr::null_mut();
                        timing.Map(0,None,Some(&mut ptr)).unwrap();
                        let ticks = std::slice::from_raw_parts(ptr.cast::<u64>(),2);
                        assert!(ticks[1] > ticks[0]);
                        let ns = (ticks[1]-ticks[0]) as f64 * 1e9/frequency as f64;
                        timing.Unmap(0,None);
                        readback.Map(0,None,Some(&mut ptr)).unwrap();
                        assert_eq!(std::slice::from_raw_parts(ptr.cast::<u32>(),words),expected.as_slice(),"lookup arm {mode}, mixed {mixed}, steps {steps}, lane_mask {lane_mask}");
                        readback.Unmap(0,None);
                        ns
                    };
                    if steps == 0 {
                        assert!(words >= count);
                        for mode in 0..6 {
                            measure(mode);
                            println!("PHASE10_SLOT_ORACLE mixed={mixed} count={count} mode={mode} oracle=exact");
                        }
                        continue;
                    }
                    for (a,b) in [(0usize,1usize),(1,2),(1,3),(1,4),(1,5)] {
                        measure(a); measure(b);
                        for block in 0..blocks {
                            let order = if block%2==0 {[a,b,b,a]} else {[b,a,a,b]};
                            for (position,mode) in order.into_iter().enumerate() {
                                let ns = measure(mode);
                                println!("PHASE10_RECORD base={a} cand={b} mixed={mixed} steps={steps} lane_mask={lane_mask} count={count} direct_hits={} packed_hits={} hint_hits={} block={block} pos={position} mode={mode} gpu_ns={ns:.1} oracle=exact",fixture.direct_hits,fixture.packed_hits,fixture.hint_hits);
                            }
                        }
                    }
                }
            }
        }
        let _ = windows::Win32::Foundation::CloseHandle(event);
    }
}
