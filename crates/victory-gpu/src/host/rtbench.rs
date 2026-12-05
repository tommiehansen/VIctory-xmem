//! What the walking programs' reads of title memory by address cost this
//! card, as the translator makes them (renderer port RT, part 2): a chase of
//! 64-byte nodes, each read in four loads of four dwords after a look in a
//! directory, through a raw view picked per lane (`NonUniformResourceIndex`)
//! or one the wave shares. Ignored by default; run it with
//! `cargo test -p victory-gpu --release --lib host::rtbench -- --ignored --nocapture`.
//! Needs `dxc.exe` of a Windows SDK (`VICTORY_DXC`, else the newest SDK's).

use super::*;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};

/// Nodes per copy (32 MiB of 64-byte nodes), copies, steps of each chase.
const NODES: u32 = 1 << 19;
const COPIES: u32 = 8;
const DEPTHS: [u32; 3] = [4, 16, 48];
/// Threads: a 1440p frame's pixels, a ray each.
const THREADS: u32 = 2560 * 1440;

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0), DescriptorTable(SRV(t0, numDescriptors=9)), UAV(u0), SRV(t9)"
cbuffer C : register(b0) { uint mode; uint steps; uint mask; uint spread; };
ByteAddressBuffer dir : register(t0);
ByteAddressBuffer nodes[8] : register(t1);
ByteAddressBuffer direct_nodes : register(t9);
RWByteAddressBuffer outb : register(u0);

uint4 node(uint copy, uint at, out uint4 b, out uint4 c, out uint4 d) {
    uint4 a;
    if (mode == 4) {
        a = direct_nodes.Load4(at); b = direct_nodes.Load4(at + 16); c = direct_nodes.Load4(at + 32); d = direct_nodes.Load4(at + 48);
    } else if (mode == 0) {
        a = nodes[0].Load4(at); b = nodes[0].Load4(at + 16); c = nodes[0].Load4(at + 32); d = nodes[0].Load4(at + 48);
    } else if (mode == 1) {
        a = nodes[NonUniformResourceIndex(copy)].Load4(at);
        b = nodes[NonUniformResourceIndex(copy)].Load4(at + 16);
        c = nodes[NonUniformResourceIndex(copy)].Load4(at + 32);
        d = nodes[NonUniformResourceIndex(copy)].Load4(at + 48);
    } else if (mode == 2) {
        // One loop for the node's four loads, a pass per copy the wave reads.
        a = 0; b = 0; c = 0; d = 0;
        [loop] for (;;) {
            uint first = WaveReadLaneFirst(copy);
            [branch] if (copy == first) {
                a = nodes[first].Load4(at); b = nodes[first].Load4(at + 16);
                c = nodes[first].Load4(at + 32); d = nodes[first].Load4(at + 48);
                break;
            }
        }
    } else {
        // The wave's own copy where all its lanes share it, else as mode 1.
        uint first = WaveReadLaneFirst(copy);
        [branch] if (WaveActiveAllTrue(copy == first)) {
            a = nodes[first].Load4(at); b = nodes[first].Load4(at + 16);
            c = nodes[first].Load4(at + 32); d = nodes[first].Load4(at + 48);
        } else {
            a = nodes[NonUniformResourceIndex(copy)].Load4(at);
            b = nodes[NonUniformResourceIndex(copy)].Load4(at + 16);
            c = nodes[NonUniformResourceIndex(copy)].Load4(at + 32);
            d = nodes[NonUniformResourceIndex(copy)].Load4(at + 48);
        }
    }
    return a;
}

