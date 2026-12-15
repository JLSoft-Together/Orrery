use term_core::TermModel;
use term_core::search::{LogicalLine, MAX_HIGHLIGHTS, MAX_ROWS, dump_model, join_rows};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FindHit {
    pub abs: i64,
    pub col: u16,
    pub len: u16,
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

pub fn find_hits(lines: &[LogicalLine], cols: usize, query: &str) -> Vec<FindHit> {
    let needle: Vec<char> = query.chars().map(fold).collect();
    if needle.is_empty() || cols == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for line in lines {
        let hay: Vec<char> = line.text.chars().map(fold).collect();
        let mut i = 0;
        while i + needle.len() <= hay.len() {
            if hay[i..i + needle.len()] == needle[..] {
                out.push(FindHit { abs: line.row + (i / cols) as i64, col: (i % cols) as u16, len: needle.len() as u16 });
                if out.len() >= MAX_HIGHLIGHTS {
                    return out;
                }
                i += needle.len();
            } else {
                i += 1;
            }
        }
    }
    out
}

pub fn search_model(model: &TermModel, query: &str) -> Vec<FindHit> {
    if query.is_empty() {
        return Vec::new();
    }
    let dump = dump_model(model, MAX_ROWS);
    find_hits(&join_rows(&dump), dump.cols, query)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FindState {
    pub open: bool,
    pub hits: Vec<FindHit>,
    pub active: Option<usize>,
}

impl FindState {
    pub fn set_hits(&mut self, hits: Vec<FindHit>) {
        self.active = hits.len().checked_sub(1);
        self.hits = hits;
    }

    pub fn step(&mut self, forward: bool) -> Option<FindHit> {
        let n = self.hits.len();
        if n == 0 {
            return None;
        }
        let cur = self.active.unwrap_or(n - 1);
        let next = if forward { (cur + 1) % n } else { (cur + n - 1) % n };
        self.active = Some(next);
        self.hits.get(next).copied()
    }

    pub fn current(&self) -> Option<FindHit> {
        self.active.and_then(|i| self.hits.get(i)).copied()
    }

    pub fn close(&mut self) {
        *self = FindState::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use term_core::ModelConfig;

    #[test]
    fn hits_wrap_by_columns_and_ignore_case() {
        let lines = vec![LogicalLine { text: "abc Foo xx foo".into(), row: 10 }, LogicalLine { text: "nothing".into(), row: 12 }];
        let hits = find_hits(&lines, 8, "FOO");
        assert_eq!(hits, [FindHit { abs: 10, col: 4, len: 3 }, FindHit { abs: 11, col: 3, len: 3 }]);
        assert!(find_hits(&lines, 8, "").is_empty());
    }

    #[test]
    fn steps_cycle_from_last_hit() {
        let mut f = FindState::default();
        f.set_hits(vec![FindHit { abs: 0, col: 0, len: 1 }, FindHit { abs: 1, col: 0, len: 1 }, FindHit { abs: 2, col: 0, len: 1 }]);
        assert_eq!(f.current().map(|h| h.abs), Some(2));
        assert_eq!(f.step(true).map(|h| h.abs), Some(0));
        assert_eq!(f.step(false).map(|h| h.abs), Some(2));
        f.close();
        assert_eq!(f.current(), None);
    }

    #[test]
    fn searches_real_model() {
        let mut m = TermModel::new(ModelConfig::new(20, 4));
        m.feed(b"first line\r\nsecond orrery\r\nthird\r\nfourth orrery\r\nfifth\r\n");
        let hits = search_model(&m, "orrery");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].col, 7);
        assert!(hits[0].abs < hits[1].abs);
    }
}
