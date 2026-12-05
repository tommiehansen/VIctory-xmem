// Exact fixture builders copied from benchmark revision b07a5a6bf35fae41b55209bcfd55d6ffeb0e568b.
// Only the example is injected; the production translator remains at the pinned revision.
use std::{fs, path::PathBuf};
use victory_shader::{dxbc::{self, FourCC}, RootType};

fn build_fspx_compute_container(
    words: &[u32],
    user_sgprs: u8,
    wave64: bool,
    table_sgpr: Option<u8>,
    srv_table_offset_dwords: Option<u32>,
    uav_table_offset_dwords: Option<u32>,
    sampler_sgpr: Option<u8>,
) -> Vec<u8> {
    build_fspx_compute_container_full(
        words,
        user_sgprs,
        wave64,
        table_sgpr,
        srv_table_offset_dwords,
        uav_table_offset_dwords,
        sampler_sgpr,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_fspx_compute_container_full(
    words: &[u32],
    user_sgprs: u8,
    wave64: bool,
    table_sgpr: Option<u8>,
    srv_table_offset_dwords: Option<u32>,
    uav_table_offset_dwords: Option<u32>,
    sampler_sgpr: Option<u8>,
    root_constants: Option<(u8, u8)>,
) -> Vec<u8> {
    build_fspx_compute_with_root_uav(
        words, user_sgprs, wave64, table_sgpr, srv_table_offset_dwords,
        uav_table_offset_dwords, sampler_sgpr, root_constants, None, false,
    )
}

#[allow(clippy::too_many_arguments)]
fn build_fspx_compute_with_root_uav(
    words: &[u32],
    user_sgprs: u8,
    wave64: bool,
    table_sgpr: Option<u8>,
    srv_table_offset_dwords: Option<u32>,
    uav_table_offset_dwords: Option<u32>,
    sampler_sgpr: Option<u8>,
    root_constants: Option<(u8, u8)>,
    root_uav: Option<u8>,
    group_id_x: bool,
) -> Vec<u8> {
    const FSPX_VERSION: u32 = 1;
    const FSPX_HEADER: usize = 0x10;
    const FSPX_PACKET: u32 = 0;
    const FSPX_CODE: u32 = 6;
    const FSPX_METADATA: u32 = 7;
    const FSPX_ROOT_FLAGS: u32 = 0x7F;
    const PACKET_THREADS: usize = 0x0c;
    const PACKET_FLAGS: usize = 0x12;
    const PACKET_WAVE32: u16 = 1 << 4;
    const PACKET_RSRC1: usize = 0x14;
    const PACKET_RSRC2: usize = 0x18;
    const FSPX_RECORDS: usize = 0x18;
    const FSPX_RECORD: usize = 32;

    let mut packet = [0u8; PACKET_RSRC2 + 4];
    let threads_x: u16 = if wave64 { 64 } else { 32 };
    packet[PACKET_THREADS..PACKET_THREADS + 2].copy_from_slice(&threads_x.to_le_bytes());
    packet[PACKET_THREADS + 2..PACKET_THREADS + 4].copy_from_slice(&1u16.to_le_bytes());
    packet[PACKET_THREADS + 4..PACKET_THREADS + 6].copy_from_slice(&1u16.to_le_bytes());
    if !wave64 {
        packet[PACKET_FLAGS..PACKET_FLAGS + 2].copy_from_slice(&PACKET_WAVE32.to_le_bytes());
    }
    // 7 VGPR granules -> 32/64 VGPRs
    packet[PACKET_RSRC1..PACKET_RSRC1 + 4].copy_from_slice(&7u32.to_le_bytes());
    let rsrc2 = (u32::from(user_sgprs) << 1) | (u32::from(group_id_x) << 7);
    packet[PACKET_RSRC2..PACKET_RSRC2 + 4].copy_from_slice(&rsrc2.to_le_bytes());

    let mut records = Vec::<[u8; FSPX_RECORD]>::new();
    let push_rec = |records: &mut Vec<[u8; FSPX_RECORD]>,
                    res_type: u8,
                    root_type: u8,
                    table_off: u32,
                    reg: u32,
                    dim: u32,
                    dwords: u8,
                    sgpr: u8,
                    slot: u8| {
        let mut r = [0u8; FSPX_RECORD];
        r[0] = 0x41;
        r[4] = res_type;
        r[5] = root_type;
        r[8..12].copy_from_slice(&table_off.to_le_bytes());
        r[12..16].copy_from_slice(&reg.to_le_bytes());
        r[16..20].copy_from_slice(&dim.to_le_bytes());
        r[20] = dwords;
        r[21] = sgpr;
        r[22] = slot;
        r[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        records.push(r);
    };
    if let Some(sgpr) = table_sgpr {
        if let Some(off) = srv_table_offset_dwords {
            push_rec(&mut records, 0, 3, off, 0, 1, 4, sgpr, 0);
        }
        if let Some(off) = uav_table_offset_dwords {
            push_rec(&mut records, 3, 3, off, 0, 1, 4, sgpr, 0);
        }
    }
    if let Some(sgpr) = sampler_sgpr {
        push_rec(&mut records, 1, 3, 0, 0, 0, 4, sgpr, 1);
    }
    if let Some((sgpr, dwords)) = root_constants {
        push_rec(&mut records, 2, 0, 0, 0, 0, dwords, sgpr, 2);
    }
    if let Some(sgpr) = root_uav {
        push_rec(&mut records, 3, 1, 0, 0, 1, 4, sgpr, 0);
    }

    let mut metadata = vec![0u8; FSPX_RECORDS];
    metadata[0..4].copy_from_slice(&0x403u32.to_le_bytes());
    metadata[8..12].copy_from_slice(&(words.len() as u32).to_le_bytes());
    metadata[20] = 0x40;
    metadata[21] = 0;
    metadata[22] = records.len() as u8;
    for r in &records {
        metadata.extend_from_slice(r);
    }
    let mut end = [0u8; FSPX_RECORD];
    end[0] = 0x43;
    metadata.extend_from_slice(&end);
    let declared_size = (metadata.len() - 0x14) as u32;
    metadata[4..8].copy_from_slice(&declared_size.to_le_bytes());

    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let flags = 0u32.to_le_bytes();
    let entries: [(u32, &[u8]); 4] = [
        (FSPX_PACKET, &packet),
        (FSPX_CODE, &code),
        (FSPX_METADATA, &metadata),
        (FSPX_ROOT_FLAGS, &flags),
    ];
    let mut fspx = vec![0u8; FSPX_HEADER + 16 * entries.len()];
    fspx[..4].copy_from_slice(b"FSPX");
    fspx[4..8].copy_from_slice(&FSPX_VERSION.to_le_bytes());
    fspx[8..12].copy_from_slice(&(entries.len() as u32).to_le_bytes());
    for (i, (kind, bytes)) in entries.into_iter().enumerate() {
        let index = FSPX_HEADER + 16 * i;
        let offset = fspx.len() as u32;
        fspx[index..index + 4].copy_from_slice(&kind.to_le_bytes());
        fspx[index + 4..index + 8].copy_from_slice(&offset.to_le_bytes());
        fspx[index + 8..index + 12].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        fspx.extend_from_slice(bytes);
    }
    let total_size = fspx.len() as u32;
    fspx[12..16].copy_from_slice(&total_size.to_le_bytes());

    dxbc::build(&[(FourCC(*b"ACCC"), &fspx)])
}


fn build_guest_load_cluster_program(
    align_mask: u32,
    low_or: u32,
    loads: &[(u32, u32)],
    store_reg: u32,
) -> Vec<u8> {
    let mut words = vec![
        0xBE84_0300, // s_mov_b32 s4, s0
        0xBE85_0380, // s_mov_b32 s5, 0
        0xF408_0202,
        0xFA00_0000, // s_load_dwordx4 s[8:11], s[4:5], 0x0 (UAV)
        0x7E02_02FF,
        align_mask,  // v_mov_b32 v1, literal(align_mask) -> proven trailing_zeros in bitcode::low_bits_of
        0x3604_0300, // v_and_b32 v2, v0, v1 (dynamic term keeps resource::track on MEMORY path)
        0x7E06_0284, // v_mov_b32 v3, 4 (high bits inside [4G, 128G))
    ];
    if low_or != 0 {
        words.extend([
            0x7E02_02FF,
            low_or,      // v_mov_b32 v1, literal(low_or)
            0x3804_0302, // v_or_b32 v2, v2, v1
        ]);
    }
    for &(dst, offset) in loads {
        // global_load_dword v[dst], v[2:3], off offset:offset
        words.extend([0xDC30_8000 | offset, (dst << 24) | 0x007D_0002]);
    }
    words.push(0xBF8C_0070); // s_waitcnt vmcnt(0) lgkmcnt(0)
    let first_dst = loads.first().map(|l| l.0).unwrap_or(store_reg);
    if first_dst != store_reg {
        words.push(0x7E00_0300 | (store_reg << 17) | first_dst); // v_mov_b32 v[store_reg], v[first_dst]
    }
    for &(dst, _) in loads.iter().skip(1) {
        if dst != store_reg {
            // v_add_nc_u32 v[store_reg], v[dst], v[store_reg]
            words.push(0x4A00_0100 | (store_reg << 17) | (store_reg << 9) | dst);
        }
    }
    words.extend([
        0x3428_0082, // v_lshlrev_b32 v20, 2, v0
        0xE070_1000,
        0x8002_0014 | (store_reg << 8), // buffer_store_dword v[store_reg], v20, s[8:11], 0 offen
        0xBF81_0000, // s_endpgm
    ]);
    build_fspx_compute_container(&words, 2, false, Some(0), None, Some(0), None)
}


pub fn guest_load_cluster_rejected_containers() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "rejected_page_cross",
            build_guest_load_cluster_program(0xFFFF_FF80, 124, &[(4, 0), (5, 4)], 4),
        ),
        (
            "rejected_overlap_dst",
            build_guest_load_cluster_program(0xFFFF_FF80, 0, &[(4, 0), (4, 4)], 4),
        ),
        (
            "rejected_out_of_order",
            build_guest_load_cluster_program(0xFFFF_FF80, 0, &[(4, 4), (5, 0)], 4),
        ),
        (
            "rejected_span_gt_256",
            build_guest_load_cluster_program(0xFFFF_FF80, 0, &[(4, 0), (5, 256)], 4),
        ),
    ]
}



