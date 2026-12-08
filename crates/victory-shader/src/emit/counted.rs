//! Loops that count to a literal: a loop whose one back edge is taken on a
//! compare of a counter with a constant, where the counter starts at a
//! constant and is stepped by a constant once a pass, ends after a number
//! of passes the code states. The lowering leaves the iteration limit
//! (`lower::LOOP_LIMIT`) off such a loop so statically bounded loops (e.g.
//! 1,024-sample pixel loops) are not cut short at 128 iterations.

use std::collections::HashMap;

use crate::gfx10::{Fields, Operand};
use crate::ir::{Exit, Inst, Program, Reg, Value};

/// The most passes a count is followed for. A loop that counts further is
/// not told from one that does not end, and keeps the limit.
const FOLLOWED: u32 = 1 << 20;

#[derive(Clone, Copy)]
enum Rel {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

fn holds(rel: Rel, signed: bool, a: u32, b: u32) -> bool {
    let order = if signed {
        (a as i32).cmp(&(b as i32))
    } else {
        a.cmp(&b)
    };
    match rel {
        Rel::Eq => order.is_eq(),
        Rel::Ne => order.is_ne(),
        Rel::Gt => order.is_gt(),
        Rel::Ge => order.is_ge(),
        Rel::Lt => order.is_lt(),
        Rel::Le => order.is_le(),
    }
}

fn immediate(op: Operand) -> Option<u32> {
    match op {
        Operand::Const(c @ 128..=208) => crate::resource::inline(c),
        Operand::Literal(n) => Some(n),
        _ => None,
    }
}

/// A 32-bit scalar compare of a register with a constant: the relation,
/// whether it is signed, the constant, and the register's value.
fn compare(inst: &Inst) -> Option<(Rel, bool, u32, Value)> {
    let name = inst.name();
    let (immediate_form, rest) = match name.strip_prefix("s_cmpk_") {
        Some(rest) => (true, rest),
        None => (false, name.strip_prefix("s_cmp_")?),
    };
    let (rel, ty) = rest.split_once('_')?;
    let signed = match ty {
        "i32" => true,
        "u32" => false,
        _ => return None,
    };
    let rel = match rel {
        "eq" => Rel::Eq,
        "lg" => Rel::Ne,
        "gt" => Rel::Gt,
        "ge" => Rel::Ge,
        "lt" => Rel::Lt,
        "le" => Rel::Le,
        _ => return None,
    };
    let Fields::Sop { src, imm, .. } = &inst.fields else {
        return None;
    };
    let k = match (immediate_form, src.as_slice(), imm) {
        (true, [Operand::Scalar { dwords: 1, .. }], Some(k)) => {
            if signed {
                *k as i16 as i32 as u32
            } else {
                u32::from(*k)
            }
        }
        (false, [Operand::Scalar { dwords: 1, .. }, k], _) => immediate(*k)?,
        _ => return None,
    };
    let [(Reg::S(_), v)] = inst.reads.as_slice() else {
        return None;
    };
    Some((rel, signed, k, *v))
}

/// A register stepped by a constant: the value stepped and the step.
fn stepped(inst: &Inst) -> Option<(Value, u32)> {
    let Fields::Sop { src, imm, .. } = &inst.fields else {
        return None;
    };
    let [(Reg::S(_), from)] = inst.reads.as_slice() else {
        return None;
    };
    let step = match (inst.name(), src.as_slice(), imm) {
        ("s_add_i32" | "s_add_u32", [Operand::Scalar { dwords: 1, .. }, k], _)
        | ("s_add_i32" | "s_add_u32", [k, Operand::Scalar { dwords: 1, .. }], _) => immediate(*k)?,
        ("s_sub_i32" | "s_sub_u32", [Operand::Scalar { dwords: 1, .. }, k], _) => {
            immediate(*k)?.wrapping_neg()
        }
        ("s_addk_i32", [], Some(k)) => *k as i16 as i32 as u32,
        _ => return None,
    };
    (step != 0).then_some((*from, step))
}

/// A program's values by the instruction that makes each.
pub(super) struct Counted<'a> {
    p: &'a Program,
    made: HashMap<Value, (usize, usize)>,
}