[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint id : SV_DispatchThreadID) {
    // Neighbouring rays start near each other, as a frame's do.
    uint p = ((id >> 6) * 2654435761u + (id & 63) * 4099u) & mask;
    uint acc = 0;
    for (uint i = 0; i < steps; i++) {
        // The directory: the copy and the byte offset of the node's page.
        uint2 e = spread == 99 ? uint2(0, (p >> 10) * 1024 * 64) : dir.Load2((p >> 10) * 8);
        uint copy = e.x;
        if (spread != 0 && spread != 99) { copy = (copy + (id >> spread)) & 7; }
        uint at = e.y + (p & 1023) * 64;
        uint4 b, c, d;
        uint4 a = node(copy, at, b, c, d);
        acc += a.x ^ b.y ^ c.z ^ d.w;
        // The next node: near this one mostly, as a walk down a tree.
        p = (p * 1103515245u + 12345u + ((a.y ^ c.x) & 255)) & mask;
    }
    outb.Store(id * 4, acc);
}
"#;

fn dxc() -> Option<std::path::PathBuf> {
    if let Some(p) = std::env::var_os("VICTORY_DXC") {
        return Some(p.into());
    }
    let bin = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<_> = std::fs::read_dir(bin)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    versions.sort();
    versions
        .into_iter()
        .rev()
        .map(|v| v.join(r"x64\dxc.exe"))
        .find(|p| p.exists())
}

