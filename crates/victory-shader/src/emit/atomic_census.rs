//! Read-only decoded atomic-add census. No shader transformation.
use super::{Parts, Fields, Operand, Program, Source, Role, Reg, Value, NULL, Exit, HwStage};
use crate::resource::{Resources, Site};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Default, PartialEq, Eq)]
struct Report {
    adds: usize,
    nonreturning: usize,
    glc: usize,
    coherent: usize,
    uniform_offset: usize,
    fixed_descriptor: usize,
    observer_sites: usize,
    ordering_sites: usize,
    local_leads: usize,
    loop_leads: usize,
    loop_passes: u32,
    reasons: BTreeMap<&'static str, usize>,
}

fn imm(op: &Operand) -> Option<u32> {
    match *op {
        Operand::Const(n @ 128..=192) => Some(u32::from(n - 128)),
        Operand::Const(n @ 193..=208) => Some(0u32.wrapping_sub(u32::from(n - 192))),
        Operand::Literal(n) => Some(n),
        Operand::Scalar { code: NULL, .. } => Some(0),
        _ => None,
    }
}

fn literal_vgpr(p: &Program, defs: &HashMap<Value, Site>, value: Value) -> Option<u32> {
    let &(b,i) = defs.get(&value)?;
    let inst = &p.blocks[b].insts[i];
    let Fields::Valu(v) = &inst.fields else { return None };
    if inst.name() != "v_mov_b32" || v.dpp.is_some() || v.sdwa.is_some()
        || v.clamp || v.omod != 0 || v.neg != 0 || v.abs != 0 {
        return None;
    }
    imm(v.src.first()?)
}

