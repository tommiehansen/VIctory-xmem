// Synthetic root-UAV fixture adapted from the benchmark suite builder.
// No game assets are required.
use victory_shader::dxbc::{self, FourCC};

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


fn main() {
    let words = [
        0xBE82_03C1, 0xBE83_0380,
        0x4A04_00FF, 0x0000_4000,
        0x3602_009F,
        0x3402_0282,
        0x4A02_02FF, 0x0000_0103,
        0xDACC_000C, 0x0300_0201,
        0x340C_0082,
        0xE070_1000, 0x8000_0306,
        0xBF81_0000,
    ];
    let container = build_fspx_compute_with_root_uav(&words, 2, true, None, None, None, None, None, Some(0), false);
    victory_shader::emit::set_host_max_wave(64);
    victory_shader::emit::set_host_rdna(true);
    let shader = victory_shader::emit::translate(&container).expect("translate half-local Wave64 shader");
    assert_eq!(shader.root_uavs, [0]);
    std::fs::write(std::env::args_os().nth(1).expect("output DXIL"), &shader.dxil).expect("write DXIL");
}
