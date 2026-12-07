//! Read-only census of *host* indirect draws in an existing frame capture.
//! Inspired by TheCruZ's KytyPS5-GTA c5ae71ba and a6f3d11b (the latter
//! credits chenxiao07). Independent XMEM analysis, no copied implementation.
//! Counts structural opportunities only; never edits/replays a command.

use super::wire::{Cmd, Frame, MISSING, NONE};
use std::collections::{BTreeMap, HashMap};

const RUN_CAP: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Record {
    pso: u32,
    signature: u32,
    args: u32,
    at: u64,
    stride: u32,
}

#[derive(Default, Debug)]
struct Census {
    indirect_calls: u64,
    already_multi: u64,
    singleton_draws: u64,
    structural_records: u64,
    structural_calls_removed: u64,
    runs: BTreeMap<u32, u64>,
    boundaries: BTreeMap<&'static str, u64>,
}

impl Census {
    fn boundary(&mut self, reason: &'static str) {
        *self.boundaries.entry(reason).or_default() += 1;
    }

    fn finish(&mut self, length: u32) {
        if length >= 2 {
            self.structural_records += u64::from(length);
            self.structural_calls_removed += u64::from(length - 1);
            *self.runs.entry(length).or_default() += 1;
        }
    }

    fn scan(&mut self, cmds: &[Cmd], signatures: &HashMap<u32,u32>,
            buffers: &HashMap<u32,u64>, graphics: &std::collections::HashSet<u32>) {
        let mut pso = NONE;
        let mut previous: Option<Record> = None;
        let mut length = 0;
        for cmd in cmds {
            if let Cmd::Pipeline { pso: next } = cmd {
                pso = *next;
            }
            let candidate = match cmd {
                Cmd::Indirect { signature, most, args, at, count, count_at } => {
                    self.indirect_calls += 1;
                    if *most > 1 { self.already_multi += 1; }
                    if *most == 1 && signatures.contains_key(signature) {
                        self.singleton_draws += 1;
                    }
                    match signatures.get(signature) {
                        Some(&stride) if *most == 1 && *count == NONE && *count_at == 0
                            && *args != NONE && graphics.contains(&pso)
                            && *at % 4 == 0
                            && at.checked_add(u64::from(stride))
                                .is_some_and(|end| buffers.get(args).is_some_and(|&n| end <= n)) =>
                            Some(Record { pso, signature: *signature, args: *args, at: *at, stride }),
                        _ => {
                            self.boundary("unsupported/count/multi/invalid");
                            None
                        }
                    }
                }
                _ => {
                    // Every intervening captured command is a boundary:
                    // state changes, queries, barriers, copies, direct work.
                    if previous.is_some() { self.boundary("intervening command"); }
                    None
                }
            };
            let Some(next) = candidate else {
                self.finish(length);
                previous = None;
                length = 0;
                continue;
            };
            let adjacent = previous.is_some_and(|old| {
                old.pso == next.pso && old.signature == next.signature
                    && old.args == next.args && old.stride == next.stride
                    && old.at.checked_add(u64::from(old.stride)) == Some(next.at)
            });
            if adjacent && length < RUN_CAP {
                length += 1;
            } else {
                if previous.is_some() {
                    self.boundary(if adjacent { "run cap" } else { "state/resource/offset change" });
                }
                self.finish(length);
                length = 1;
            }
            previous = Some(next);
        }
        self.finish(length);
        // Never join across host lists or submissions.
    }
}

pub(super) fn report(frame: &Frame) -> anyhow::Result<String> {
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_INDIRECT_ARGUMENT_TYPE_DRAW, D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED,
        D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_VS, D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_CS,
        D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MS, D3D12_RESOURCE_DIMENSION_BUFFER,
    };
    let signatures = frame.signatures.iter().filter_map(|s| {
        let [arg] = s.args.as_slice() else { return None };
        let min = if arg[0] == D3D12_INDIRECT_ARGUMENT_TYPE_DRAW.0 as u32 { 16 }
        else if arg[0] == D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED.0 as u32 { 20 }
        else { return None };
        (s.root == NONE && s.stride >= min && s.stride % 4 == 0).then_some((s.id,s.stride))
    }).collect();
    let buffers = frame.resources.iter().filter(|r| {
        r.desc.dimension == D3D12_RESOURCE_DIMENSION_BUFFER.0 && !r.idle
    }).map(|r| (r.id,r.desc.width)).collect();
    let graphics = frame.pipelines.iter().filter(|p| {
        p.parts.iter().any(|part| matches!(part, super::wire::Part::Code { kind, .. }
            if *kind == D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_VS.0))
        && !p.parts.iter().any(|part| matches!(part, super::wire::Part::Code { kind, .. }
            if *kind == D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_CS.0 || *kind == D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MS.0))
    }).map(|p| p.id).collect();
    let mut census = Census::default();
    let mut missing = 0;
    for submit in &frame.submits {
        for &id in &submit.lists {
            if id == MISSING { missing += 1; continue; }
            let list = frame.lists.get(id as usize).ok_or_else(|| anyhow::anyhow!("invalid list {id}"))?;
            census.scan(&Cmd::all(&list.commands.0)?, &signatures, &buffers, &graphics);
        }
    }
    Ok(format!("DR27_MULTIDRAW_CENSUS {census:?} missing_lists={missing} capture_notes={} structural_only=true hazards_and_draw_ids_unproven=true",frame.notes.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn draw(at: u64) -> Cmd {
        Cmd::Indirect { signature: 1, most: 1, args: 2, at, count: NONE, count_at: 0 }
    }
    fn scan(cmds: &[Cmd]) -> Census {
        let mut c = Census::default();
        c.scan(cmds,&HashMap::from([(1,20)]),&HashMap::from([(2,4096)]),&std::collections::HashSet::from([3]));
        c
    }
    #[test]
    fn dr27_contiguous_host_census() {
        let mut commands=vec![Cmd::Pipeline { pso:3 }];
        commands.extend((0..130).map(|i| draw(i*20)));
        let c=scan(&commands);
        assert_eq!(c.indirect_calls,130);
        assert_eq!(c.structural_records,130);
        assert_eq!(c.structural_calls_removed,127);
        assert_eq!(c.runs,BTreeMap::from([(2,1),(64,2)]));
        println!("DR27_CENSUS_SYNTHETIC calls=130 structural_removed=127");
    }
    #[test]
    fn dr27_census_rejects_boundaries_and_existing_multi() {
        let commands=vec![
            Cmd::Pipeline { pso:3 }, draw(0), draw(20),
            Cmd::Barriers { all:vec![] },draw(40),draw(80),
            Cmd::Indirect { signature:1,most:2,args:2,at:100,count:NONE,count_at:0 },
            draw(140),
            Cmd::Indirect { signature:1,most:1,args:2,at:160,count:9,count_at:0 },
            draw(180),Cmd::Pipeline { pso:3 },draw(200),
            draw(4090),draw(u64::MAX-3),
        ];
        let c=scan(&commands);
        assert_eq!(c.already_multi,1);
        assert_eq!(c.structural_calls_removed,1);
        assert_eq!(c.runs,BTreeMap::from([(2,1)]));
        let c=scan(&[draw(0),draw(20)]);
        assert_eq!(c.structural_calls_removed,0);
    }
}
