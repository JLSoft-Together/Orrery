use crate::osc_parse::parse_osc;

pub const OSC_MAX: usize = 16 * 1024;
pub const CLIPBOARD_OSC_MAX: usize = 1_400_000;
pub const COMMAND_MAX: usize = 2000;

const PREFIXES: [&[u8]; 6] = [b"633;", b"133;", b"7;", b"9;9;", b"8;", b"52;"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    PromptStart,
    CommandStart,
    Executed,
    Finished(Option<i64>),
    CommandLine { command: String, nonce: Option<String> },
    Cwd(String),
    WorkingDir(String),
    Hyperlink { id: Option<String>, uri: Option<String> },
    Clipboard { selection: String, data: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Ground,
    Esc,
    Body,
    BodyEsc,
    Skip,
    SkipEsc,
}

#[derive(Debug)]
pub struct OscScanner {
    state: State,
    buf: Vec<u8>,
}

impl Default for OscScanner {
    fn default() -> Self {
        OscScanner { state: State::Ground, buf: Vec::new() }
    }
}

impl OscScanner {
    pub fn push(&mut self, chunk: &[u8]) -> Vec<Mark> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < chunk.len() {
            if self.state == State::Ground {
                match chunk[i..].iter().position(|b| *b == 0x1b) {
                    Some(at) => {
                        i += at + 1;
                        self.state = State::Esc;
                    }
                    None => break,
                }
                continue;
            }
            let b = chunk[i];
            i += 1;
            self.state = match self.state {
                State::Esc if b == b']' => {
                    self.buf.clear();
                    State::Body
                }
                State::Esc if b == 0x1b => State::Esc,
                State::Esc => State::Ground,
                State::Body | State::Skip if b == 0x07 => {
                    self.finish(&mut out);
                    State::Ground
                }
                State::Body => match b {
                    0x1b => State::BodyEsc,
                    _ if self.buf.len() >= self.limit() || !self.wanted(b) => {
                        self.buf.clear();
                        State::Skip
                    }
                    _ => {
                        self.buf.push(b);
                        State::Body
                    }
                },
                State::Skip if b == 0x1b => State::SkipEsc,
                State::Skip => State::Skip,
                State::BodyEsc | State::SkipEsc if b == b'\\' => {
                    self.finish(&mut out);
                    State::Ground
                }
                State::BodyEsc | State::SkipEsc if b == b']' => {
                    self.buf.clear();
                    State::Body
                }
                State::BodyEsc | State::SkipEsc => {
                    self.buf.clear();
                    State::Ground
                }
                State::Ground => State::Ground,
            };
        }
        out
    }

    fn limit(&self) -> usize {
        if self.buf.starts_with(b"52;") {
            CLIPBOARD_OSC_MAX
        } else {
            OSC_MAX
        }
    }

    fn wanted(&self, b: u8) -> bool {
        let n = self.buf.len();
        PREFIXES.iter().any(|p| if n >= p.len() { self.buf.starts_with(p) } else { p[..n] == self.buf[..] && p[n] == b })
    }

    fn finish(&mut self, out: &mut Vec<Mark>) {
        let body = std::mem::take(&mut self.buf);
        if let Some(m) = std::str::from_utf8(&body).ok().and_then(parse_osc) {
            out.push(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(chunks: &[&[u8]]) -> Vec<Mark> {
        let mut s = OscScanner::default();
        chunks.iter().flat_map(|c| s.push(c)).collect()
    }

    #[test]
    fn whole_marks_are_read_with_bel_and_st() {
        let out = scan(&[b"x\x1b]633;A\x07$ \x1b]633;B\x1b\\ls\r\n\x1b]633;C\x07out\x1b]633;D;0\x07"]);
        assert_eq!(out, vec![Mark::PromptStart, Mark::CommandStart, Mark::Executed, Mark::Finished(Some(0))]);
    }

    #[test]
    fn a_mark_cut_anywhere_between_chunks_still_parses() {
        let whole: &[u8] = b"ab\x1b]633;E;npm run build;n0nce\x07\x1b]633;C\x07\x1b]633;D;2\x1b\\";
        let want = vec![Mark::CommandLine { command: "npm run build".into(), nonce: Some("n0nce".into()) }, Mark::Executed, Mark::Finished(Some(2))];
        for cut in 0..whole.len() {
            for cut2 in cut..whole.len() {
                assert_eq!(scan(&[&whole[..cut], &whole[cut..cut2], &whole[cut2..]]), want, "cut at {cut}/{cut2}");
            }
        }
    }

    #[test]
    fn byte_by_byte_feeding_works() {
        let whole: &[u8] = b"\x1b]133;D;137\x07\x1b]633;P;Cwd=C:\\x5cwork\\x3bapi\x07";
        let mut s = OscScanner::default();
        let out: Vec<Mark> = whole.iter().flat_map(|b| s.push(std::slice::from_ref(b))).collect();
        assert_eq!(out, vec![Mark::Finished(Some(137)), Mark::Cwd("C:\\work;api".into())]);
    }

    #[test]
    fn unwanted_osc_and_csi_are_ignored_and_do_not_leak() {
        let out = scan(&[b"\x1b]0;title\x07\x1b[31mred\x1b]9;4;1;50\x07\x1b]777;notify;a;b\x07\x1b]633;C\x07"]);
        assert_eq!(out, vec![Mark::Executed]);
    }

    #[test]
    fn osc7_and_osc9_9_report_the_working_dir() {
        let out = scan(&[b"\x1b]7;file://h/tmp/My%20App\x1b\\\x1b]9;9;\"C:\\work\"\x07\x1b]9;Build done\x07"]);
        assert_eq!(out, vec![Mark::WorkingDir("/tmp/My App".into()), Mark::WorkingDir("C:\\work".into())]);
    }

    #[test]
    fn osc8_open_and_close_are_read() {
        let out = scan(&[b"\x1b]8;id=a;https://x.dev/p\x1b\\link\x1b]8;;\x1b\\"]);
        assert_eq!(out, vec![Mark::Hyperlink { id: Some("a".into()), uri: Some("https://x.dev/p".into()) }, Mark::Hyperlink { id: None, uri: None }]);
    }

    #[test]
    fn osc52_write_is_read_and_a_read_request_is_dropped() {
        let out = scan(&[b"\x1b]52;c;aGVsbG8=\x07\x1b]52;c;?\x07\x1b]52;;aGk=\x1b\\"]);
        assert_eq!(
            out,
            vec![Mark::Clipboard { selection: "c".into(), data: "aGVsbG8=".into() }, Mark::Clipboard { selection: "".into(), data: "aGk=".into() }]
        );
    }

    #[test]
    fn osc52_may_be_large_but_other_osc_stay_capped() {
        let mut big = b"\x1b]52;c;".to_vec();
        big.extend(std::iter::repeat_n(b'A', 900_000));
        big.extend_from_slice(b"\x07");
        let out = scan(&[&big]);
        assert!(matches!(&out[..], [Mark::Clipboard { data, .. }] if data.len() == 900_000));
        let mut huge = b"\x1b]52;c;".to_vec();
        huge.extend(std::iter::repeat_n(b'A', CLIPBOARD_OSC_MAX + 10));
        huge.extend_from_slice(b"\x07\x1b]633;C\x07");
        assert_eq!(scan(&[&huge]), vec![Mark::Executed]);
        let mut uri = b"\x1b]8;;".to_vec();
        uri.extend(std::iter::repeat_n(b'a', OSC_MAX + 10));
        uri.extend_from_slice(b"\x07\x1b]633;C\x07");
        assert_eq!(scan(&[&uri]), vec![Mark::Executed]);
    }

    #[test]
    fn an_oversized_osc_is_dropped_and_the_next_one_still_parses() {
        let mut big = b"\x1b]633;E;".to_vec();
        big.extend(std::iter::repeat_n(b'a', OSC_MAX + 10));
        big.extend_from_slice(b"\x07\x1b]633;C\x07");
        assert_eq!(scan(&[&big]), vec![Mark::Executed]);
    }

    #[test]
    fn new_marks_survive_any_chunk_cut() {
        let whole: &[u8] = b"\x1b]7;file:///a/b\x07\x1b]8;;http://u\x1b\\\x1b]52;c;QQ==\x07";
        let want = scan(&[whole]);
        assert_eq!(want.len(), 3);
        for cut in 0..whole.len() {
            assert_eq!(scan(&[&whole[..cut], &whole[cut..]]), want, "cut at {cut}");
        }
    }
}
