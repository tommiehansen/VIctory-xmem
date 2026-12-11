use super::{IndexView, State, VertexView};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_SAMPLE_DESC};
use windows::core::s;
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

struct Arm {
    memory: usize,
    count: usize,
    visible: bool,
    epoch: u32,
    expected: Vec<u32>,
}

impl Arm {
    fn new(count: usize, visible: bool) -> Self {
        let bytes = (count * 34).next_multiple_of(64 << 10);
        let memory = unsafe {
            VirtualAlloc(std::ptr::null(), bytes, MEM_COMMIT | MEM_RESERVE | 0x20_0000, PAGE_READWRITE) as usize
        };
        assert_ne!(memory, 0);
        assert!(!crate::um::covers(memory as u64, bytes as u64));
        crate::shadow::register(memory, memory as u64, bytes as u64);
        let mut arm = Self { memory, count, visible, epoch: 0, expected: vec![0; count] };
        for i in 0..count {
            unsafe { ((memory + count * 32) as *mut u16).add(i).write((count - 1 - i) as u16); }
        }
        arm.rewrite("full");
        arm
    }

    fn rewrite(&mut self, phase: &str) {
        if phase == "warm" || phase == "cold" { return; }
        self.epoch += 1;
        let step = if phase == "sparse" { 1024 } else { 1 };
        for i in (0..self.count).step_by(step) {
            let value = (i as u32 + 1) * 131 + self.epoch * 17;
            for k in 0..8 {
                unsafe { (self.memory as *mut u32).add(i * 8 + k).write(value + k as u32 * 3); }
            }
            self.expected[i] = value * 8 + 84;
        }
    }
}

impl Drop for Arm {
    fn drop(&mut self) {
        crate::shadow::unregister(self.memory, self.memory as u64);
        // keep watched address space until process exit, as in the original fixture
    }
}

#[test]
#[ignore = "physical paired geometry diagnostic; run explicitly"]
fn paired_ordinary_geometry_timeline() {
    run_pairs(24, &[1024, 16384]);
}

#[test]
fn paired_ordinary_geometry_exact_smoke() {
    run_pairs(1, &[1024]);
}

fn run_pairs(pairs: usize, counts: &[usize]) {
    let host = crate::host::host().expect("D3D12 host required");
        let samples = DXGI_SAMPLE_DESC { Count: 1, Quality: 0 };
        let resource = |kind, desc: &D3D12_RESOURCE_DESC, state| {
            let heap = D3D12_HEAP_PROPERTIES { Type: kind, ..Default::default() };
            let mut made: Option<ID3D12Resource> = None;
            unsafe {
                host.device.CreateCommittedResource(
                    &heap, D3D12_HEAP_FLAG_NONE, desc, state, None, &mut made
                ).unwrap();
            }
            made.unwrap()
        };
        let format = DXGI_FORMAT(42); // R32_UINT
        let target = resource(D3D12_HEAP_TYPE_DEFAULT, &D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: 128, Height: 128, DepthOrArraySize: 1, MipLevels: 1,
            Format: format, SampleDesc: samples,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, ..Default::default()
        }, D3D12_RESOURCE_STATE_RENDER_TARGET);
        const PIXEL_BYTES: usize = 128 * 128 * 4;
        const BYTES: usize = PIXEL_BYTES + 32;
        let back = resource(D3D12_HEAP_TYPE_READBACK, &D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: BYTES as u64, Height: 1, DepthOrArraySize: 1, MipLevels: 1,
            SampleDesc: samples, Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        }, D3D12_RESOURCE_STATE_COPY_DEST);

        const SOURCE: &str = r#"