#[test]
#[ignore]
fn bench_title_memory_reads() {
    let Some(host) = super::host() else {
        println!(r#"{{"benchmark":"rt_guest_reads","status":"not_run","reason":"no_host_gpu"}}"#);
        return;
    };
    let Some(dxc) = dxc() else {
        println!(r#"{{"benchmark":"rt_guest_reads","status":"not_run","reason":"no_dxc"}}"#);
        return;
    };
    let dir = std::env::temp_dir().join(format!("victory-rtbench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("b.hlsl"), SOURCE).unwrap();
    let out = std::process::Command::new(&dxc)
        .args(["-T", "cs_6_0", "-E", "main", "-O3", "-Fo"])
        .arg(dir.join("b.cso"))
        .arg(dir.join("b.hlsl"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let code = std::fs::read(dir.join("b.cso")).unwrap();
    let device = &host.device;
    // SAFETY: plain object creation with valid descriptions; everything
    // outlives the lists run below.
    unsafe {
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &code).unwrap();
        let pso: ID3D12PipelineState = device
            .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE {
                    pShaderBytecode: code.as_ptr().cast(),
                    BytecodeLength: code.len(),
                },
                ..Default::default()
            })
            .unwrap();
        let queue: ID3D12CommandQueue = device
            .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..Default::default()
            })
            .unwrap();
        let allocator: ID3D12CommandAllocator = device
            .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)
            .unwrap();
        let list: ID3D12GraphicsCommandList = device
            .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
            .unwrap();
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let event = CreateEventW(None, false, false, None).unwrap();
        let frequency = queue.GetTimestampFrequency().unwrap() as f64;
        let mut done = 0u64;
        let run = |list: &ID3D12GraphicsCommandList, done: &mut u64| {
            list.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
            *done += 1;
            queue.Signal(&fence, *done).unwrap();
            fence.SetEventOnCompletion(*done, event).unwrap();
            assert_eq!(
                WaitForSingleObject(event, INFINITE),
                windows::Win32::Foundation::WAIT_OBJECT_0
            );
            allocator.Reset().unwrap();
            list.Reset(&allocator, None).unwrap();
        };
        // The directory: every page in copy 0 at its own place (so a copy
        // number the wave shares, as nodes of one structure are).
        let pages = NODES / 1024;
        let dir_bytes = u64::from(pages) * 8;
        let node_bytes = u64::from(NODES) * 64;
        let (up, up_ptr) = host.upload_buffer(dir_bytes + node_bytes).unwrap();
        let words = up_ptr.cast::<u32>();
        for page in 0..pages as usize {
            *words.add(2 * page) = 0;
            *words.add(2 * page + 1) = page as u32 * 1024 * 64;
        }
        let mut x = 0x1234_5678u32;
        for i in 0..(node_bytes / 4) as usize {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            *words.add((dir_bytes / 4) as usize + i) = x;
        }
        let directory = host.uav_buffer(dir_bytes).unwrap();
        let copies: Vec<ID3D12Resource> = (0..COPIES)
            .map(|_| host.uav_buffer(node_bytes).unwrap())
            .collect();
        let outb = host.uav_buffer(u64::from(THREADS) * 4).unwrap();
        list.CopyBufferRegion(&directory, 0, &up, 0, dir_bytes);
        for c in &copies {
            list.CopyBufferRegion(c, 0, &up, dir_bytes, node_bytes);
        }
        let mut barriers = vec![transition(
            &directory,
            D3D12_RESOURCE_STATE_COPY_DEST,
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
        )];
        barriers.extend(copies.iter().map(|c| {
            transition(
                c,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            )
        }));
        list.ResourceBarrier(&barriers);
        run(&list, &mut done);
        let heap: ID3D12DescriptorHeap = device
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 1 + COPIES,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })
            .unwrap();
        let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
            as usize;
        let start = heap.GetCPUDescriptorHandleForHeapStart();
        let bind = |copies: &[ID3D12Resource]| {
            for (i, (buffer, bytes)) in std::iter::once((&directory, dir_bytes))
                .chain(copies.iter().map(|c| (c, node_bytes)))
                .enumerate()
            {
                device.CreateShaderResourceView(
                    buffer,
                    Some(&D3D12_SHADER_RESOURCE_VIEW_DESC {
                        Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32_TYPELESS,
                        ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
                        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                            Buffer: D3D12_BUFFER_SRV {
                                FirstElement: 0,
                                NumElements: (bytes / 4) as u32,
                                StructureByteStride: 0,
                                Flags: D3D12_BUFFER_SRV_FLAG_RAW,
                            },
                        },
                    }),
                    D3D12_CPU_DESCRIPTOR_HANDLE {
                        ptr: start.ptr + i * step,
                    },
                );
            }
        };
        let mut stamps: Option<ID3D12QueryHeap> = None;
        device
            .CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC {
                    Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                    Count: 2,
                    NodeMask: 0,
                },
                &mut stamps,
            )
            .unwrap();
        let stamps = stamps.unwrap();
        let back = host.read_back_buffer(16).unwrap();
        let result_bytes = u64::from(THREADS) * 4;
        let results = host.read_back_buffer(result_bytes).unwrap();
        let mut time = |copies: &[ID3D12Resource],
                        mode: u32,
                        spread: u32,
                        steps: u32,
                        check: bool| {
            let begin = std::time::Instant::now();
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(&pso);
            list.SetDescriptorHeaps(&[Some(heap.clone())]);
            list.SetComputeRoot32BitConstants(
                0,
                4,
                [mode, steps, NODES - 1, spread].as_ptr().cast(),
                0,
            );
            list.SetComputeRootDescriptorTable(1, heap.GetGPUDescriptorHandleForHeapStart());
            list.SetComputeRootUnorderedAccessView(2, outb.GetGPUVirtualAddress());
            list.SetComputeRootShaderResourceView(3, copies[0].GetGPUVirtualAddress());
            let uav = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
            list.ResourceBarrier(&[transition(&outb, D3D12_RESOURCE_STATE_COMMON, uav)]);
            list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0);
            list.Dispatch(THREADS / 64, 1, 1);
            list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 1);
            list.ResolveQueryData(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &back, 0);
            if check {
                list.ResourceBarrier(&[transition(&outb, uav, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
                list.CopyBufferRegion(&results, 0, &outb, 0, result_bytes);
            }
            run(&list, &mut done);
            let host_ms = begin.elapsed().as_secs_f64() * 1e3;
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            let t = std::slice::from_raw_parts(data.cast::<u64>(), 2);
            let gpu_ms = (t[1] - t[0]) as f64 / frequency * 1e3;
            back.Unmap(0, None);
            (gpu_ms, host_ms)
        };
        let cases = [
            ("table_uniform", 0, 0),
            ("table_no_directory", 0, 99),
            ("root_address_no_directory", 4, 99),
            ("nonuniform_one_copy", 1, 0),
            ("waterfall_one_copy", 2, 0),
            ("guarded_uniform_one_copy", 3, 0),
            ("nonuniform_two_copies_per_group", 1, 5),
            ("waterfall_two_copies_per_group", 2, 5),
            ("nonuniform_eight_copies", 1, 1),
        ];
        let mut reference = Vec::new();
        for (place, buffers) in [
            ("default_local", copies),
            (
                "cpu_visible_l0",
                (0..COPIES)
                    .map(|_| {
                        let (buffer, data) = host.shared_buffer(node_bytes).unwrap();
                        std::ptr::copy_nonoverlapping(
                            up_ptr.add(dir_bytes as usize),
                            data,
                            node_bytes as usize,
                        );
                        buffer
                    })
                    .collect(),
            ),
        ] {
            // Previous dispatches are fenced before the descriptor table is reused.
            bind(&buffers);
            for (depth, &steps) in DEPTHS.iter().enumerate() {
                for (name, mode, spread) in cases {
                    time(&buffers, mode, spread, steps, true);
                    let mut data = std::ptr::null_mut();
                    results.Map(0, None, Some(&mut data)).unwrap();
                    let got = std::slice::from_raw_parts(data.cast::<u32>(), THREADS as usize);
                    if reference.len() == depth {
                        reference.push(got.to_vec());
                    } else {
                        assert!(
                            reference[depth] == got,
                            "output differs: {place}/{name}/{steps}"
                        );
                    }
                    results.Unmap(0, None);
                    for sample in 0..5 {
                        let (gpu_ms, host_ms) = time(&buffers, mode, spread, steps, false);
                        println!(
                            r#"{{"benchmark":"rt_guest_reads","status":"ok","placement":"{place}","case":"{name}","steps":{steps},"threads":{THREADS},"sample":{sample},"gpu_ms":{gpu_ms:.6},"host_elapsed_ms":{host_ms:.6}}}"#
                        );
                    }
                }
            }
        }
        let _ = windows::Win32::Foundation::CloseHandle(event);
    }
    let _ = std::fs::remove_dir_all(&dir);
}


