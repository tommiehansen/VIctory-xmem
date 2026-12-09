//! Read-only eligibility discovery for 64x1 -> 8x8 texture locality.
use super::{Parts, Input, StageIo, Fields, Operand, Reg, Value, Inst};
use std::collections::{HashSet, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};

fn immediate(o: Operand) -> Option<u32> {
    match o {
        Operand::Const(c @ 128..=192) => Some(u32::from(c - 128)),
        Operand::Literal(n) => Some(n),
        _ => None,
    }
}

fn operand_value(inst: &Inst, o: Operand) -> Option<Value> {
    match o {
        Operand::Vector { reg, .. } => inst.read(Reg::V(reg)),
        Operand::Scalar { code, .. } => inst.read(Reg::S(code)),
        _ => None,
    }
}

fn src(inst: &Inst) -> Option<&[Operand]> {
    match &inst.fields {
        Fields::Sop { src, .. } => Some(src),
        Fields::Valu(v) if v.dpp.is_none() && v.sdwa.is_none() &&
            !v.clamp && v.omod == 0 && v.neg == 0 && v.abs == 0 && v.opsel == 0 =>
                Some(&v.src),
        _ => None,
    }
}

fn shape_lead(threads: [u32;3], reads: usize, writes: usize, hazards: usize,
    group_uses: usize, local_uses: usize, other_uses: usize, lds: u32, scratch: bool) -> bool {
    threads == [64,1,1] && reads > 0 && writes > 0 && hazards == 0 &&
        group_uses > 0 && local_uses > 0 && other_uses == 0 && lds == 0 && !scratch
}

#[test]
fn dev2_texture_shape_screen_controls() {
    assert!(shape_lead([64,1,1],16,4,0,1,1,0,0,false));
    assert!(!shape_lead([8,8,1],16,4,0,1,1,0,0,false));
    assert!(!shape_lead([64,1,1],0,4,0,1,1,0,0,false));
    assert!(!shape_lead([64,1,1],16,0,0,1,1,0,0,false));
    assert!(!shape_lead([64,1,1],16,4,1,1,1,0,0,false));
    assert!(!shape_lead([64,1,1],16,4,0,0,1,0,0,false));
    assert!(!shape_lead([64,1,1],16,4,0,1,0,0,0,false));
    assert!(!shape_lead([64,1,1],16,4,0,1,1,1,0,false));
    assert!(!shape_lead([64,1,1],16,4,0,1,1,0,512,false));
    assert!(!shape_lead([64,1,1],16,4,0,1,1,0,0,true));
    println!("DEV2_TEXTURE_CENSUS_CONTROLS exact=10");
}