#define RS "RootFlags(ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT)"
struct Out { float4 position : SV_Position; nointerpolation uint value : VALUE; };
[RootSignature(RS)]
Out corner(uint i : SV_VertexID, uint4 a : DATA0, uint4 b : DATA1) {
    Out o;
    float x = float(i & 127) + 0.5;
    float y = float(i >> 7) + 0.5;
    o.position = float4(x / 64.0 - 1.0, 1.0 - y / 64.0, 0.0, 1.0);
    o.value = a.x+a.y+a.z+a.w+b.x+b.y+b.z+b.w;
    return o;
}
uint lit(Out o) : SV_Target { return o.value; }
"#;
        let vs = crate::host::compile(SOURCE, s!("corner"), s!("vs_5_1")).unwrap();
        let ps = crate::host::compile(SOURCE, s!("lit"), s!("ps_5_1")).unwrap();
        let code = |bytes: &[u8]| D3D12_SHADER_BYTECODE {
            pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len(),
        };
        let input = [0u32, 1].map(|i| D3D12_INPUT_ELEMENT_DESC {
            SemanticName: s!("DATA"), SemanticIndex: i, Format: DXGI_FORMAT(3),
            InputSlot: 0, AlignedByteOffset: i * 16,
            InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        });
        let mut blend = D3D12_BLEND_DESC::default();
        blend.RenderTarget[0].RenderTargetWriteMask = 0xf;
        let mut formats = [DXGI_FORMAT(0); 8];
        formats[0] = format;
        let (signature, pipeline) = unsafe {
            let signature: ID3D12RootSignature = host.device.CreateRootSignature(0, &vs[..]).unwrap();
            let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&signature),
                VS: code(&vs[..]), PS: code(&ps[..]),
                InputLayout: D3D12_INPUT_LAYOUT_DESC {
                    pInputElementDescs: input.as_ptr(), NumElements: input.len() as u32,
                },
                BlendState: blend, SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE,
                    DepthClipEnable: true.into(), ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT,
                NumRenderTargets: 1, RTVFormats: formats, SampleDesc: samples,
                ..Default::default()
            };
            let pipeline: ID3D12PipelineState = host.device.CreateGraphicsPipelineState(&desc).unwrap();
            (signature, pipeline)
        };
        let colour = host.rtv(Some(&target), None);
        let mut query = None;
        unsafe {
            host.device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC {
                    Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 10, NodeMask: 0,
                }, &mut query
            ).unwrap();
        }
        let query: ID3D12QueryHeap = query.unwrap();
        let frequency = host.geometry_timestamp_frequency();
        assert_ne!(frequency, 0);

    let mut sample = |arm: &mut Arm, phase: &str, pair: usize, leg: usize, family: &str| {
        let wall = std::time::Instant::now();
        let write_start = std::time::Instant::now();
        arm.rewrite(phase);
        let write_ns = write_start.elapsed().as_nanos();
        let recording = std::time::Instant::now();
        let list = host.new_list().unwrap();
        let l = &list.list;
        unsafe {
            l.SetGraphicsRootSignature(&signature);
            l.SetPipelineState(&pipeline);
            l.OMSetRenderTargets(1, Some(&colour), false, None);
            l.RSSetViewports(&[D3D12_VIEWPORT {
                TopLeftX: 0.0, TopLeftY: 0.0, Width: 128.0, Height: 128.0,
                MinDepth: 0.0, MaxDepth: 1.0,
            }]);
            l.RSSetScissorRects(&[RECT { left: 0, top: 0, right: 128, bottom: 128 }]);
            l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(1));
            l.ClearRenderTargetView(colour, &[0.0; 4], None);
        }
        let mut state = State::default();
        state.set_vertex_buffers(0, &[VertexView {
            address: arm.memory as u64, size: (arm.count * 32) as u32, stride: 32,
        }]);
        state.set_index_buffer(Some(&IndexView {
            address: (arm.memory + arm.count * 32) as u64, size: (arm.count * 2) as u32, format: 57,
        }));
        let started = std::time::Instant::now();
        let bound = if arm.visible {
            crate::shadow::geometry_host_visible_only(|| state.prepare_geometry(&list, 1, true))
        } else {
            state.prepare_geometry(&list, 1, true)
        };
        let bind_ns = started.elapsed().as_nanos();
        assert!(bound);
        let vertex = state.geometry_vertex[0];
        let index = state.geometry_index;
        let backing = if arm.visible { "two-sided-host-visible" } else { "two-sided-device-local" };
        assert_eq!(vertex.backing, backing);
        assert_eq!(index.backing, backing);
        assert_eq!(vertex.bound, (arm.count * 32) as u32);
        assert_eq!(index.bound, (arm.count * 2) as u32);
        assert_eq!(vertex.address, arm.memory as u64);
        assert_eq!(index.gpu, vertex.gpu + (arm.count * 32) as u64);
        unsafe {
            l.EndQuery(&query, D3D12_QUERY_TYPE_TIMESTAMP, 0);
            l.DrawIndexedInstanced(arm.count as u32, 1, 0, 0, 0);
            l.EndQuery(&query, D3D12_QUERY_TYPE_TIMESTAMP, 1);
            l.ResourceBarrier(&[crate::host::transition(
                &target, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_SOURCE
            )]);
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&target),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&back),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: format, Width: 128, Height: 128, Depth: 1, RowPitch: 512,
                        },
                    },
                },
            };
            l.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            l.ResourceBarrier(&[crate::host::transition(
                &target, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_RENDER_TARGET
            )]);
            l.ResolveQueryData(&query, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &back, PIXEL_BYTES as u64);
        }
        list.close();
        let record_ns = recording.elapsed().as_nanos();
        let submit_start = std::time::Instant::now();
        let trace = host.execute_geometry_trace(&list, &query, &back, (PIXEL_BYTES + 16) as u64);
        let submit_ns = submit_start.elapsed().as_nanos();
        let wall_ns = wall.elapsed().as_nanos();
        if phase == "full" || phase == "sparse" || phase == "cold" {
            assert!(trace.bytes > 0 && trace.ranges > 0 && trace.copies == 1, "actual dirty upload required");
        }
        let mut mapped = std::ptr::null_mut();
        let (draw_ns, upload_ns) = unsafe {
            back.Map(0, Some(&D3D12_RANGE { Begin: 0, End: BYTES }), Some(&mut mapped)).unwrap();
            let bytes = std::slice::from_raw_parts(mapped.cast::<u8>(), BYTES);
            for (i, chunk) in bytes[..PIXEL_BYTES].chunks_exact(4).enumerate() {
                let actual = u32::from_le_bytes(chunk.try_into().unwrap());
                let expected = arm.expected.get(i).copied().unwrap_or(0);
                assert_eq!(actual, expected, "phase={phase} vertex={i} backing={backing}");
            }
            let tick = |i: usize| u64::from_le_bytes(bytes[PIXEL_BYTES + i * 8..PIXEL_BYTES + (i + 1) * 8].try_into().unwrap());
            let start = tick(0);
            let end = tick(1);
            assert!(start > 0 && end >= start);
            let upload_ns = if trace.copies != 0 {
                let up_start = tick(2);
                let up_end = tick(3);
                assert!(up_start > 0 && up_end >= up_start && up_end <= start);
                (up_end - up_start) as u128 * 1_000_000_000 / frequency as u128
            } else { 0 };
            let draw_ns = (end - start) as u128 * 1_000_000_000 / frequency as u128;
            back.Unmap(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }));
            (draw_ns, upload_ns)
        };
        drop(list);
        println!("IA_PAIR count={} phase={phase} family={family} pair={pair} leg={leg} backing={backing} exact=16384 bytes={} ranges={} copies={} write_ns={write_ns} bind_ns={bind_ns} record_ns={record_ns} refresh_ns={} prepare_ns={} card_record_ns={} submit_ns={submit_ns} wall_ns={wall_ns} draw_ns={draw_ns} upload_ns={upload_ns}",
            arm.count, trace.bytes, trace.ranges, trace.copies, trace.refresh_ns, trace.card_prepare_ns, trace.card_record_ns);
    };
    for &count in counts {
        for phase in ["warm", "full", "sparse", "cold"] {
            let mut arms = [Arm::new(count, false), Arm::new(count, true), Arm::new(count, false)];
            // settle lazy pipeline/driver/first backing allocations before timed pairs
            for (leg, arm) in arms.iter_mut().enumerate() {
                sample(arm, "cold", 0, leg, "warmup");
            }
            let blocks = if phase == "cold" { pairs.min(4) } else { pairs };
            for pair in 0..blocks {
                for (family, second) in [("ab", 1usize), ("aa", 2usize)] {
                    let order = if pair % 2 == 0 { [0, second, second, 0] } else { [second, 0, 0, second] };
                    for (leg, &slot) in order.iter().enumerate() {
                        if phase == "cold" {
                            let mut fresh = Arm::new(count, slot == 1);
                            sample(&mut fresh, phase, pair, leg, family);
                        } else {
                            sample(&mut arms[slot], phase, pair, leg, family);
                        }
                    }
                }
            }
        }
    }
}