fn main() {
    let output = PathBuf::from(std::env::args_os().nth(1).expect("output path"));
    fs::create_dir(&output).unwrap();
    let mut count = 0;
    for (name, guest) in guest_load_cluster_rejected_containers() {
        if !matches!(name, "rejected_overlap_dst" | "rejected_out_of_order") {
            continue;
        }
        let shader = victory_shader::emit::translate(&guest).unwrap();
        let dir = output.join(name);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("guest.bin"), &guest).unwrap();
        fs::write(dir.join("shader.dxil"), &shader.dxil).unwrap();
        fs::write(dir.join("dxil.blake3"), blake3::hash(&shader.dxil).to_hex().to_string()).unwrap();
        let mut metadata = String::new();
        for word in &shader.user_data {
            let kind = match word.root {
                RootType::Table => "table",
                RootType::Other(0x100) => "memory_base",
                other => panic!("unexpected user data: {other:?}"),
            };
            metadata.push_str(&format!("{kind}\t{}\t{}\t{}\n", word.index, word.slot, word.dword));
        }
        for slot in &shader.root_srvs {
            metadata.push_str(&format!("srv\t{slot}\n"));
        }
        for slot in &shader.root_uavs {
            metadata.push_str(&format!("uav\t{slot}\n"));
        }
        fs::write(dir.join("abi.tsv"), metadata).unwrap();
        count += 1;
    }
    assert_eq!(count, 2);
}