// Independent dispatch families: compare actual GPU launch count, not just
// command recording overhead. Every lane has a CPU-derived reference value.
const FUSION_SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0), SRV(t0), SRV(t1), UAV(u0)"
cbuffer C : register(b0) { uint first_group; uint seed; uint steps; uint mask; };
ByteAddressBuffer params : register(t0);
ByteAddressBuffer input_data : register(t1);
RWByteAddressBuffer output_data : register(u0);

void work(uint first, uint salt, uint local_group, uint lane) {
    uint index = (first + local_group) * 64 + lane;
    uint p = (salt ^ (local_group * 4099u) ^ (lane * 2654435761u)) & mask;
    uint acc = salt;
    for (uint i = 0; i < steps; i++) {
        uint v = input_data.Load(p * 4);
        acc = (acc ^ v) * 16777619u;
        p = (v ^ (p * 1103515245u + 12345u)) & mask;
    }
    output_data.Store(index * 4, acc);
}

[RootSignature(RS)]
[numthreads(64, 1, 1)]
void separate(uint3 group : SV_GroupID, uint lane : SV_GroupIndex) {
    work(first_group, seed, group.x, lane);
}

[RootSignature(RS)]
[numthreads(64, 1, 1)]
void fused(uint3 group : SV_GroupID, uint lane : SV_GroupIndex) {
    uint4 p = params.Load4(group.x * 16);
    work(p.x, p.y, p.z, lane);
}
"#;