impl<'a> Counted<'a> {
    pub(super) fn new(p: &'a Program) -> Self {
        let mut made = HashMap::new();
        for (b, block) in p.blocks.iter().enumerate() {
            for (i, inst) in block.insts.iter().enumerate() {
                for &(_, v) in &inst.writes {
                    made.insert(v, (b, i));
                }
            }
        }
        Self { p, made }
    }

    fn inst(&self, v: Value) -> Option<&'a Inst> {
        let &(b, i) = self.made.get(&v)?;
        Some(&self.p.blocks[b].insts[i])
    }

    /// `v`, or the value it is a plain copy of (`s_mov_b32` of a register).
    fn source(&self, mut v: Value) -> Value {
        for _ in 0..8 {
            let Some(inst) = self.inst(v) else { break };
            let Fields::Sop { src, .. } = &inst.fields else {
                break;
            };
            let ("s_mov_b32", [Operand::Scalar { dwords: 1, .. }], [(Reg::S(_), from)]) =
                (inst.name(), src.as_slice(), inst.reads.as_slice())
            else {
                break;
            };
            v = *from;
        }
        v
    }

    /// `v` as a value plus a constant: the value under its constant steps
    /// and plain copies.
    fn plus(&self, v: Value) -> (Value, u32) {
        let (mut v, mut by) = (self.source(v), 0u32);
        for _ in 0..64 {
            let Some((from, step)) = self.inst(v).and_then(stepped) else {
                break;
            };
            by = by.wrapping_add(step);
            v = self.source(from);
        }
        (v, by)
    }

    /// The constant `v` is, where one instruction says so.
    fn constant(&self, v: Value) -> Option<u32> {
        let inst = self.inst(self.source(v))?;
        let Fields::Sop { src, imm, .. } = &inst.fields else {
            return None;
        };
        match (inst.name(), src.as_slice(), imm) {
            ("s_mov_b32", [k], _) => immediate(*k),
            ("s_movk_i32", [], Some(k)) => Some(*k as i16 as i32 as u32),
            _ => None,
        }
    }

    /// The passes the loop at `header` makes each time it is entered, if it
    /// counts to a literal. `back` tells the header's predecessors that are
    /// back edges.
    pub(super) fn passes(&self, header: usize, back: impl Fn(usize) -> bool) -> Option<u32> {
        let h = &self.p.blocks[header];
        let mut latches = h.preds.iter().enumerate().filter(|&(_, &q)| back(q));
        let (at, &latch) = latches.next()?;
        if latches.next().is_some() {
            return None;
        }
        let l = &self.p.blocks[latch];
        let Exit::Branch { taken, not_taken } = l.exit else {
            return None;
        };
        if (taken == header) == (not_taken == header) {
            return None;
        }
        let branch = l.insts.last()?;
        let on = match branch.name() {
            "s_cbranch_scc1" => true,
            "s_cbranch_scc0" => false,
            _ => return None,
        };
        let stays = on == (taken == header);
        let scc = branch.reads.iter().find(|r| r.0 == Reg::Scc)?.1;
        let (rel, signed, k, tested) = compare(self.inst(scc)?)?;
        let (join, ahead) = self.plus(tested);
        let join = h.phis.iter().find(|f| f.value == join)?;
        if join.args.len() != h.preds.len() {
            return None;
        }
        let (mut start, mut step) = (None, 0);
        for (i, &arg) in join.args.iter().enumerate() {
            if i == at {
                let (from, by) = self.plus(arg);
                if from != join.value || by == 0 {
                    return None;
                }
                step = by;
            } else {
                let c = self.constant(arg)?;
                if start.is_some_and(|s| s != c) {
                    return None;
                }
                start = Some(c);
            }
        }
        let mut c = start?;
        for n in 1..=FOLLOWED {
            if holds(rel, signed, c.wrapping_add(ahead), k) != stays {
                return Some(n);
            }
            c = c.wrapping_add(step);
        }
        None
    }
}


// Read-only diagnostic: these are structural leads, never eligibility proof.
// Runtime immutability, bounds, activation and the full cost remain unproven.
#[cfg(test)]
pub(super) fn note_algorithms(p: &Program, order: &[usize]) {
    if std::env::var_os("DEV2_ALGORITHM_CENSUS").is_none() {
        return;
    }
    let _ = algorithm_census(p, order);
}

