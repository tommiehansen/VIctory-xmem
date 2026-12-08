// FSPX container builder adapted from reviewed guest-page audit b07a5a6b.
// Test-only ordinary guest load fixture; no directory or lowering changes.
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



const PAGE: u64 = 65536;
const LANES: usize = 32;

struct Case {
    name: &'static str,
    base: u32,
    offsets: &'static [i32],
    interleave: bool,
    missing_first: bool,
}

fn guest(c: &Case) -> Vec<u8> {
    let mut words = vec![
        0xBE84_0300, 0xBE85_0380, 0xF408_0202, 0xFA00_0000,
    ];
    if c.name=="cluster-proven" {
        words.extend([0x7E02_02FF,0xFFFF_FFC0,0x3604_0300]); // v2 = lane & aligned mask
    } else {
        words.push(0x3404_0086); // v2 = lane * 64
    }
    words.push(0x7E06_0284); // v3 = 4
    if c.base != 0 {
        words.extend([0x7E02_02FF,c.base,0x3804_0302]);
    }
    for (i,&off) in c.offsets.iter().enumerate() {
        assert!((-2048..=2047).contains(&off));
        words.extend([0xDC30_8000 | (off as u32 & 0xFFF), ((4+i as u32)<<24)|0x007D_0002]);
        if c.interleave {
            words.push(0xBF8C_0070);
        }
    }
    words.push(0xBF8C_0070);
    for i in 1..c.offsets.len() {
        words.push(0x4A00_0100 | (4<<17) | (4<<9) | (4+i as u32));
    }
    words.extend([0x3428_0082,0xE070_1000,0x8002_0414,0xBF81_0000]);
    build_fspx_compute_container(&words,2,false,Some(0),None,Some(0),None)
}

fn dwords(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w|w.to_le_bytes()).collect()
}

fn address(c:&Case,lane:usize,off:i32)->u64 {
    let low=if c.name=="cluster-proven" {(lane as u32)&0xFFFF_FFC0} else {(lane as u32)*64};
    (((4u64<<32)|u64::from(c.base|low)) as i64 + i64::from(off)) as u64
}

fn oracle(c:&Case,dir:&std::path::Path) {
    use std::collections::{BTreeMap,BTreeSet};
    let pages:BTreeSet<_>=(0..LANES).flat_map(|lane| c.offsets.iter().map(move |&off|address(c,lane,off)/PAGE)).collect();
    let first=*pages.first().unwrap();
    let last=*pages.last().unwrap();
    assert!(last < (1<<21)-1);
    let mut directory=vec![0u32;2*(last as usize+1)];
    let mut payload=vec![0xA5u8;pages.len()*PAGE as usize];
    let mut mapping=BTreeMap::new();
    for (index,page) in pages.into_iter().enumerate() {
        let start=index*PAGE as usize;
        if !(c.missing_first && page==first) {
            directory[page as usize*2]=1;
            directory[page as usize*2+1]=start as u32;
            mapping.insert(page,start);
        }
        for word in 0..PAGE as usize/4 {
            let at=start+word*4;
            let v=0xC4050000u32 ^ ((page*PAGE+word as u64*4) as u32).wrapping_mul(257) ^ (page as u32).rotate_left(11);
            payload[at..at+4].copy_from_slice(&v.to_le_bytes());
        }
    }
    let mut expected=vec![0xA6A7A8A9u32;LANES+8];
    let mut faults=vec![0u32;4096];
    for lane in 0..LANES {
        let mut sum=0u32;
        for &off in c.offsets {
            let a=address(c,lane,off);
            let page=a/PAGE;
            let byte=(a%PAGE) as usize;
            assert!(byte%4==0 && byte+4<=PAGE as usize);
            if let Some(start)=mapping.get(&page) {
                let v=u32::from_le_bytes(payload[start+byte..start+byte+4].try_into().unwrap());
                sum=sum.wrapping_add(v);
            } else {
                let slot=(page%4095+1) as usize;
                assert!(faults[slot]==0 || faults[slot]==page as u32);
                faults[slot]=page as u32;
            }
        }
        expected[lane]=sum;
    }
    fs::write(dir.join("directory.bin"),dwords(&directory)).unwrap();
    fs::write(dir.join("payload.bin"),payload).unwrap();
    fs::write(dir.join("null.bin"),vec![0u8;PAGE as usize]).unwrap();
    fs::write(dir.join("faults-in.bin"),vec![0u8;4096*4]).unwrap();
    fs::write(dir.join("faults-expected.bin"),dwords(&faults)).unwrap();
    fs::write(dir.join("uav-in.bin"),dwords(&vec![0xA6A7A8A9;LANES+8])).unwrap();
    fs::write(dir.join("uav-expected.bin"),dwords(&expected)).unwrap();
}

fn main() {
    let output=PathBuf::from(std::env::args_os().nth(1).expect("output path"));
    fs::create_dir(&output).unwrap();
    let cases=[
        Case{name:"single",base:0,offsets:&[0],interleave:false,missing_first:false},
        Case{name:"cluster-proven",base:0,offsets:&[0,4,8,12],interleave:false,missing_first:false},
        Case{name:"adjacent",base:0,offsets:&[0,4,8,12],interleave:false,missing_first:false},
        Case{name:"interleaved",base:0,offsets:&[0,8,24,8],interleave:true,missing_first:false},
        Case{name:"negative",base:32,offsets:&[-4,-8,0,4],interleave:true,missing_first:false},
        Case{name:"reverse",base:0,offsets:&[24,8,4,0],interleave:true,missing_first:false},
        Case{name:"page_cross",base:0xF800,offsets:&[0,64],interleave:true,missing_first:false},
        Case{name:"high_carry",base:0xFFFF_F800,offsets:&[0,64],interleave:true,missing_first:false},
        Case{name:"high_borrow",base:0,offsets:&[-4,0],interleave:true,missing_first:false},
        Case{name:"absent",base:0xF800,offsets:&[0,64],interleave:true,missing_first:true},
        Case{name:"absent_same_page",base:0,offsets:&[0,8,24],interleave:true,missing_first:true},
        Case{name:"eight",base:0,offsets:&[0,4,8,12,16,20,24,28],interleave:true,missing_first:false},
    ];
    for case in &cases {
        let guest=guest(case);
        let shader=victory_shader::emit::translate(&guest).unwrap_or_else(|e|panic!("{}: {e}",case.name));
        let dir=output.join(case.name);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("guest.bin"),&guest).unwrap();
        fs::write(dir.join("shader.dxil"),&shader.dxil).unwrap();
        fs::write(dir.join("dxil.blake3"),blake3::hash(&shader.dxil).to_hex().to_string()).unwrap();
        let mut metadata=String::new();
        for word in &shader.user_data {
            let kind=match word.root {
                RootType::Table=>"table",
                RootType::Other(0x100)=>"memory_base",
                other=>panic!("unexpected user data: {other:?}"),
            };
            metadata.push_str(&format!("{kind}\t{}\t{}\t{}\n",word.index,word.slot,word.dword));
        }
        for slot in &shader.root_srvs {metadata.push_str(&format!("srv\t{slot}\n"));}
        for slot in &shader.root_uavs {metadata.push_str(&format!("uav\t{slot}\n"));}
        fs::write(dir.join("abi.tsv"),metadata).unwrap();
        oracle(case,&dir);
        println!("BATCH13_467_FIXTURE {} lanes={} loads={}",case.name,LANES,case.offsets.len());
    }
}
