use hashbrown::{
    HashMap,
    hash_map::Entry,
};
use std::hash::Hash;

/// Map entries are dropped when no recent render has used them.
#[derive(Debug, Clone)]
pub(crate) struct RenderCache<K, V> {
    /// The values with the render that last used them.
    entries: HashMap<K, (u64, V)>,
    /// The number of renders ended so far.
    render: u64,
}

impl<K, V> Default for RenderCache<K, V> {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            render: 0,
        }
    }
}

impl<K, V> RenderCache<K, V>
where
    K: Hash + Eq,
{
    /// Returns the value of `key` or creates it with `make` if missing.
    pub(crate) fn get_or_insert_with<F>(&mut self, key: K, make: F) -> &V
    where
        F: FnOnce() -> V,
    {
        let render = self.render;
        let (used, value) = self.entries.entry(key).or_insert_with(|| (render, make()));
        *used = render;
        value
    }

    /// Returns the value of `key` or creates it with `make` if missing.
    ///
    /// Nothing is inserted if `make` fails.
    pub(crate) fn get_or_try_insert_with<F, E>(&mut self, key: K, make: F) -> Result<&V, E>
    where
        F: FnOnce() -> Result<V, E>,
    {
        let render = self.render;
        let (used, value) = match self.entries.entry(key) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert((render, make()?)),
        };
        *used = render;
        Ok(value)
    }

    /// Drops the values unused in the last `keep` renders.
    pub(crate) fn end_render(&mut self, keep: u64) {
        let render = self.render;
        self.entries.retain(|_, (used, _)| *used + keep >= render);
        self.render += 1;
    }

    /// Drops every value.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_values_used_by_recent_renders() {
        let mut cache = RenderCache::default();
        cache.get_or_insert_with("old", || 1);
        cache.end_render(1);
        cache.get_or_insert_with("new", || 2);
        cache.end_render(1);
        assert_eq!(cache.len(), 2);
        cache.end_render(1);
        assert_eq!(cache.len(), 1);
        assert_eq!(*cache.get_or_insert_with("new", || 0), 2);
    }

    #[test]
    fn using_a_value_keeps_it() {
        let mut cache = RenderCache::default();
        cache.get_or_insert_with("a", || 1);

        for _ in 0..4 {
            cache.end_render(0);
            cache.get_or_insert_with("a", || 0);
        }

        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn skips_failed_values() {
        let mut cache = RenderCache::<_, i32>::default();
        assert!(cache.get_or_try_insert_with("a", || Err(())).is_err());
        assert_eq!(cache.len(), 0);
    }
}