#[test]
#[ignore = "native GPU benchmark: independent dispatch fusion and memory placement"]
fn phase9_dispatch_fusion_and_memory() {
    use windows::core::s;
    let host = super::host().expect("native D3D12 device");
    let device = &host.device;
    let standard = std::env::var_os("VICTORY_PHASE9_STANDARD").is_some_and(|v| v == "1");
    let blocks = if standard { 8 } else { 4 };
    let sizes: &[u32] = if standard { &[128, 512, 3000] } else { &[32, 128] };
    let depths: &[u32] = if standard { &[4, 16, 48] } else { &[4, 16] };
    const INPUT_WORDS: usize = 1 << 20;
    const GUARD: usize = 16;
    const SENTINEL: u32 = 0x7f6a_5bc4;
    let mut random = 0xa561_2a93u32;
    let input: Vec<u32> = (0..INPUT_WORDS).map(|_| {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random
    }).collect();
    let input_bytes = (input.len() * 4) as u64;
    let mask = INPUT_WORDS as u32 - 1;

    // SAFETY: resources outlive every recording; the fence is completed before
    // CPU mappings, allocator resets and parameter or descriptor reuse.
    unsafe {
        let separate = compile(FUSION_SOURCE, s!("separate"), s!("cs_5_1")).expect("separate shader");
        let fused = compile(FUSION_SOURCE, s!("fused"), s!("cs_5_1")).expect("fused shader");
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &separate).unwrap();
        let pipelines: Vec<ID3D12PipelineState> = [&separate, &fused].into_iter().map(|code| {
            device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            }).unwrap()
        }).collect();
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default()
        }).unwrap();
        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
        let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).unwrap();
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let event = CreateEventW(None, false, false, None).unwrap();
        let frequency = queue.GetTimestampFrequency().unwrap();
        assert_ne!(frequency, 0);
        let mut done = 0u64;
        let run = |done: &mut u64| {
            list.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
            *done += 1;
            queue.Signal(&fence, *done).unwrap();
            fence.SetEventOnCompletion(*done, event).unwrap();
            assert_eq!(WaitForSingleObject(event, INFINITE), windows::Win32::Foundation::WAIT_OBJECT_0);
            device.GetDeviceRemovedReason().unwrap();
            allocator.Reset().unwrap();
            list.Reset(&allocator, None).unwrap();
        };
        let (upload, upload_ptr) = host.upload_buffer(input_bytes).expect("input upload");
        std::ptr::copy_nonoverlapping(input.as_ptr().cast::<u8>(), upload_ptr, input_bytes as usize);
        let (cpu_visible, visible_ptr) = host.shared_buffer(input_bytes).expect("CPU-visible L0 input");
        std::ptr::copy_nonoverlapping(input.as_ptr().cast::<u8>(), visible_ptr, input_bytes as usize);
        let local = host.uav_buffer(input_bytes).expect("default local input");
        list.CopyBufferRegion(&local, 0, &upload, 0, input_bytes);
        list.ResourceBarrier(&[transition(&local, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)]);
        run(&mut done);
        let mut stamps: Option<ID3D12QueryHeap> = None;
        device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {
            Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0
        }, &mut stamps).unwrap();
        let stamps = stamps.unwrap();
        let timing = host.read_back_buffer(16).unwrap();

        for &dispatches in sizes {
            let build_start = std::time::Instant::now();
            let mut rows = Vec::<[u32; 4]>::new();
            let mut commands = Vec::<(u32, u32, u32)>::new();
            for n in 0..dispatches {
                let groups = 1 + (n % 4);
                let first = rows.len() as u32;
                let seed = n.wrapping_mul(2654435761).wrapping_add(17);
                commands.push((first, seed, groups));
                for g in 0..groups {
                    rows.push([first, seed, g, 0]);
                }
            }
            let table_build_ns = build_start.elapsed().as_nanos();
            let total_groups = rows.len() as u32;
            assert!(total_groups <= 65535);
            let words = rows.len() * 64 + GUARD;
            let bytes = (words * 4) as u64;
            let (params, params_ptr) = host.upload_buffer((rows.len() * 16) as u64).unwrap();
            std::ptr::copy_nonoverlapping(rows.as_ptr().cast::<u8>(), params_ptr, rows.len() * 16);
            let (initial, initial_ptr) = host.upload_buffer(bytes).unwrap();
            std::slice::from_raw_parts_mut(initial_ptr.cast::<u32>(), words).fill(SENTINEL);
            let output = host.uav_buffer(bytes).unwrap();
            let readback = host.read_back_buffer(bytes).unwrap();
            for &steps in depths {
                let mut expected = Vec::with_capacity(words);
                for &[_, seed, local_group, _] in &rows {
                    for lane in 0..64u32 {
                        let mut p = (seed ^ local_group.wrapping_mul(4099) ^ lane.wrapping_mul(2654435761)) & mask;
                        let mut acc = seed;
                        for _ in 0..steps {
                            let v = input[p as usize];
                            acc = (acc ^ v).wrapping_mul(16777619);
                            p = (v ^ p.wrapping_mul(1103515245).wrapping_add(12345)) & mask;
                        }
                        expected.push(acc);
                    }
                }
                expected.resize(words, SENTINEL);
                let mut measure = |arm: usize| {
                    let is_fused = arm & 1 != 0;
                    let data = if arm & 2 != 0 { &cpu_visible } else { &local };
                    // Reinitialize every byte to detect dropped groups and out-of-bounds writes.
                    list.CopyBufferRegion(&output, 0, &initial, 0, bytes);
                    list.ResourceBarrier(&[transition(&output, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
                    let cpu_start = std::time::Instant::now();
                    list.SetComputeRootSignature(&root);
                    list.SetPipelineState(&pipelines[usize::from(is_fused)]);
                    list.SetComputeRootShaderResourceView(1, params.GetGPUVirtualAddress());
                    list.SetComputeRootShaderResourceView(2, data.GetGPUVirtualAddress());
                    list.SetComputeRootUnorderedAccessView(3, output.GetGPUVirtualAddress());
                    list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                    if is_fused {
                        list.SetComputeRoot32BitConstants(0, 4, [0u32, 0, steps, mask].as_ptr().cast(), 0);
                        list.Dispatch(total_groups, 1, 1);
                    } else {
                        for &(first, seed, groups) in &commands {
                            list.SetComputeRoot32BitConstants(0, 4, [first, seed, steps, mask].as_ptr().cast(), 0);
                            list.Dispatch(groups, 1, 1);
                        }
                    }
                    list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                    let record_ns = cpu_start.elapsed().as_nanos();
                    list.ResolveQueryData(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &timing, 0);
                    list.ResourceBarrier(&[transition(&output, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
                    list.CopyBufferRegion(&readback, 0, &output, 0, bytes);
                    let submit = std::time::Instant::now();
                    run(&mut done);
                    let submit_ns = submit.elapsed().as_nanos();
                    let mut ptr = std::ptr::null_mut();
                    timing.Map(0, None, Some(&mut ptr)).unwrap();
                    let ticks = std::slice::from_raw_parts(ptr.cast::<u64>(), 2);
                    assert!(ticks[1] > ticks[0], "invalid GPU timestamps");
                    let gpu_ns = (ticks[1] - ticks[0]) as f64 * 1e9 / frequency as f64;
                    timing.Unmap(0, None);
                    readback.Map(0, None, Some(&mut ptr)).unwrap();
                    assert_eq!(std::slice::from_raw_parts(ptr.cast::<u32>(), words), expected.as_slice(), "output mismatch, arm {arm}");
                    readback.Unmap(0, None);
                    (gpu_ns, record_ns, submit_ns)
                };
                for (pair, a, b) in [("fusion_local", 0, 1), ("fusion_l0", 2, 3), ("placement_separate", 2, 0), ("placement_fused", 3, 1)] {
                    // Same resources and PSOs are warm before alternating samples.
                    measure(a);
                    measure(b);
                    for block in 0..blocks {
                        let order = if block % 2 == 0 { [a, b, b, a] } else { [b, a, a, b] };
                        for (position, arm) in order.into_iter().enumerate() {
                            let (gpu_ns, record_ns, submit_ns) = measure(arm);
                            let launches = if arm & 1 != 0 { 1 } else { dispatches };
                            println!("PHASE9_GPU pair={pair} dispatches={dispatches} groups={total_groups} steps={steps} block={block} position={position} arm={arm} launches={launches} gpu_ns={gpu_ns:.1} record_ns={record_ns} submit_ns={submit_ns} table_build_ns={table_build_ns} table_bytes={} oracle=exact", rows.len() * 16);
                        }
                    }
                }
            }
        }
        let _ = windows::Win32::Foundation::CloseHandle(event);
    }
}
