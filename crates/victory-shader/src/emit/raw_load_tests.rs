//! Byte and half loads through a root SRV, including a half at byte 3.

use super::host::{Dispatch, Host, Root, View};
use super::{HostShader, lower, validator};
use crate::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};
use crate::{io, ir, resource, structure};

/// Each lane reads at its lane number. The result is written to its own
/// dword in a raw UAV. The root SRV supplies bytes with both signs.
fn shader(op: u32, wave64: bool) -> HostShader {
    let words = [
        0xBE85_0380, // s_mov_b32 s5, 0: the output table at s4
        0xF408_0202,
        0xFA00_0000, // s_load_dwordx4 s[8:11], s[4:5], 0
        0x3404_0082, // v_lshlrev_b32 v2, 2, v0: output byte
        0xDC00_8000 | op << 18,
        0x0106_0000, // global_load_* v1, v0, s[6:7]
        0xBF8C_0070, // s_waitcnt vmcnt(0) lgkmcnt(0)
        0xE070_1000,
        0x8002_0102, // buffer_store_dword v1, v2, s[8:11], 0 offen
        0xBF81_0000, // s_endpgm
    ];
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64,
        vgprs: 3,
        layout: vec![
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
            RootParam {
                root: RootType::Descriptor,
                table_offset_dwords: 0,
                sgprs: 2,
                base_register: 0,
                user_data: 6,
                slot: 2,
            },
        ],
        used: vec![
            UsedResource {
                kind: ResourceType::Uav,
                root: RootType::Table,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 0,
                dwords: 4,
                user_data: 4,
                slot: 1,
            },
            UsedResource {
                kind: ResourceType::Srv,
                root: RootType::Descriptor,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 1,
                dwords: 4,
                user_data: 6,
                slot: 2,
            },
        ],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 8 << 1,
            threads: [if wave64 { 64 } else { 32 }, 1, 1],
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("IR");
    let st = structure::structure(&p).expect("structure");
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resources");
    let io = io::raise(&p, &native).expect("IO");
    let l = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
    })
    .expect("lower");
    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: l.dxil,
        user_data: l.user_data,
        samplers: l.samplers,
        static_samplers: Vec::new(),
        root_cbvs: l.root_cbvs,
        root_srvs: l.root_srvs,
        root_uavs: l.root_uavs,
        root_indexed_views: res.root_indexed_views,
        half_views: l.half_views,
    };
    // The root SRV in slot 2, and at most the slot-stride table beside it
    // (`SLOT_STRIDES`: the runtime stride a raw view's dword 1 is read from
    // since shortcut 3 went behind VICTORY_ASSUME_DESCRIPTOR_STRIDE); never
    // a title-memory lookup.
    assert!(
        shader.root_srvs.contains(&2)
            && shader
                .root_srvs
                .iter()
                .all(|&s| s == 2 || s == super::shader::SLOT_STRIDES),
        "exercise the root SRV, not a title-memory lookup: {:?}",
        shader.root_srvs
    );
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        v.validate(&mut shader.dxil.clone())
            .expect("DXIL validation");
    }
    shader
}

