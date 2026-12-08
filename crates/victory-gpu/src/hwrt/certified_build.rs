//! Proof engine for future submission-order build elimination. No production
//! skip is enabled until complete guest/native read-write evidence is wired.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Range {
    pub lo: u64,
    pub hi: u64,
}

impl Range {
    fn valid(self) -> bool { self.lo < self.hi }
    fn overlaps(self, rhs: Self) -> bool { self.lo < rhs.hi && rhs.lo < self.hi }
}

// Sorted, disjoint half-open ranges that are overwritten before observation.
#[derive(Default)]
struct Coverage(Vec<Range>);

impl Coverage {
    fn add(&mut self, r: Range) {
        let mut r = r;
        let mut i = 0;
        while i < self.0.len() && self.0[i].hi < r.lo { i += 1; }
        while i < self.0.len() && self.0[i].lo <= r.hi {
            let other = self.0.remove(i);
            r.lo = r.lo.min(other.lo);
            r.hi = r.hi.max(other.hi);
        }
        self.0.insert(i, r);
    }

    fn remove(&mut self, r: Range) {
        let mut next = Vec::with_capacity(self.0.len());
        for v in self.0.drain(..) {
            if !v.overlaps(r) {
                next.push(v);
            } else {
                if v.lo < r.lo { next.push(Range { lo: v.lo, hi: r.lo }); }
                if r.hi < v.hi { next.push(Range { lo: r.hi, hi: v.hi }); }
            }
        }
        self.0 = next;
    }

    fn covers(&self, r: Range) -> bool {
        self.0.iter().any(|v| v.lo <= r.lo && r.hi <= v.hi)
    }
}

/// All reads occur before the listed unconditional writes. The provider must
/// account for every access, alias, observable side effect and external reader.
/// Unknown/interleavable work is a barrier. Ranges alone are not proof.
pub(super) struct Operation<'a> {
    pub reads: &'a [Range],
    pub writes: &'a [Range],
    pub complete: bool,
    pub side_effect_free: bool,
}

/// Only whole operations whose every write is certainly overwritten before
/// any observer may be removed. Final writes are live; unknowns break proof.
pub(super) fn dead_writes(ops: &[Operation<'_>]) -> Vec<bool> {
    let mut dead = vec![false; ops.len()];
    let mut covered = Coverage::default();
    for (i, op) in ops.iter().enumerate().rev() {
        if !op.complete || op.reads.iter().chain(op.writes).any(|r| !r.valid()) {
            covered.0.clear();
            continue;
        }
        if op.side_effect_free && !op.writes.is_empty()
            && op.writes.iter().all(|&r| covered.covers(r))
        {
            dead[i] = true;
            continue;
        }
        for &r in op.writes { covered.add(r); }
        for &r in op.reads { covered.remove(r); }
    }
    dead
}

/// Exact backing allocation identity and content generation for a proven
/// accessed range, not a hash or a guest virtual address alone.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct InputVersion {
    pub allocation: u64,
    pub generation: u64,
    pub range: Range,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct BuildIdentity {
    pub dest_allocation: u64,
    pub dest_generation: u64,
    pub flags: u32,
    // Ordered descriptor words, including flags and exact FP bit patterns.
    pub descriptors: Vec<u64>,
    pub inputs: Vec<InputVersion>,
}

/// These booleans are proof obligations of the submit-time provider. Unknown
/// is represented by false; never infer these from address/shape equality.
pub(super) struct ReuseEvidence<'a> {
    pub previous: &'a BuildIdentity,
    pub current: &'a BuildIdentity,
    pub complete_inputs: bool,
    pub submission_order_proven: bool,
    pub destination_live: bool,
    pub output_observations_preserved: bool,
}

