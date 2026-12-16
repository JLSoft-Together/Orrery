use std::collections::HashMap;

pub const MAX_LINES: usize = 2000;

pub struct LineCache<V> {
    map: HashMap<u64, (V, u64)>,
    cap: usize,
}

impl<V> Default for LineCache<V> {
    fn default() -> Self {
        LineCache::with_cap(MAX_LINES)
    }
}

impl<V> LineCache<V> {
    pub fn with_cap(cap: usize) -> Self {
        LineCache { map: HashMap::new(), cap: cap.max(1) }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn contains(&self, key: u64) -> bool {
        self.map.contains_key(&key)
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn insert(&mut self, key: u64, value: V, frame: u64) {
        self.map.insert(key, (value, frame));
    }

    pub fn touch(&mut self, key: u64, frame: u64) -> Option<&V> {
        let slot = self.map.get_mut(&key)?;
        slot.1 = frame;
        Some(&slot.0)
    }

    pub fn get(&self, key: u64) -> Option<&V> {
        self.map.get(&key).map(|(v, _)| v)
    }

    pub fn evict(&mut self, keep: usize) -> usize {
        let limit = self.cap.max(keep);
        if self.map.len() <= limit {
            return 0;
        }
        let drop = self.map.len() - limit;
        let mut ages: Vec<(u64, u64)> = self.map.iter().map(|(k, (_, f))| (*f, *k)).collect();
        ages.select_nth_unstable(drop - 1);
        for (_, k) in &ages[..drop] {
            self.map.remove(k);
        }
        drop
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dirty {
    All,
    Rows(Vec<usize>),
}

#[derive(Default)]
pub struct RowHashes {
    hashes: Vec<u64>,
    key: Option<(u16, u16, usize)>,
}

impl RowHashes {
    pub fn hashes(&self) -> &[u64] {
        &self.hashes
    }

    pub fn invalidate(&mut self) {
        self.key = None;
    }

    pub fn refresh(&mut self, key: (u16, u16, usize), dirty: Dirty, mut hash: impl FnMut(usize) -> u64) -> usize {
        let rows = usize::from(key.1);
        let full = self.key != Some(key) || self.hashes.len() != rows || dirty == Dirty::All;
        self.key = Some(key);
        if full {
            self.hashes.clear();
            self.hashes.extend((0..rows).map(&mut hash));
            return rows;
        }
        let Dirty::Rows(list) = dirty else { return 0 };
        let mut n = 0;
        for r in list.into_iter().filter(|r| *r < rows) {
            self.hashes[r] = hash(r);
            n += 1;
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lru_keeps_recent_and_respects_cap() {
        let mut c: LineCache<u32> = LineCache::with_cap(3);
        for k in 0..5u64 {
            c.insert(k, k as u32, k);
        }
        c.touch(0, 9);
        assert_eq!(c.evict(0), 2);
        assert_eq!(c.len(), 3);
        assert!(c.contains(0) && c.contains(4) && c.contains(3));
        assert!(!c.contains(1) && !c.contains(2));
    }

    #[test]
    fn evict_never_drops_below_visible_rows() {
        let mut c: LineCache<u32> = LineCache::with_cap(2);
        for k in 0..6u64 {
            c.insert(k, 0, 1);
        }
        assert_eq!(c.evict(5), 1);
        assert_eq!(c.len(), 5);
        assert_eq!(c.evict(5), 0);
    }

    #[test]
    fn default_cap_is_two_thousand() {
        let mut c: LineCache<()> = LineCache::default();
        for k in 0..2500u64 {
            c.insert(k, (), k);
        }
        c.evict(40);
        assert_eq!(c.len(), MAX_LINES);
        assert!(c.contains(2499) && !c.contains(0));
    }

    #[test]
    fn row_hashes_rehash_only_damaged_rows() {
        let mut h = RowHashes::default();
        let mut calls = Vec::new();
        assert_eq!(h.refresh((80, 4, 0), Dirty::Rows(vec![1]), |r| { calls.push(r); r as u64 }), 4);
        calls.clear();
        assert_eq!(h.refresh((80, 4, 0), Dirty::Rows(vec![2, 9]), |r| { calls.push(r); 100 + r as u64 }), 1);
        assert_eq!(calls, vec![2]);
        assert_eq!(h.hashes(), &[0, 1, 102, 3]);
        assert_eq!(h.refresh((80, 4, 3), Dirty::Rows(vec![]), |r| r as u64 + 7), 4, "display offset change is full");
        assert_eq!(h.refresh((81, 4, 3), Dirty::Rows(vec![]), |_| 0), 4, "resize is full");
        assert_eq!(h.refresh((81, 4, 3), Dirty::All, |_| 0), 4);
        h.invalidate();
        assert_eq!(h.refresh((81, 4, 3), Dirty::Rows(vec![]), |_| 0), 4);
    }

    #[test]
    fn zero_rows_is_safe() {
        let mut h = RowHashes::default();
        assert_eq!(h.refresh((0, 0, 0), Dirty::Rows(vec![0]), |_| 1), 0);
        assert!(h.hashes().is_empty());
    }
}
