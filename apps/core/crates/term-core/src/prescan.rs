use term_proto::osc::{Mark, OscScanner};

#[derive(Default)]
pub struct PreScan {
    scanner: OscScanner,
    prev_esc: bool,
}

impl PreScan {
    pub fn scan(&mut self, chunk: &[u8]) -> Vec<(usize, Mark)> {
        let mut out = Vec::new();
        let mut start = 0;
        let mut from = 0;
        while let Some(rel) = memchr::memchr2(0x07, b'\\', &chunk[from..]) {
            let at = from + rel;
            let prev_esc = if at == 0 { self.prev_esc } else { chunk[at - 1] == 0x1b };
            from = at + 1;
            if chunk[at] == b'\\' && !prev_esc {
                continue;
            }
            for mark in self.scanner.push(&chunk[start..from]) {
                out.push((from, mark));
            }
            start = from;
        }
        if start < chunk.len() {
            self.scanner.push(&chunk[start..]);
        }
        self.prev_esc = chunk.last() == Some(&0x1b);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_end_at_their_terminator_offset() {
        let mut p = PreScan::default();
        let data = b"ab\x1b]633;A\x07cd\x1b]633;B\x1b\\ef";
        let cuts = p.scan(data);
        assert_eq!(cuts, vec![(10, Mark::PromptStart), (21, Mark::CommandStart)]);
        assert_eq!(&data[..10], b"ab\x1b]633;A\x07");
    }

    #[test]
    fn st_split_across_chunks_lands_in_the_second_chunk() {
        let mut p = PreScan::default();
        assert!(p.scan(b"x\x1b]633;D;0\x1b").is_empty());
        assert_eq!(p.scan(b"\\rest"), vec![(1, Mark::Finished(Some(0)))]);
    }

    #[test]
    fn plain_backslashes_and_bells_do_not_cut() {
        let mut p = PreScan::default();
        assert!(p.scan(b"C:\\work\\a.ts\x07 done").is_empty());
        assert_eq!(p.scan(b"\x1b]633;C\x07"), vec![(8, Mark::Executed)]);
    }
}
