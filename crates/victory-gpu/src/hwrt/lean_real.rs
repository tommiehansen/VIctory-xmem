//! Lean builder real-address ownership, using the existing adaptive HWRT
//! address index rather than a second ordered registry.
use super::freed::{AddressMap, Spans};

pub(crate) struct LeanReal {
    map: AddressMap<u64, ()>,
}

impl Default for LeanReal {
    fn default() -> Self {
        Self { map: AddressMap::new(true) }
    }
}

impl LeanReal {
    pub(crate) fn contains(&self, key: &u64) -> bool { self.map.get(key).is_some() }
    pub(crate) fn insert(&mut self, key: u64) -> bool { self.map.insert(key, ()).is_none() }
    pub(crate) fn remove(&mut self, key: &u64) -> bool { self.map.remove(key).is_some() }
    pub(crate) fn len(&self) -> usize { self.map.len() }

    pub(crate) fn forget(&mut self, lo: u64, hi: u64) -> usize {
        if lo >= hi { return 0; }
        self.map.invalidate(&Spans::One((lo, hi)), |_, _, _| {})
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool { self.len() == 0 }

    #[cfg(test)]
    pub(crate) fn snapshot(&self) -> std::collections::BTreeSet<u64> {
        self.map.iter().map(|(key, _)| *key).collect()
    }
}