#[test]
fn global_subdword_loads_read_all_bytes_and_extend_the_sign() {
    let _one = super::valu_tests::ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    // Distinct bytes, including negative signed bytes and halves. Enough
    // padding for the last lane's second byte in either wave size.
    let bytes: Vec<u8> = (0..128).map(|i| (i * 37 + 131) as u8).collect();
    let data: Vec<u32> = bytes
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    let mut ran = 0;
    for (label, warp) in [("hardware", false), ("warp", true)] {
        let Ok(host) = Host::new(warp) else { continue };
        // DXVK can answer a WARP request with a hardware adapter. Record
        // the actual device rather than calling that software validation.
        println!("{label} request uses {:?}", host.adapter_name());
        for wave64 in [false, true] {
            let lanes = if wave64 { 64 } else { 32 };
            for (op, width, signed) in
                [(8, 8, false), (9, 8, true), (10, 16, false), (11, 16, true)]
            {
                let shader = shader(op, wave64);
                let (root, pso) = host.compute_pipeline(&shader).expect("pipeline");
                let ud = vec![0u32; shader.user_data_dwords() as usize];
                let out = host
                    .dispatch(
                        &root,
                        &pso,
                        &Dispatch {
                            roots: vec![
                                (0, Root::Constants(ud)),
                                (
                                    1,
                                    Root::View {
                                        srv: true,
                                        data: data.clone(),
                                    },
                                ),
                            ],
                            views: &[View::RawUav(lanes)],
                            samplers: &[],
                            groups: [1, 1, 1],
                        },
                    )
                    .expect("dispatch");
                let want: Vec<u32> = (0..lanes as usize)
                    .map(|i| match (width, signed) {
                        (8, false) => u32::from(bytes[i]),
                        (8, true) => (bytes[i] as i8 as i32) as u32,
                        (16, false) => u32::from(u16::from_le_bytes([bytes[i], bytes[i + 1]])),
                        (16, true) => {
                            i32::from(i16::from_le_bytes([bytes[i], bytes[i + 1]])) as u32
                        }
                        _ => unreachable!(),
                    })
                    .collect();
                assert_eq!(
                    out[0], want,
                    "{label}, wave64={wave64}, width={width}, signed={signed}"
                );
                println!(
                    "{label}: wave64={wave64}, width={width}, signed={signed}: {lanes} lanes passed"
                );
                ran += 1;
            }
        }
    }
    assert!(
        ran >= 8,
        "neither hardware nor WARP exercised all load forms"
    );
}
// Distinct from the independent-load pressure corpus: each record's first
// loaded dword determines the next record's offset. Diagnostic only.
fn dependent_record_shader(count: u32, wave64: bool) -> HostShader {
    use super::shader::{RECORDS_COPY_HERE, RECORDS_VSHARP_HERE};
    assert!(!RECORDS_VSHARP_HERE.get().unwrap_or(false));
    let mut words = vec![0xBE85_0380u32, 0xF408_0302, 0xFA00_0020,
        0x7E04_0206, 0x3404_0489];
    for n in 0..count {
        words.extend([0xF408_0202, 0xFA00_0000 | (32 * (2 + n))]);
        // s0 is the preceding record's first result and the next byte offset.
        words.extend([0xF428_0004, 0, 0xBF8C_C07F]);
        for k in 0..4 {
            words.extend([0x7E00_0000 | (1 << 17) | (1 << 9) | k,
                0xE070_1000 | (16 * n + 4 * k), 0x8003_0102]);
        }
    }
    words.push(0xBF81_0000);
    let table = |kind, at| UsedResource {
        kind, root: RootType::Table, table_offset_dwords: at, lower_bound: 0,
        stride: 4, dwords: 4, user_data: 4, slot: 1,
    };
    let native = NativeProgram {
        stage: HwStage::Cs, wave64, vgprs: 4,
        layout: vec![
            RootParam { root: RootType::Constants, table_offset_dwords: 0,
                sgprs: 4, base_register: 0, user_data: 0, slot: 0 },
            RootParam { root: RootType::Table, table_offset_dwords: 0,
                sgprs: 1, base_register: 0, user_data: 4, slot: 1 },
        ],
        used: (0..count).map(|n| table(ResourceType::Srv, 8 * (2 + n)))
            .chain([table(ResourceType::Uav, 8)]).collect(),
        io: StageIo::Cs(ComputeIo { rsrc2: (6 << 1) | (1 << 7), threads: [1, 1, 1] }),
        code: words.into_iter().flat_map(u32::to_le_bytes).collect(),
    };
    let p = ir::build(&native.code, wave64, native.vgprs).expect("native IR");
    let st = structure::structure(&p).expect("structure");
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resources");
    let io = io::raise(&p, &native).expect("IO");
    let l = lower::lower(&lower::Parts {
        native: &native, p: &p, st: &st, io: &io, res: &res,
        inputs: vec![], outputs: vec![], prims: vec![], mesh_stride: 0,
    }).expect("dependent record lowering");
    assert_eq!(l.record_ranges.0, 0);
    assert!(l.record_ranges.1 >= count + 1, "record activation: {:?}", l.record_ranges);
    println!("DEPENDENT_RECORD_LOWER count={count} wave64={wave64} copy={:?} ranges={:?}",
        RECORDS_COPY_HERE.get(), l.record_ranges);
    let mut dxil = l.dxil;
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        v.validate(&mut dxil).expect("DXIL validation");
    }
    HostShader { stage: HwStage::Cs, dxil, user_data: l.user_data, samplers: l.samplers,
        static_samplers: vec![], root_cbvs: l.root_cbvs, root_srvs: l.root_srvs,
        root_uavs: l.root_uavs, root_indexed_views: res.root_indexed_views, half_views: l.half_views }
}

