use super::{base_name, is_env, is_template, scan_line, Allow, Hit, Scan, ALLOW_FILE, MASK, MAX_COMMITS, MAX_HITS};
use std::collections::HashSet;
use std::time::Instant;

pub const PIECE: usize = 16 * 1024;
const OVERLAP: usize = 1024;
const CHECK_EVERY: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Blob {
    pub commit: String,
    pub path: String,
}

#[derive(Clone, Copy)]
pub struct Rules<'a> {
    pub allow: &'a Allow,
    pub strict: bool,
    pub only: Option<&'a HashSet<Blob>>,
}

impl Rules<'_> {
    fn skips(&self, path: &str) -> bool {
        is_template(path) || self.allow.path_allowed(path) || (!self.strict && base_name(path) == ALLOW_FILE)
    }
}

pub fn unquote(s: &str) -> String {
    let Some(inner) = s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) else { return s.to_owned() };
    let (b, mut out, mut i) = (inner.as_bytes(), Vec::with_capacity(inner.len()), 0);
    while i < b.len() {
        if b[i] != b'\\' || i + 1 >= b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        if let Some(d) = b.get(i + 1..i + 4).filter(|d| d.iter().all(|c| (b'0'..=b'7').contains(c))) {
            out.push(d.iter().fold(0u32, |n, c| n * 8 + u32::from(c - b'0')) as u8);
            i += 4;
            continue;
        }
        out.push(match b[i + 1] {
            b'a' => 7,
            b'b' => 8,
            b't' => b'\t',
            b'n' => b'\n',
            b'v' => 11,
            b'f' => 12,
            b'r' => b'\r',
            c => c,
        });
        i += 2;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn side_path(raw: &str, prefix: &str) -> Option<String> {
    let p = unquote(raw.strip_suffix('\t').unwrap_or(raw));
    (p != "/dev/null").then(|| p.strip_prefix(prefix).unwrap_or(&p).to_owned())
}

fn header_path(rest: &str) -> Option<String> {
    let mid = rest.len() / 2;
    if rest.as_bytes().get(mid) == Some(&b' ') {
        let (a, b) = (side_path(&rest[..mid], "a/"), side_path(&rest[mid + 1..], "b/"));
        if a == b {
            return b;
        }
    }
    if let Some((_, b)) = rest.rsplit_once(" \"b/").filter(|_| rest.ends_with('"')) {
        return side_path(&format!("\"b/{b}"), "b/");
    }
    rest.rsplit_once(" b/").map(|(_, p)| p.to_owned())
}

fn hunk_start(line: &str) -> u32 {
    line.split(' ').find_map(|part| part.strip_prefix('+')).and_then(|s| s.split(',').next()).and_then(|s| s.parse().ok()).unwrap_or(1)
}

fn edge(text: &str, mut at: usize) -> usize {
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

fn pieces(text: &str) -> impl Iterator<Item = &str> {
    let mut next = Some(0);
    std::iter::from_fn(move || {
        let start = next?;
        let end = edge(text, (start + PIECE).min(text.len()));
        next = (end < text.len()).then(|| edge(text, end - OVERLAP));
        Some(&text[start..end])
    })
}

struct Walk<'a> {
    rules: Rules<'a>,
    scan: Scan,
    commit: Option<String>,
    full: String,
    path: Option<String>,
    named: Option<String>,
    deleted: bool,
    skip: bool,
    in_hunk: bool,
    cols: usize,
    line_no: u32,
    deadline: Instant,
}

impl Walk<'_> {
    fn hit(&mut self, path: &str, line: u32, kind: &'static str, masked: String) -> bool {
        if self.scan.hits.iter().any(|h| h.path == path && h.line == line && h.kind == kind && h.commit == self.commit) {
            return true;
        }
        if self.scan.hits.len() >= MAX_HITS {
            self.scan.truncated = true;
            return false;
        }
        self.scan.hits.push(Hit { path: path.to_owned(), line, kind, masked, commit: self.commit.clone() });
        true
    }

    fn added(&mut self, text: &str) -> Result<bool, &'static str> {
        let at = self.line_no;
        self.line_no += 1;
        if self.skip || self.rules.allow.line_allowed(text, self.rules.strict) {
            return Ok(true);
        }
        let path = self.path.clone().unwrap_or_default();
        for piece in pieces(text) {
            if text.len() > PIECE && Instant::now() > self.deadline {
                return Err("timeout");
            }
            for f in scan_line(&path, piece) {
                if !self.hit(&path, at, f.kind, f.masked) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn binary(&mut self) -> bool {
        let Some(path) = self.named.clone().filter(|p| !self.deleted && !self.rules.skips(p)) else { return true };
        if is_env(&path) {
            return self.hit(&path, 1, "env", MASK.to_owned());
        }
        self.scan.binary.push(Blob { commit: self.full.clone(), path });
        true
    }

    fn header(&mut self, line: &str) -> bool {
        if line.starts_with("@@") {
            self.in_hunk = self.path.is_some();
            self.cols = line.bytes().take_while(|b| *b == b'@').count() - 1;
            self.line_no = hunk_start(line);
        } else if let Some(h) = line.strip_prefix("+++ ") {
            self.path = side_path(h, "b/");
            self.skip = self.path.as_deref().is_none_or(|p| self.rules.skips(p));
            if let (Some(only), Some(p)) = (self.rules.only, &self.path) {
                let wanted = only.contains(&Blob { commit: self.full.clone(), path: p.clone() });
                self.scan.reread += usize::from(wanted);
                self.skip |= !wanted;
            }
            if self.rules.strict && self.path.as_deref() == Some(ALLOW_FILE) {
                return self.hit(ALLOW_FILE, 1, "allow-list", MASK.to_owned());
            }
        } else if line.starts_with("deleted file mode") {
            self.deleted = true;
        } else if let Some(p) = line.strip_prefix("rename to ").or_else(|| line.strip_prefix("copy to ")) {
            self.named = Some(unquote(p));
        } else if line.starts_with("Binary files ") && line.ends_with(" differ") {
            return self.binary();
        }
        true
    }

    fn line(&mut self, line: &str) -> Result<bool, &'static str> {
        if let Some(c) = line.strip_prefix('\u{1}') {
            if self.scan.commits >= MAX_COMMITS {
                self.scan.truncated = true;
                return Ok(false);
            }
            self.scan.commits += 1;
            let mut ids = c.split_whitespace();
            self.full = ids.next().unwrap_or("").to_owned();
            self.commit = Some(ids.next().unwrap_or(&self.full).to_owned());
            (self.in_hunk, self.skip, self.named) = (false, true, None);
            return Ok(true);
        }
        if let Some(rest) = line.strip_prefix("diff --git ") {
            (self.in_hunk, self.skip, self.deleted, self.path) = (false, true, false, None);
            self.named = header_path(rest);
            return Ok(true);
        }
        if let Some(rest) = line.strip_prefix("diff --cc ") {
            (self.in_hunk, self.skip, self.deleted, self.path) = (false, true, false, None);
            self.named = Some(unquote(rest));
            return Ok(true);
        }
        if self.in_hunk {
            let marks = line.as_bytes().get(..self.cols).unwrap_or(line.as_bytes());
            if marks.len() == self.cols && marks.iter().all(|b| *b == b'+') {
                return self.added(&line[self.cols..]);
            }
            if line.starts_with('\\') || (!marks.is_empty() && marks.iter().all(|b| b"+- ".contains(b))) {
                self.line_no += u32::from(!line.starts_with('\\') && !marks.contains(&b'-'));
                return Ok(true);
            }
            self.in_hunk = false;
        }
        Ok(self.header(line))
    }
}

pub fn walk(diff: &str, rules: Rules, deadline: Instant) -> Result<Scan, &'static str> {
    let mut w = Walk { rules, scan: Scan::default(), commit: None, full: String::new(), path: None, named: None, deleted: false, skip: true, in_hunk: false, cols: 1, line_no: 0, deadline };
    let mut seen = CHECK_EVERY;
    for raw in diff.split('\n') {
        seen += raw.len() + 1;
        if seen >= CHECK_EVERY {
            seen = 0;
            if Instant::now() > deadline {
                return Err("timeout");
            }
        }
        if !w.line(raw.strip_suffix('\r').unwrap_or(raw))? {
            break;
        }
    }
    Ok(w.scan)
}

pub fn scan_diff(diff: &str, allow: &Allow, deadline: Instant) -> Result<Scan, &'static str> {
    walk(diff, Rules { allow, strict: false, only: None }, deadline)
}
