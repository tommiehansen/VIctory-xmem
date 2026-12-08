//! Device-local prebuild sizing cache, not a content cache.
use std::collections::HashMap;
pub(super) struct SizeCache<T> {
    entries: HashMap<Vec<u64>, T>,
    limit: usize,
}
impl<T: Copy> SizeCache<T> {
    pub(super) fn new(limit: usize) -> Self {
        Self { entries: HashMap::new(), limit }
    }
    pub(super) fn get(&self, key: &[u64]) -> Option<T> {
        self.entries.get(key).copied()
    }
    pub(super) fn insert(&mut self, key: Vec<u64>, value: T) {
        if self.limit == 0 { return; }
        if self.entries.len() >= self.limit && !self.entries.contains_key(&key) { self.entries.clear(); }
        self.entries.insert(key, value);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_shape_identity_and_bound() {
        let mut c = SizeCache::new(2);
        c.insert(vec![1, 2, 3], 12);
        c.insert(vec![1, 3, 2], 13);
        assert_eq!(c.get(&[1, 2, 3]), Some(12));
        assert_eq!(c.get(&[1, 3, 2]), Some(13));
        assert_eq!(c.get(&[1, 2]), None);
        c.insert(vec![0], 14);
        assert_eq!(c.entries.len(), 1);
        assert_eq!(c.get(&[0]), Some(14));
    }
}