#[test]
#[ignore = "explicit dependent record diagnostic; no timing claim"]
fn dependent_record_chain_diagnostic() {
    use super::host::Stride;
    use super::shader::{RECORDS_HERE, CARRY_RANGES_HERE, RECORDS_COPY_HERE,
        RECORDS_VSHARP_HERE, RECORDS_TSHARP_HERE, RECORD_TAG, RECORDS_SPACE,
        RECORDS_CHUNKS, record_range_words};
    let _one = super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let physical = std::env::var("DEV2_PRESSURE_AMD").as_deref() == Ok("1");
    let host = Host::new(!physical).expect("required host adapter");
    let adapter = host.adapter_name().expect("adapter name");
    if physical { assert!(adapter.contains("9060"), "{adapter}"); }
    println!("DEPENDENT_RECORD_ADAPTER physical={physical} name={adapter}");
    RECORDS_HERE.set(Some(1));
    CARRY_RANGES_HERE.set(Some(true));
    RECORDS_VSHARP_HERE.set(Some(false));
    RECORDS_TSHARP_HERE.set(Some(false));
    let mut exact = 0usize;
    for copy in [false, true] {
        RECORDS_COPY_HERE.set(Some(copy));
        for wave64 in [false, true] {
            for count in [4u32, 16] {
                let cs = dependent_record_shader(count, wave64);
                println!("DEPENDENT_RECORD_PIPELINE_BEGIN copy={copy} wave64={wave64} count={count}");
                let (root, pso) = host.compute_pipeline(&cs).expect("dependent record pipeline");
                println!("DEPENDENT_RECORD_PIPELINE_END copy={copy} wave64={wave64} count={count}");
                for groups in [1u32, 2] {
                    let mut data = vec![0u32; 1024];
                    let mut record = |index: usize, first: u32, start: u64, len: u32| {
                        let (mut tail, high) = record_range_words(first, 0, start, len);
                        if copy { tail[2] = 1 + (tail[2] & (RECORDS_CHUNKS - 1)); }
                        let at = index * 8;
                        data[at..at + 4].copy_from_slice(&[RECORD_TAG, first, 0, high]);
                        data[at + 4..at + 8].copy_from_slice(&tail);
                    };
                    record(1, 1, u64::from(RECORDS_SPACE), groups * 128 * 4);
                    for n in 0..count {
                        record(2 + n as usize, 2 + n, u64::from(RECORDS_SPACE + 1024 + 32 * n), 32);
                    }
                    for n in 0..count as usize {
                        let at = 256 + n * 8;
                        for j in 0..8 {
                            data[at + j] = ((at + j) as u32).wrapping_mul(0xB529_7A4D) ^ 0x1234_5678;
                        }
                        for (k, j) in [0usize, 4, 6].into_iter().enumerate() {
                            data[at + j] = [0u32, 16, 24, 32][(n + k + 1) % 4];
                        }
                    }
                    let views: Vec<_> = (0..=1 + RECORDS_CHUNKS).map(|i| match i {
                        1 => View::Buffer { data: &data, stride: Stride::Raw },
                        i if i == 1 + RECORDS_CHUNKS => View::RawUav(groups * 128),
                        _ => View::NullTexture,
                    }).collect();
                    for start in [0u32, 16, 24, 32] {
                        let out = host.dispatch(&root, &pso, &Dispatch {
                            roots: vec![(0, Root::Constants(vec![start, 0, 0, 0, 0]))],
                            views: &views, samplers: &[], groups: [groups, 1, 1],
                        }).expect("dependent record dispatch");
                        for g in 0..groups as usize {
                            let mut offset = start;
                            for n in 0..count as usize {
                                let expected: [u32; 4] = std::array::from_fn(|k| {
                                    let j = offset as usize / 4 + k;
                                    if j < 8 { data[256 + n * 8 + j] } else { 0 }
                                });
                                for k in 0..4 {
                                    assert_eq!(out[0][g * 128 + n * 4 + k], expected[k],
                                        "copy={copy} wave64={wave64} start={start} group={g} record={n} word={k}");
                                    exact += 1;
                                }
                                offset = expected[0];
                            }
                        }
                    }
                }
            }
        }
    }
    RECORDS_TSHARP_HERE.set(None);
    RECORDS_VSHARP_HERE.set(None);
    RECORDS_COPY_HERE.set(None);
    CARRY_RANGES_HERE.set(None);
    RECORDS_HERE.set(None);
    assert_eq!(exact, 3840);
    println!("DEPENDENT_RECORD_EXACT {exact}");
}

