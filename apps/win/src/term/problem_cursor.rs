use term_core::TermModel;
use term_core::problems::SCAN_MAX_LINES;
use term_core::rows::{logical_lines, tail_rows};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanCursor {
    floor: i64,
    next: i64,
    end: i64,
}

pub fn cursor_abs(model: &TermModel) -> i64 {
    model.counted().abs_of(model.term().grid().cursor.point.line)
}

impl ScanCursor {
    pub fn end(&self) -> i64 {
        self.end
    }

    pub fn expire(&mut self, floor: i64) {
        self.floor = self.floor.max(floor);
        self.next = self.next.max(self.floor);
    }

    pub fn read(&mut self, model: &TermModel) -> Vec<String> {
        if model.is_alt_screen() {
            return Vec::new();
        }
        let screen_top = model.counted().abs_of(alacritty_terminal::index::Line(0));
        let bottom = screen_top + i64::from(model.rows()) - 1;
        if self.floor > bottom + 1 {
            self.floor = screen_top;
            self.next = screen_top;
        }
        let from = self.floor.max(self.next.min(screen_top));
        let want = usize::try_from(bottom - from + 1).unwrap_or(0).min(SCAN_MAX_LINES);
        if want == 0 {
            return Vec::new();
        }
        let point = model.term().grid().cursor.point;
        let partial = (point.column.0 > 0).then(|| cursor_abs(model));
        let mut rows = tail_rows(model, want);
        rows.retain(|r| r.abs >= from && Some(r.abs) != partial);
        self.next = screen_top;
        self.end = cursor_abs(model);
        logical_lines(&rows, SCAN_MAX_LINES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use term_core::ModelConfig;

    fn model() -> TermModel {
        TermModel::new(ModelConfig::new(40, 4))
    }

    fn joined(c: &mut ScanCursor, m: &TermModel) -> String {
        c.read(m).join("|")
    }

    #[test]
    fn history_is_read_once_and_the_screen_again() {
        let mut m = model();
        let mut c = ScanCursor::default();
        for i in 0..10 {
            m.feed(format!("line{i}\r\n").as_bytes());
        }
        assert!(joined(&mut c, &m).starts_with("line0|line1"));
        assert_eq!(joined(&mut c, &m), "line7|line8|line9");
        for i in 10..14 {
            m.feed(format!("line{i}\r\n").as_bytes());
        }
        assert_eq!(joined(&mut c, &m), "line7|line8|line9|line10|line11|line12|line13");
    }

    #[test]
    fn an_unfinished_line_waits_and_expired_lines_stay_gone() {
        let mut m = model();
        let mut c = ScanCursor::default();
        m.feed(b"one\r\ntw");
        assert_eq!(joined(&mut c, &m), "one");
        m.feed(b"o\r\n");
        assert_eq!(joined(&mut c, &m), "one|two");
        c.expire(cursor_abs(&m));
        assert_eq!(joined(&mut c, &m), "");
        m.feed(b"three\r\n");
        assert_eq!(joined(&mut c, &m), "three");
        m.feed(b"\x1b[2J\x1b[Hfour\r\n");
        assert!(joined(&mut c, &m).ends_with("four"));
    }

    #[test]
    fn a_full_screen_program_is_not_read() {
        let mut m = model();
        let mut c = ScanCursor::default();
        m.feed(b"\x1b[?1049hsrc/a.ts(1,1): error TS1: x\r\n");
        assert!(c.read(&m).is_empty());
    }

    #[test]
    fn a_flood_reads_at_most_the_scan_limit() {
        let mut m = model();
        let mut c = ScanCursor::default();
        m.feed("x\r\n".repeat(SCAN_MAX_LINES * 2).as_bytes());
        assert!(c.read(&m).len() <= SCAN_MAX_LINES);
    }
}