#[cfg(test)]
fn algorithm_census(p: &Program, order: &[usize]) -> [usize; 7] {
    use std::collections::HashSet;
    let counted = Counted::new(p);
    let mut rpo = vec![usize::MAX; p.blocks.len()];
    for (n, &b) in order.iter().enumerate() {
        rpo[b] = n;
    }
    let read = |name: &str| matches!(name, "s_buffer_load_dword" | "buffer_load_dword" | "global_load_dword");
    let int_reduce = |name: &str| matches!(name, "s_add_u32" | "s_add_i32" | "s_xor_b32" | "v_add_nc_u32" | "v_xor_b32");
    let effect = |name: &str| name.contains("store") || name.contains("atomic") ||
        name.contains("barrier") || name.starts_with("image_") || name.starts_with("ds_") ||
        name.contains("readlane") || name.contains("readfirstlane") ||
        name.contains("writelane") || name.contains("permlane") || name.contains("saveexec") ||
        name.starts_with("exp") || name.starts_with("s_sendmsg");
    let mut headers = 0usize;
    let mut literal = 0usize;
    let mut walk_leads = 0usize;
    let mut window_leads = 0usize;
    for &header in order {
        let back = |q: usize| rpo[q] != usize::MAX && rpo[q] >= rpo[header];
        let h = &p.blocks[header];
        let latches: Vec<_> = h.preds.iter().enumerate().filter(|(_, q)| back(**q)).collect();
        if latches.is_empty() { continue; }
        headers += 1;
        let Some(passes) = counted.passes(header, back) else { continue; };
        literal += 1;
        if latches.len() != 1 { continue; }
        let (at, &latch) = latches[0];
        let mut members = HashSet::from([header]);
        let mut pending = vec![latch];
        let mut outside_entry = false;
        while let Some(b) = pending.pop() {
            if rpo[b] == usize::MAX || rpo[b] < rpo[header] {
                outside_entry = true;
                continue;
            }
            if members.insert(b) {
                pending.extend(p.blocks[b].preds.iter().copied());
            }
        }
        let mut early_exit = false;
        let mut reads = 0usize;
        let mut effects = 0usize;
        for &b in &members {
            if b != latch && p.blocks[b].exit.successors().iter().any(|q| !members.contains(q)) {
                early_exit = true;
            }
            for inst in &p.blocks[b].insts {
                if read(inst.name()) { reads += 1; }
                if effect(inst.name()) { effects += 1; }
            }
        }
        let mut walk = 0usize;
        let mut window = 0usize;
        if !outside_entry && !early_exit && effects == 0 && reads == 1 {
            for phi in &h.phis {
                let Some(&v) = phi.args.get(at) else { continue; };
                let Some(&(b, i)) = counted.made.get(&v) else { continue; };
                if !members.contains(&b) { continue; }
                let inst = &p.blocks[b].insts[i];
                let carries = inst.reads.iter().any(|r| r.1 == phi.value);
                if carries && read(inst.name()) {
                    walk += 1;
                }
                if carries && int_reduce(inst.name()) &&
                    inst.reads.iter().any(|r| counted.inst(r.1).is_some_and(|x| read(x.name()))) {
                    window += 1;
                }
            }
        }
        walk_leads += walk;
        window_leads += window;
        println!("B13_LOOP offset={} passes={} blocks={} reads={} effects={} extra_entry={} early_exit={} walk_leads={} window_leads={}",
            h.offset, passes, members.len(), reads, effects, outside_entry, early_exit, walk, window);
    }
    let mut bounded_masks = 0usize;
    let mut key_chain_leads = 0usize;
    let mut max_chain = 0u32;
    for &b in order {
        let mut depth = HashMap::<Value, u32>::new();
        for inst in &p.blocks[b].insts {
            let operands = match &inst.fields {
                Fields::Sop { src, .. } => Some(src.as_slice()),
                Fields::Valu(v) if v.dpp.is_none() && v.sdwa.is_none() && !v.clamp &&
                    v.neg == 0 && v.abs == 0 && v.omod == 0 && v.opsel == 0 => Some(v.src.as_slice()),
                _ => None,
            };
            let mask = matches!(inst.name(), "s_and_b32" | "v_and_b32") &&
                operands.is_some_and(|src| src.iter().copied().filter_map(immediate)
                    .any(|k| k > 0 && k <= 65535 && (k + 1).is_power_of_two()));
            let pure = operands.is_some() && matches!(inst.name(),
                "s_add_u32" | "s_add_i32" | "s_sub_u32" | "s_mul_i32" | "s_xor_b32" |
                "s_and_b32" | "s_or_b32" | "s_lshl_b32" | "s_lshr_b32" |
                "v_add_nc_u32" | "v_sub_nc_u32" | "v_mul_lo_u32" | "v_xor_b32" |
                "v_and_b32" | "v_or_b32" | "v_lshlrev_b32" | "v_lshrrev_b32");
            if mask { bounded_masks += 1; }
            let prior = inst.reads.iter().filter_map(|r| depth.get(&r.1).copied()).max().unwrap_or(0);
            let d = if mask { 1 } else if pure && prior > 0 { prior.saturating_add(1) } else { 0 };
            if d == 16 { key_chain_leads += 1; }
            max_chain = max_chain.max(d);
            if d > 0 {
                for &(_, v) in &inst.writes { depth.insert(v, d); }
            }
        }
    }
    println!("B13_ALG_CENSUS blocks={} headers={} literal={} walk_leads={} window_leads={} masks={} key_chain_leads={} max_chain={}",
        order.len(), headers, literal, walk_leads, window_leads, bounded_masks, key_chain_leads, max_chain);
    [headers, literal, walk_leads, window_leads, bounded_masks, key_chain_leads, max_chain as usize]
}


