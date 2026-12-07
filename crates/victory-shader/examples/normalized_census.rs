//! Read-only candidate census; never alters lowering or shader-cache identity.
//! cargo run -p victory-shader --example normalized_census -- capture.cdxil [...]
use std::collections::HashMap;
use victory_shader::{Container, FourCC, native_programs, spill};
use victory_shader::gfx10::{Fields, Operand, Valu};
use victory_shader::ir::{Program, Inst, Reg, Value, EXEC};

fn widths(format: u8) -> Option<&'static [u8]> {
    Some(match format {
        1 => &[8], 7 => &[16], 14 => &[8, 8], 23 => &[16, 16],
        30 => &[11, 11, 10], 37 => &[10, 11, 11],
        44 => &[2, 10, 10, 10], 50 => &[10, 10, 10, 2],
        56 => &[8, 8, 8, 8], 65 => &[16, 16, 16, 16],
        _ => return None,
    })
}

fn unmodified(v: &Valu) -> bool {
    v.abs == 0 && v.neg == 0 && v.neg_hi == 0 && v.opsel == 0
        && v.opsel_hi == 0 && !v.clamp && v.omod == 0
        && v.sdwa.is_none() && v.dpp.is_none() && v.carry.is_none()
}

fn reg(op: &Operand) -> Option<Reg> {
    match op {
        Operand::Vector { reg, dwords: 1 } => Some(Reg::V(*reg)),
        _ => None,
    }
}

fn same_exec(a: &Inst, b: &Inst, wave64: bool) -> bool {
    (0..if wave64 { 2 } else { 1 }).all(|i| {
        let reg = Reg::S(EXEC + i);
        a.read(reg).is_some_and(|x| b.read(reg) == Some(x))
    })
}

#[derive(Debug)]
struct Hit {
    block: usize,
    load: usize,
    multiply: usize,
    convert: usize,
    width: u8,
    format: u8,
    load_users: usize,
    mul_users: usize,
}

fn census(p: &Program) -> Vec<Hit> {
    let mut users = HashMap::<Value, usize>::new();
    for block in &p.blocks {
        for phi in &block.phis {
            for arg in &phi.args { *users.entry(*arg).or_default() += 1; }
        }
        for inst in &block.insts {
            for (_, val) in &inst.reads { *users.entry(*val).or_default() += 1; }
        }
    }
    let mut hits = Vec::new();
    for (block_id, block) in p.blocks.iter().enumerate() {
        let mut defs = HashMap::<Value, &Inst>::new();
        for cvt in &block.insts {
            if cvt.name() == "v_cvt_u32_f32" {
                if let Fields::Valu(v) = &cvt.fields {
                    if unmodified(v) && v.src.len() == 1
                        && let Some(src) = reg(&v.src[0]).and_then(|r| cvt.read(r))
                        && let Some(&mul) = defs.get(&src)
                        && matches!(mul.name(), "v_mul_f32" | "v_mul_legacy_f32")
                        && same_exec(mul, cvt, p.wave64)
                        && let Fields::Valu(m) = &mul.fields
                        && unmodified(m) && m.src.len() == 2
                    {
                        for i in 0..2 {
                            let Operand::Literal(scale) = m.src[1-i] else { continue };
                            let Some(r) = reg(&m.src[i]) else { continue };
                            let Some(val) = mul.read(r) else { continue };
                            let Some(&load) = defs.get(&val) else { continue };
                            if !same_exec(load, mul, p.wave64) || !matches!(load.name(),
                                "tbuffer_load_format_x" | "tbuffer_load_format_xy" |
                                "tbuffer_load_format_xyz" | "tbuffer_load_format_xyzw") { continue; }
                            let Fields::Buffer { data: Some(Operand::Vector { reg: first, dwords }),
                                format: Some(format), lds: false, tfe: false, .. } = &load.fields
                                else { continue };
                            let Reg::V(channel_reg) = r else { continue };
                            let Some(channel) = channel_reg.checked_sub(*first) else { continue };
                            if channel >= *dwords || load.write(r) != Some(val) { continue; }
                            let Some(&width) = widths(*format).and_then(|w| w.get(channel as usize))
                                else { continue };
                            if scale != (((1u32 << width) - 1) as f32).to_bits() { continue; }
                            hits.push(Hit { block: block_id, load: load.machine.offset,
                                multiply: mul.machine.offset, convert: cvt.machine.offset,
                                width, format: *format, load_users: users[&val], mul_users: users[&src] });
                        }
                    }
                }
            }
            for (_, val) in &cvt.writes { defs.insert(*val, cvt); }
        }
    }
    hits
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut files = 0;
    let mut programs = 0;
    let mut failures = 0;
    let mut hits = 0;
    for path in std::env::args_os().skip(1) {
        files += 1;
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let bytes = std::fs::read(&path)?;
            let c = Container::parse(&bytes)?;
            let part = c.parts.iter().find(|p| p.fourcc == FourCC::DXIL || p.fourcc == FourCC::ACCC)
                .ok_or("no native shader part")?;
            for n in native_programs(part.data)? {
                programs += 1;
                match spill::build(&n) {
                    Ok(p) => for h in census(&p) {
                        hits += 1;
                        println!("DR37_NORM_B_HIT file={:?} stage={:?} block={} load={} multiply={} convert={} width={} format={} load_users={} mul_users={}",
                            path, n.stage, h.block, h.load, h.multiply, h.convert,
                            h.width, h.format, h.load_users, h.mul_users);
                    },
                    Err(e) => { failures += 1; eprintln!("{:?}: {}", path, e); }
                }
            }
            Ok(())
        })();
        if let Err(e) = result { failures += 1; eprintln!("{:?}: {}", path, e); }
    }
    println!("DR37_NORM_B_CENSUS files={files} programs={programs} failures={failures} hits={hits}");
    if files == 0 || failures != 0 { return Err("incomplete or empty corpus".into()); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use victory_shader::native::{NativeProgram, HwStage, StageIo, ComputeIo};
    fn fixture(format: u8, scale: f32, src: u16) -> Program {
        let code = [0x3A << 26 | u32::from(format) << 19, 0x80 << 24 | 2 << 16,
            0x07 << 25 | 0xFF, scale.to_bits(),
            0x7E00_0000 | 0x07 << 9 | u32::from(src), 0xBF81_0000];
        let n = NativeProgram { stage: HwStage::Cs, wave64: false, vgprs: 8,
            layout: vec![], used: vec![], io: StageIo::Cs(ComputeIo { rsrc2: 5 << 1, threads: [1,1,1] }),
            code: code.iter().flat_map(|w| w.to_le_bytes()).collect() };
        spill::build(&n).expect("fixture SSA")
    }
    #[test]
    fn exact_ssa_chain_and_negative_controls() {
        for (fmt, scale, width) in [(1,255.0,8),(7,65535.0,16)] {
            let hits = census(&fixture(fmt,scale,256));
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].width, width);
            assert!(census(&fixture(fmt,scale-1.0,256)).is_empty());
            assert!(census(&fixture(fmt+1,scale,256)).is_empty());
            assert!(census(&fixture(fmt,scale,257)).is_empty());
        }
    }
}
