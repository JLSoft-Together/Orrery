#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Apply,
    Drop,
    Gap,
}

#[derive(Clone, Debug, Default)]
pub struct FrameSequencer {
    last: Option<u64>,
    awaiting_full: bool,
}

impl FrameSequencer {
    pub fn last(&self) -> Option<u64> {
        self.last
    }

    pub fn awaiting_full(&self) -> bool {
        self.awaiting_full
    }

    pub fn reset(&mut self) {
        *self = FrameSequencer::default();
    }

    pub fn check(&mut self, full: bool, rev: u64, base_rev: u64) -> Verdict {
        if full {
            self.last = Some(rev);
            self.awaiting_full = false;
            return Verdict::Apply;
        }
        if self.awaiting_full {
            return Verdict::Drop;
        }
        match self.last {
            Some(last) if rev <= last => Verdict::Drop,
            Some(last) if base_rev == last => {
                self.last = Some(rev);
                Verdict::Apply
            }
            _ => {
                self.awaiting_full = true;
                Verdict::Gap
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_then_contiguous_deltas_apply() {
        let mut s = FrameSequencer::default();
        assert_eq!(s.check(true, 5, 5), Verdict::Apply);
        assert_eq!(s.check(false, 6, 5), Verdict::Apply);
        assert_eq!(s.check(false, 9, 6), Verdict::Apply);
        assert_eq!(s.last(), Some(9));
    }

    #[test]
    fn duplicate_is_dropped() {
        let mut s = FrameSequencer::default();
        s.check(true, 5, 5);
        assert_eq!(s.check(false, 5, 4), Verdict::Drop);
        assert_eq!(s.check(false, 3, 2), Verdict::Drop);
        assert!(!s.awaiting_full());
    }

    #[test]
    fn gap_is_reported_once_then_deltas_drop_until_full() {
        let mut s = FrameSequencer::default();
        s.check(true, 5, 5);
        assert_eq!(s.check(false, 9, 7), Verdict::Gap);
        assert_eq!(s.check(false, 10, 9), Verdict::Drop);
        assert_eq!(s.check(false, 11, 10), Verdict::Drop);
        assert_eq!(s.check(true, 12, 12), Verdict::Apply);
        assert_eq!(s.check(false, 13, 12), Verdict::Apply);
    }

    #[test]
    fn first_frame_without_full_is_a_gap() {
        let mut s = FrameSequencer::default();
        assert_eq!(s.check(false, 1, 0), Verdict::Gap);
        assert_eq!(s.check(false, 2, 1), Verdict::Drop);
    }

    #[test]
    fn reset_forgets_everything() {
        let mut s = FrameSequencer::default();
        s.check(true, 5, 5);
        s.check(false, 9, 7);
        s.reset();
        assert_eq!(s.last(), None);
        assert!(!s.awaiting_full());
    }
}