pub(super) fn can_reuse(e: &ReuseEvidence<'_>) -> bool {
    e.complete_inputs && e.submission_order_proven && e.destination_live
        && e.output_observations_preserved && e.previous == e.current
        && !e.current.inputs.is_empty() && !e.current.descriptors.is_empty()
        && e.current.inputs.iter().all(|i| i.range.valid())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(lo: u64, hi: u64) -> Range { Range { lo, hi } }
    fn op<'a>(reads: &'a [Range], writes: &'a [Range]) -> Operation<'a> {
        Operation { reads, writes, complete: true, side_effect_free: true }
    }
    #[test]
    fn overwritten_before_observation() {
        let (a, b, c) = ([r(0, 100)], [r(0, 40)], [r(40, 100)]);
        let ops = [op(&[], &a), op(&[], &b), op(&[], &c)];
        assert_eq!(dead_writes(&ops), [true, false, false]);
    }
    #[test]
    fn read_or_unknown_keeps_old_generation() {
        let (a, reads, b) = ([r(0, 100)], [r(20, 30)], [r(200, 300)]);
        let ops = [op(&[], &a), op(&reads, &b), op(&[], &a)];
        assert_eq!(dead_writes(&ops), [false, false, false]);
        let unknown = Operation { complete: false, ..op(&[], &[]) };
        assert_eq!(dead_writes(&[op(&[], &[r(0, 100)]), unknown, op(&[], &[r(0, 100)])]), [false, false, false]);
    }
    #[test]
    fn observable_size_and_partial_overwrite_are_not_dead() {
        let a = [r(0, 100)];
        let size = Operation { side_effect_free: false, ..op(&[], &a) };
        assert_eq!(dead_writes(&[size, op(&[], &[r(0, 100)])]), [false, false]);
        assert_eq!(dead_writes(&[op(&[], &[r(0, 100)]), op(&[], &[r(0, 99)])]), [false, false]);
    }
    #[test]
    fn dead_reader_does_not_make_previous_live() {
        let (a, b, c) = ([r(0, 10)], [r(20, 30)], [r(0, 10), r(20, 30)]);
        let ops = [op(&[], &a), op(&a, &b), op(&[], &c)];
        assert_eq!(dead_writes(&ops), [true, true, false]);
    }

    // Independent byte-level interpreter: compare all surviving reads and
    // external observations, plus final contents, against the unpruned stream.
    #[test]
    fn random_streams_match_byte_oracle() {
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        fn simulate(ops: &[Operation<'_>], dead: &[bool]) -> ([u8; 32], Vec<(usize, Vec<u8>)>) {
            let mut mem = [0u8; 32];
            let mut observations = Vec::new();
            for (i, op) in ops.iter().enumerate() {
                if dead[i] { continue; }
                if !op.complete {
                    observations.push((i, mem.to_vec()));
                }
                let reads: Vec<_> = op.reads.iter()
                    .flat_map(|r| mem[r.lo as usize..r.hi as usize].iter().copied())
                    .collect();
                if !op.side_effect_free { observations.push((i, reads.clone())); }
                let value = reads.iter().fold(i as u8, |a, b| a.wrapping_mul(31).wrapping_add(*b));
                for r in op.writes {
                    mem[r.lo as usize..r.hi as usize].fill(value);
                }
            }
            (mem, observations)
        }
        let mut eliminated = 0;
        for _ in 0..8192 {
            let mut storage = Vec::new();
            for _ in 0..32 {
                let mut ranges = |n: usize| {
                    (0..n).map(|_| {
                        let lo = next() % 32;
                        r(lo, lo + 1 + next() % (32 - lo))
                    }).collect::<Vec<_>>()
                };
                let reads = ranges(1);
                let writes = ranges(2);
                storage.push((reads, writes, next() % 7 != 0, next() % 5 != 0));
            }
            let ops: Vec<_> = storage.iter().map(|(reads, writes, complete, side_effect_free)| Operation {
                reads, writes, complete: *complete, side_effect_free: *side_effect_free,
            }).collect();
            let dead = dead_writes(&ops);
            eliminated += dead.iter().filter(|&&b| b).count();
            assert_eq!(simulate(&ops, &dead), simulate(&ops, &vec![false; ops.len()]));
        }
        assert!(eliminated > 0);
    }
    #[test]
    fn reuse_requires_every_generation_and_obligation() {
        let a = BuildIdentity { dest_allocation: 1, dest_generation: 7, flags: 4, descriptors: vec![1, 2],
            inputs: vec![InputVersion { allocation: 2, generation: 3, range: r(0, 64) }] };
        let check = |b: &BuildIdentity, order, observed| can_reuse(&ReuseEvidence { previous: &a, current: b,
            complete_inputs: true, submission_order_proven: order, destination_live: true, output_observations_preserved: observed });
        assert!(check(&a, true, true));
        assert!(!check(&a, false, true));
        assert!(!check(&a, true, false));
        let mut b = a.clone();
        b.inputs[0].generation += 1;
        assert!(!check(&b, true, true));
        b = a.clone();
        b.dest_generation += 1;
        assert!(!check(&b, true, true));
    }
}
