//! CPU-testable working-set-aware LRU used by the GPU artwork cache.
use std::collections::HashMap;
pub struct ArtCache<T> {
    entries: HashMap<(i32, i32), (u64, T)>,
    clock: u64,
    base_limit: usize,
    limit: usize,
    pub misses: u64,
}
impl<T> ArtCache<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: HashMap::with_capacity(limit),
            clock: 0,
            base_limit: limit.max(1),
            limit: limit.max(1),
            misses: 0,
        }
    }
    /// A viewport is the minimum working set: never evict a visible chunk to enforce
    /// a smaller history budget. This also handles larger windows without black holes.
    pub fn begin_frame(&mut self, visible_chunks: usize) {
        self.clock += 1;
        self.limit = self.base_limit.max(visible_chunks);
        while self.entries.len() > self.limit {
            self.evict();
        }
    }
    fn evict(&mut self) {
        if let Some(key) = self
            .entries
            .iter()
            .min_by_key(|(k, (used, _))| (*used, **k))
            .map(|(k, _)| *k)
        {
            self.entries.remove(&key);
        }
    }
    pub fn ensure(&mut self, key: (i32, i32), build: impl FnOnce() -> T) {
        if !self.entries.contains_key(&key) {
            if self.entries.len() >= self.limit {
                self.evict();
            }
            self.entries.insert(key, (self.clock, build()));
            self.misses += 1;
        }
        if let Some((used, _)) = self.entries.get_mut(&key) {
            *used = self.clock;
        }
    }
    pub fn get(&self, key: &(i32, i32)) -> Option<&T> {
        self.entries.get(key).map(|(_, v)| v)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_larger_than_history_does_not_thrash() {
        let mut cache = ArtCache::new(32);
        for _ in 0..10 {
            cache.begin_frame(40);
            for x in 0..40 {
                cache.ensure((x, 0), || x);
            }
        }
        assert_eq!(cache.misses, 40);
        assert_eq!(cache.len(), 40);
        for x in 0..40 {
            assert_eq!(cache.get(&(x, 0)), Some(&x));
        }
    }
    #[test]
    fn evicts_old_regions_and_rebuilds_after_density_invalidation() {
        let mut c = ArtCache::new(2);
        c.begin_frame(2);
        c.ensure((0, 0), || 8);
        c.ensure((1, 0), || 8);
        c.begin_frame(2);
        c.ensure((1, 0), || panic!("rebuilt visible chunk"));
        c.ensure((2, 0), || 8);
        assert!(c.get(&(0, 0)).is_none());
        assert_eq!(c.len(), 2);
        c.clear();
        c.begin_frame(2);
        c.ensure((1, 0), || 4);
        assert_eq!(c.get(&(1, 0)), Some(&4));
    }
}
