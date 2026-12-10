//! Conservative range observations, never a reorder certificate.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Range {
    start: u64,
    end: u64,
    write: bool,
}

impl Range {
    pub(super) fn new(start: u64, len: u64, write: bool) -> Option<Self> {
        if start == 0 || len == 0 { return None; }
        Some(Self { start, end: start.checked_add(len)?, write })
    }

    fn conflicts(self, other: Self) -> bool {
        (self.write || other.write) && self.start < other.end && other.start < self.end
    }
}

#[derive(Default, Debug)]
pub(super) struct Footprint {
    ranges: Vec<Range>,
}

impl Footprint {
    pub(super) fn push(&mut self, range: Range) -> Option<()> {
        if self.ranges.contains(&range) { return Some(()); }
        if self.ranges.len() >= 32 { return None; }
        self.ranges.push(range);
        Some(())
    }

    pub(super) fn has_write(&self) -> bool {
        self.ranges.iter().any(|r| r.write)
    }

    // Only tests guest byte ranges. Retained bindings, barriers and alias
    // identity must independently be established before changing dispatch order.
    #[allow(dead_code)]
    pub(super) fn conflicts(&self, other: &Self) -> bool {
        self.ranges.iter().any(|a| other.ranges.iter().any(|b| a.conflicts(*b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn one(start: u64, len: u64, write: bool) -> Footprint {
        let mut f = Footprint::default();
        f.push(Range::new(start, len, write).unwrap()).unwrap();
        f
    }

    #[test]
    fn exact_half_open_hazards() {
        let r = one(100, 20, false);
        let w = one(100, 20, true);
        let overlap = one(119, 10, true);
        let adjacent = one(120, 10, true);
        assert!(!r.conflicts(&r));
        assert!(r.conflicts(&w));
        assert!(w.conflicts(&r));
        assert!(w.conflicts(&overlap));
        assert!(!w.conflicts(&adjacent));
        assert!(!adjacent.conflicts(&w));
        assert!(Range::new(u64::MAX - 1, 2, true).is_none());
        assert!(Range::new(1, 0, false).is_none());
        assert!(Range::new(0, 1, true).is_none());
    }

    #[test]
    fn bounded_and_deduplicated() {
        let mut f = Footprint::default();
        for i in 1..=32 {
            f.push(Range::new(i, 1, true).unwrap()).unwrap();
        }
        f.push(Range::new(1, 1, true).unwrap()).unwrap();
        assert!(f.push(Range::new(33, 1, false).unwrap()).is_none());
        assert!(f.has_write());
    }
}