#[cfg(test)]
#[test]
fn algorithm_census_real_ir_controls() {
    fn scan(words: &[u32]) -> [usize; 7] {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let p = crate::ir::build(&bytes, false, 16).expect("fixture IR");
        let order = crate::ir::reverse_postorder(&p.blocks);
        algorithm_census(&p, &order)
    }
    // A literal-count scalar table walk. The table stores byte offsets.
    let walk = [
        0xBE90_0380, // s_mov_b32 s16, 0
        0xBE94_0300, // s_mov_b32 s20, s0
        0xF420_0504, 0x2800_0000, // s_buffer_load_dword s20, s[8:11], s20
        0x8010_8110, // s_add_u32 s16, s16, 1
        0xBF07_9010, // s_cmp_lg_u32 s16, 16
        0xBF85_FFFB, // s_cbranch_scc1 to table read
        0x7E00_0214, // v_mov_b32 v0, s20
        0xBF81_0000,
    ];
    let got = scan(&walk);
    assert_eq!(&got[..4], &[1,1,1,0]);
    let mut dynamic = walk;
    dynamic[5] = 0xBF07_0110; // compare with s1 rather than a literal
    assert_eq!(&scan(&dynamic)[..4], &[1,0,0,0]);
    // A count-controlled sum with a read and integer accumulator phi.
    // The scan reports a lead only; it has not proved adjacent windows.
    let sum = [
        0xBE90_0380, // s_mov_b32 s16, 0
        0xBE94_0380, // s_mov_b32 s20, 0
        0xF420_0544, 0x2000_0000, // s_buffer_load_dword s21, s[8:11], s16
        0x8014_1514, // s_add_u32 s20, s20, s21
        0x8010_8410, // s_add_u32 s16, s16, 4
        0xBF07_C010, // s_cmp_lg_u32 s16, 64
        0xBF85_FFFA,
        0x7E00_0214,
        0xBF81_0000,
    ];
    assert_eq!(&scan(&sum)[..4], &[1,1,0,1]);
    // A repeated integer key chain has a bounded start, not a reuse proof.
    let mut key = vec![0x8714_9F00]; // s_and_b32 s20, s0, 31
    key.extend(std::iter::repeat_n(0x8014_8114, 15)); // s_add_u32 s20, s20, 1
    key.extend([0x7E00_0214,0xBF81_0000]);
    let got = scan(&key);
    assert_eq!(&got[4..], &[1,1,16]);
    key[0] = 0x8714_0100; // unknown mask s1
    assert_eq!(&scan(&key)[4..], &[0,0,0]);
    println!("B13_DETECTOR_CONTROLS_PASS cases=5");
}