fn analyze(p: &Program, res: &Resources, compute: bool, instrumented: bool) -> Report {
    let mut r = Report::default();
    let mut defs = HashMap::new();
    for (b, block) in p.blocks.iter().enumerate() {
        for (i, inst) in block.insts.iter().enumerate() {
            for &(_,v) in &inst.writes { defs.insert(v,(b,i)); }
        }
    }
    let mut descriptor_loads = HashSet::new();
    for d in &res.descriptors {
        for leaf in d.source.leaves() {
            if let Source::Loaded { load, .. } = leaf { descriptor_loads.insert(*load); }
        }
    }
    // A descriptor load is only exempted locally if all of its output
    // uses are descriptor operands of this exact atomic opcode.
    let mut pure_descriptor_loads = HashSet::new();
    for site in descriptor_loads {
        let inst = &p.blocks[site.0].insts[site.1];
        let values: HashSet<_> = inst.writes.iter().map(|&(_,v)|v).collect();
        if values.is_empty() { continue; }
        let mut pure = true;
        for block in &p.blocks {
            if block.phis.iter().any(|phi| phi.args.iter().any(|v|values.contains(v))) {
                pure = false;
            }
            for use_inst in &block.insts {
                let read = use_inst.reads.iter().any(|&(_,v)|values.contains(&v));
                if !read { continue; }
                let Fields::Buffer { rsrc: Operand::Scalar { code,dwords }, .. } = &use_inst.fields
                    else { pure=false; continue };
                if use_inst.name() != "buffer_atomic_add" || use_inst.reads.iter().any(|&(reg,v)| {
                    values.contains(&v) && !matches!(reg,Reg::S(n) if n>=*code && n-*code<*dwords)
                }) { pure=false; }
            }
        }
        if pure { pure_descriptor_loads.insert(site); }
    }
    for (b, block) in p.blocks.iter().enumerate() {
        for (i, inst) in block.insts.iter().enumerate() {
            let name = inst.name();
            if name == "buffer_atomic_add" { continue; }
            if matches!(&inst.fields, Fields::Buffer { .. } | Fields::Image { .. } |
                Fields::Flat { .. } | Fields::Ds { .. } | Fields::Exp { .. }) ||
                (matches!(&inst.fields, Fields::Smem { .. }) && !pure_descriptor_loads.contains(&(b,i))) {
                r.observer_sites += 1;
            }
            if name.contains("barrier") || name.contains("sendmsg") || name.contains("_inv")
                || name.contains("wakeup") || name.contains("sleep") || name.contains("trap")
                || name.contains("setreg") { r.ordering_sites += 1; }
        }
    }
    let mut leads = Vec::new();
    let mut keys = Vec::new();
    for (b, block) in p.blocks.iter().enumerate() {
        for (i, inst) in block.insts.iter().enumerate() {
            if inst.name() != "buffer_atomic_add" { continue; }
            r.adds += 1;
            let Fields::Buffer { cache, offen, idxen, soffset, addr, offset, lds, tfe, format, .. } = &inst.fields else {
                *r.reasons.entry("unexpected_fields").or_default()+=1; continue;
            };
            let mut reason = None;
            if cache.glc { r.glc+=1; reason=Some("returns_old_value"); }
            else { r.nonreturning+=1; }
            if cache.slc || cache.dlc { r.coherent+=1; reason=Some("coherency_flags"); }
            if *lds || *tfe || format.is_some() { reason=Some("unsupported_buffer_mode"); }
            let mut byte = imm(soffset).map(|s|s.wrapping_add(u32::from(*offset)));
            // A literal VGPR only proves its address here in straight-line code
            // with no phi/EXEC changes; indexed structured addresses are refused.
            if *idxen { byte=None; }
            if *offen {
                let v = match *addr {
                    Operand::Vector { reg, .. } => inst.read(Reg::V(reg)),
                    _ => None,
                };
                byte = byte.zip(v.and_then(|v| literal_vgpr(p,&defs,v))).map(|(a,b)|a.wrapping_add(b));
            }
            byte=byte.filter(|n|n.is_multiple_of(4));
            if byte.is_some() { r.uniform_offset+=1; } else { reason=Some("unproved_uniform_offset"); }
            let descriptor = res.descriptors.iter().find(|d| d.site==(b,i) && d.role==Role::Resource);
            let fixed = descriptor.and_then(|d| match &d.source {
                Source::Loaded { load, first } if pure_descriptor_loads.contains(load) =>
                    res.scalar.iter().find(|(site,_)|site==load).and_then(|(_,a)|{
                        (a.param < crate::resource::MEMORY && a.dynamic.is_none() && a.dynamic2.is_none())
                            .then_some((a.param,a.offset,*first))
                    }),
                _ => None,
            });
            if fixed.is_some() { r.fixed_descriptor+=1; } else { reason=Some("unproved_descriptor"); }
            if let Some(key)=fixed.zip(byte) { keys.push(key); }
            if let Some(why)=reason { *r.reasons.entry(why).or_default()+=1; }
            else { leads.push((b,i)); }
        }
    }
    // No blanket admission: even this deliberately tiny whole-program screen
    // cannot establish cross-dispatch aliases or external concurrent observers.
    let straight = p.blocks.len()==1 && p.blocks[0].exit==Exit::End &&
        p.blocks[0].phis.is_empty() && p.blocks[0].insts.iter().all(|i|
            !i.writes.iter().any(|&(reg,_)|matches!(reg,Reg::S(126|127))));
    let same_key=keys.len()==r.adds && keys.first().is_some_and(|k|keys.iter().all(|x|x==k));
    for (ok,why) in [(compute,"not_compute"),(!instrumented,"instrumentation"),
        (straight,"control_or_exec"),(r.observer_sites==0,"other_memory_observer"),
        (r.ordering_sites==0,"ordering"),(same_key,"unproved_same_address"),
        (leads.len()==r.adds,"mixed_atomic_modes")] {
        if !ok && r.adds>0 { *r.reasons.entry(why).or_default()+=r.adds; }
    }
    if compute && !instrumented && straight && same_key && leads.len()==r.adds &&
        r.observer_sites==0 && r.ordering_sites==0 { r.local_leads=leads.len(); }
    // Separately screen the smallest closed counted-loop shape. The
    // existing counted analysis proves the literal trip count including wrap.
    // Descriptor loads must precede the loop, and every atomic is in its
    // single latch. This still does not prove external observation or aliasing.
    if compute && !instrumented && p.blocks.len()==3 && r.adds>0 &&
        same_key && leads.len()==r.adds && r.observer_sites==0 && r.ordering_sites==0 &&
        p.blocks[0].exit==Exit::Jump(1) && p.blocks[2].exit==Exit::End &&
        p.blocks[1].preds.len()==2 && p.blocks[1].preds.contains(&0) &&
        p.blocks[1].preds.contains(&1) && p.blocks[2].preds.as_slice()==[1] &&
        matches!(p.blocks[1].exit,Exit::Branch { taken:1,not_taken:2 } |
            Exit::Branch { taken:2,not_taken:1 }) &&
        leads.iter().all(|&(b,_)|b==1) &&
        pure_descriptor_loads.iter().all(|&(b,_)|b==0) &&
        p.blocks.iter().flat_map(|b|&b.insts).all(|i|
            !i.writes.iter().any(|&(reg,_)|matches!(reg,Reg::S(126|127)))) &&
        p.blocks[1].insts.iter().all(|i|!i.name().contains("waitcnt")) {
        let counted=super::super::counted::Counted::new(p);
        if let Some(passes)=counted.passes(1,|pred|pred==1).filter(|n|*n>=2) {
            r.loop_leads=leads.len();
            r.loop_passes=passes;
        }
    }
    r
}