pub(super) fn note(parts: &Parts) {
    if std::env::var_os("DEV2_TEXTURE_CENSUS").is_none() { return; }
    let StageIo::Cs(cs) = &parts.native.io else { return; };
    let p = parts.p;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.native.code.hash(&mut hasher);
    cs.threads.hash(&mut hasher);
    cs.rsrc2.hash(&mut hasher);
    parts.native.wave64.hash(&mut hasher);
    parts.native.vgprs.hash(&mut hasher);
    let id = hasher.finish();
    static SEEN: OnceLock<Mutex<HashSet<u64>>> = OnceLock::new();
    if !SEEN.get_or_init(|| Mutex::new(HashSet::new())).lock()
        .unwrap_or_else(|e| e.into_inner()).insert(id) { return; }
    let groups: HashSet<Value> = parts.io.inputs.iter().filter_map(|&(v,input)|
        (input == Input::GroupId(0)).then_some(v)).collect();
    let locals: HashSet<Value> = parts.io.inputs.iter().filter_map(|&(v,input)|
        (input == Input::ThreadIdInGroup(0)).then_some(v)).collect();
    let other: HashSet<Value> = parts.io.inputs.iter().filter_map(|&(v,input)|
        matches!(input,Input::GroupId(1..=2)|Input::ThreadIdInGroup(1..=2)|Input::GroupInfo)
            .then_some(v)).collect();
    let mut uses = HashMap::<Value,usize>::new();
    let mut scaled = HashSet::new();
    let mut flat = HashSet::new();
    let (mut reads,mut writes,mut hazards) = (0usize,0usize,0usize);
    for block in &p.blocks {
        for phi in &block.phis {
            for &v in &phi.args { *uses.entry(v).or_default() += 1; }
        }
        for inst in &block.insts {
            for &(_,v) in &inst.reads { *uses.entry(v).or_default() += 1; }
            let n = inst.name();
            if matches!(n,"image_load"|"image_load_mip") { reads += 1; }
            if n.starts_with("image_store") || n.contains("_store_") { writes += 1; }
            if n.starts_with("ds_") || n.contains("atomic") || n.contains("barrier") ||
                n.contains("lane") || n.contains("permute") || n.contains("mbcnt") ||
                n.starts_with("image_sample") || n.starts_with("image_gather") ||
                n.starts_with("image_bvh") || n.starts_with("exp") ||
                n.starts_with("s_sendmsg") || n.starts_with("scratch_") ||
                matches!(&inst.fields,Fields::Valu(v) if v.dpp.is_some()) ||
                super::reads_mask_as_data(parts.st,inst) { hazards += 1; }
            if let Some(s) = src(inst) {
                let v0 = s.first().and_then(|&o| operand_value(inst,o));
                let v1 = s.get(1).and_then(|&o| operand_value(inst,o));
                let k0 = s.first().and_then(|&o| immediate(o));
                let k1 = s.get(1).and_then(|&o| immediate(o));
                let g0 = v0.is_some_and(|v| groups.contains(&v));
                let g1 = v1.is_some_and(|v| groups.contains(&v));
                let scale = match n {
                    "s_lshl_b32" => g0 && k1 == Some(6),
                    "v_lshlrev_b32" => g1 && k0 == Some(6),
                    "s_mul_i32" | "v_mul_lo_u32" => g0 && k1 == Some(64) || g1 && k0 == Some(64),
                    _ => false,
                };
                if scale { scaled.extend(inst.writes.iter().filter_map(|&(r,v)|
                    matches!(r,Reg::V(_)|Reg::S(_)).then_some(v))); }
            }
        }
    }
    // A second pass covers block ordering. This only recognizes direct expression shapes.
    for block in &p.blocks {
        for inst in &block.insts {
            if !matches!(inst.name(),"v_add_nc_u32"|"v_add_u32"|"v_or_b32") { continue; }
            let Some(s) = src(inst) else { continue; };
            let (Some(a),Some(b)) = (s.first().and_then(|&o| operand_value(inst,o)),
                s.get(1).and_then(|&o| operand_value(inst,o))) else { continue; };
            if scaled.contains(&a) && locals.contains(&b) || scaled.contains(&b) && locals.contains(&a) {
                flat.extend(inst.writes.iter().filter_map(|&(r,v)| matches!(r,Reg::V(_)).then_some(v)));
            }
        }
    }
    let count = |values: &HashSet<Value>| values.iter().map(|v| uses.get(v).copied().unwrap_or(0)).sum::<usize>();
    let (gu,lu,ou) = (count(&groups),count(&locals),count(&other));
    let lead = shape_lead(cs.threads,reads,writes,hazards,gu,lu,ou,cs.lds_bytes(),cs.rsrc2 & 1 != 0);
    println!("DEV2_TEXTURE_CENSUS id={id:016x} x={} y={} z={} wave64={} point_reads={reads} stores={writes} hazards={hazards} group_uses={gu} local_uses={lu} other_uses={ou} lds={} scratch={} scaled={} flat={} lead={lead}",
        cs.threads[0],cs.threads[1],cs.threads[2],parts.native.wave64,cs.lds_bytes(),
        cs.rsrc2 & 1 != 0,scaled.len(),flat.len());
}