thread_local! {
    static ELECTED_PILOT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ELECTED_HITS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static LOOP_PILOT: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    static LOOP_HITS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

// The explicit final-only fixture contract is not a guest resource property.
pub(super) fn elected_pilot(parts: &Parts) -> bool {
    if !ELECTED_PILOT.get() { return false; }
    let r = analyze(parts.p, parts.res, parts.native.stage == HwStage::Cs, false);
    let ok = r.adds == 1 && r.local_leads == 1;
    if ok { ELECTED_HITS.set(ELECTED_HITS.get() + 1); }
    ok
}

pub(super) fn folded_pilot(parts: &Parts, site: Site) -> Option<(Value, u32, u32, bool)> {
    let mode = LOOP_PILOT.get();
    if mode == 0 { return None; }
    let p = parts.p;
    let r = analyze(p, parts.res, parts.native.stage == HwStage::Cs, false);
    if r.adds != 1 || r.loop_leads != 1 || site.0 != 1 { return None; }
    let inst = &p.blocks[site.0].insts[site.1];
    let Fields::Buffer { data: Some(Operand::Vector { reg, .. }), .. } = &inst.fields else { return None; };
    let value = inst.read(Reg::V(*reg))?;
    let defs: HashMap<_,_> = p.blocks.iter().enumerate().flat_map(|(b, block)|
        block.insts.iter().enumerate().flat_map(move |(i, inst)|
            inst.writes.iter().map(move |&(_, v)| (v, (b,i))))).collect();
    if defs.get(&value)?.0 != 0 || literal_vgpr(p, &defs, value).is_none() { return None; }
    // The test fixture explicitly promises no external observation.
    // Refuse unknown/varying contributions and leave unrelated loop state intact.
    let (counter, initial, passes) = super::super::counted::Counted::new(p).pilot_first(1,1)?;
    if passes != r.loop_passes || passes < 2 { return None; }
    LOOP_HITS.set(LOOP_HITS.get() + 1);
    Some((counter, initial, passes, mode == 2))
}

#[test]
fn decoded_atomic_screen_controls() {
    use crate::{ir,resource,structure,io};
    use crate::native::{RootParam, RootType, NativeProgram, UsedResource, ResourceType, StageIo, ComputeIo};
    let layout=[RootParam { root:RootType::Table, table_offset_dwords:0,sgprs:1,base_register:0,user_data:0,slot:0 }];
    let run=|atomic:u32,extra:&[u32]| {
        // table descriptor s[8:11]; v1=7; buffer_atomic_add v1, s[8:11], offset 0.
        let mut words=vec![0xBE81_0380u32,0xF408_0200,0xFA00_0000,0x7E02_0287,atomic,0x8002_0100];
        words.extend_from_slice(extra);
        words.push(0xBF81_0000);
        let code:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
        let native=NativeProgram {
            stage:HwStage::Cs, wave64:true, vgprs:4, layout:layout.to_vec(),
            used:vec![UsedResource { kind:ResourceType::Uav,root:RootType::Table,
                table_offset_dwords:0,lower_bound:0,stride:0,dwords:4,user_data:0,slot:0 }],
            io:StageIo::Cs(ComputeIo { rsrc2:2,threads:[64,1,1] }),code,
        };
        let p=ir::build(&native.code,true,4).expect("decoded atomic control");
        let st=structure::structure(&p).expect("structured atomic control");
        let res=resource::track(&p,&layout,HwStage::Cs,Some(&st)).expect("tracked resource");
        let io=io::raise(&p,&native).expect("compute I/O");
        let parts = Parts { native:&native,p:&p,st:&st,io:&io,res:&res,
            inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0 };
        let report = analyze(&p,&res,true,false);
        super::set_thread_max_wave(Some(64));
        ELECTED_PILOT.set(false);
        let baseline = super::lower(&parts).expect("baseline atomic lowering");
        ELECTED_HITS.set(0);
        ELECTED_PILOT.set(true);
        let candidate = super::lower(&parts);
        ELECTED_PILOT.set(false);
        super::set_thread_max_wave(None);
        let candidate = candidate.expect("elected atomic lowering");
        let expected = report.adds == 1 && report.local_leads == 1;
        assert_eq!(ELECTED_HITS.get() > 0, expected, "{report:?}");
        assert_eq!(baseline.dxil == candidate.dxil, !expected, "{report:?}");
        report
    };
    let plain=run(0xE0C8_0000,&[]);
    assert_eq!(plain.adds,1);
    assert_eq!(plain.nonreturning,1);
    assert_eq!(plain.uniform_offset,1);
    assert_eq!(plain.fixed_descriptor,1);
    assert_eq!(plain.local_leads,1,"{plain:?}");
    let returning=run(0xE0C8_4000,&[]);
    assert_eq!(returning.glc,1);
    assert_eq!(returning.local_leads,0);
    let varying=run(0xE0C8_1000,&[]);
    assert_eq!(varying.uniform_offset,0);
    assert_eq!(varying.local_leads,0);
    let observer=run(0xE0C8_0000,&[0xE030_0000,0x8002_0200]);
    assert!(observer.observer_sites>0);
    assert_eq!(observer.local_leads,0);
    let mixed=run(0xE0C8_0000,&[0xE0C8_0004,0x8002_0100]);
    assert_eq!(mixed.adds,2);
    assert_eq!(mixed.local_leads,0);
    println!("DEV2_ATOMIC_CONTROL_PASS cases=5 external_proof=0");
}

#[test]
fn decoded_atomic_counted_loop_controls() {
    use crate::{ir,resource,structure,io};
    use crate::native::{RootParam, RootType, NativeProgram, UsedResource, ResourceType, StageIo, ComputeIo};
    let run=|extra:&[u32], count:u32| {
        let mut words=vec![0xBE81_0380u32,0xF408_0200,0xFA00_0000,0x7E02_0287,
            0xBE82_0300 | (128+count)];
        let header=words.len();
        words.extend_from_slice(&[0xE0C8_0000,0x8002_0100]);
        words.extend_from_slice(extra);
        // s_sub_u32 s2,s2,1; s_cmp_lg_u32 s2,0; s_cbranch_scc1 header.
        words.extend_from_slice(&[0x8082_8102,0xBF07_8002]);
        let back=(header as i32 - (words.len()+1) as i32) as i16 as u16;
        words.extend_from_slice(&[0xBF85_0000 | u32::from(back),0xBF81_0000]);
        let native=NativeProgram {
            stage:HwStage::Cs,wave64:true,vgprs:4,
            layout:vec![RootParam { root:RootType::Table,table_offset_dwords:0,sgprs:1,base_register:0,user_data:0,slot:0 }],
            used:vec![UsedResource { kind:ResourceType::Uav,root:RootType::Table,table_offset_dwords:0,
                lower_bound:0,stride:0,dwords:4,user_data:0,slot:0 }],
            io:StageIo::Cs(ComputeIo { rsrc2:2,threads:[64,1,1] }),
            code:words.iter().flat_map(|w|w.to_le_bytes()).collect(),
        };
        let p=ir::build(&native.code,true,4).expect("decoded loop");
        let st=structure::structure(&p).expect("structured loop");
        let res=resource::track(&p,&native.layout,HwStage::Cs,Some(&st)).expect("tracked resource");
        let io=io::raise(&p,&native).expect("compute I/O");
        let parts = Parts { native:&native,p:&p,st:&st,io:&io,res:&res,
            inputs:vec![],outputs:vec![],prims:vec![],mesh_stride:0 };
        let report = analyze(&p,&res,true,false);
        super::set_thread_max_wave(Some(64));
        LOOP_PILOT.set(0);
        let baseline = super::lower(&parts).expect("baseline loop lowering");
        let mut variants = Vec::new();
        for mode in [1,2] {
            LOOP_HITS.set(0);
            LOOP_PILOT.set(mode);
            let result = super::lower(&parts);
            LOOP_PILOT.set(0);
            let result = result.expect("folded loop lowering");
            let expected = report.adds == 1 && report.loop_leads == 1;
            assert_eq!(LOOP_HITS.get() > 0, expected, "{report:?}");
            assert_eq!(baseline.dxil == result.dxil, !expected, "{report:?}");
            variants.push(result.dxil);
        }
        super::set_thread_max_wave(None);
        assert_eq!(variants[0] == variants[1], report.loop_leads == 0);
        report
    };
    let positive=run(&[],4);
    assert_eq!(positive.loop_leads,1,"{positive:?}");
    assert_eq!(positive.loop_passes,4);
    let tiny=run(&[],1);
    assert_eq!(tiny.loop_leads,0);
    let observed=run(&[0xE030_0000,0x8002_0200],4);
    assert_eq!(observed.loop_leads,0);
    let mixed=run(&[0xE0C8_0004,0x8002_0100],4);
    assert_eq!(mixed.loop_leads,0);
    println!("DEV2_ATOMIC_LOOP_CONTROL_PASS cases=4 external_proof=0");
}
