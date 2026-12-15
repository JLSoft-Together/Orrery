use super::model::{DiffFile, DiffHunk, DiffLine, LineType};

fn is_term(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn no_term(s: &str) -> bool {
    !s.chars().any(is_term)
}

fn num(s: &str) -> i64 {
    s.parse::<i64>().unwrap_or(i64::MAX)
}

fn strip_cr(s: &str) -> &str {
    s.strip_suffix('\r').unwrap_or(s)
}

fn digits(s: &str) -> Option<(&str, &str)> {
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    if n == 0 {
        None
    } else {
        Some((&s[..n], &s[n..]))
    }
}

fn opt_count(s: &str) -> (Option<&str>, &str) {
    match s.strip_prefix(',').and_then(digits) {
        Some((d, r)) => (Some(d), r),
        None => (None, s),
    }
}

struct HunkHead<'a> {
    old_start: i64,
    old_count: i64,
    new_start: i64,
    new_count: i64,
    section: &'a str,
}

fn parse_hunk_header(s: &str) -> Option<HunkHead<'_>> {
    let rest = s.strip_prefix("@@ -")?;
    let (a, rest) = digits(rest)?;
    let (ac, rest) = opt_count(rest);
    let rest = rest.strip_prefix(" +")?;
    let (b, rest) = digits(rest)?;
    let (bc, rest) = opt_count(rest);
    let rest = rest.strip_prefix(" @@")?;
    let section = rest.strip_prefix(' ').unwrap_or(rest);
    if !no_term(section) {
        return None;
    }
    Some(HunkHead { old_start: num(a), old_count: ac.map_or(1, num), new_start: num(b), new_count: bc.map_or(1, num), section })
}

fn strip_path(p: &str) -> Option<String> {
    let mut s = p;
    for (i, c) in p.char_indices() {
        if c == '\t' && no_term(&p[i + 1..]) {
            s = &p[..i];
            break;
        }
    }
    let s = strip_cr(s);
    if s == "/dev/null" {
        return None;
    }
    let s = match s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        Some(inner) if no_term(inner) => inner,
        _ => s,
    };
    let s = match s.strip_prefix(['a', 'b']).and_then(|r| r.strip_prefix('/')) {
        Some(r) => r,
        None => s,
    };
    Some(s.to_string())
}

fn tail_split(r: &str) -> Option<&str> {
    for suffix in ["\"\r", "\"", "\r", ""] {
        if let Some(g) = r.strip_suffix(suffix) {
            if !g.is_empty() && no_term(g) {
                return Some(g);
            }
        }
    }
    None
}

fn git_header(raw: &str) -> Option<(String, String)> {
    let s = raw.strip_prefix("diff --git ")?;
    let s = s.strip_prefix('"').unwrap_or(s);
    let s = s.strip_prefix("a/")?;
    if s.is_empty() {
        return None;
    }
    let mut ends: Vec<usize> = s.char_indices().skip(1).map(|(i, _)| i).collect();
    ends.push(s.len());
    for i in ends {
        let g1 = &s[..i];
        if !no_term(g1) {
            return None;
        }
        let rest = &s[i..];
        let rest = rest.strip_prefix('"').unwrap_or(rest);
        let Some(rest) = rest.strip_prefix(' ') else { continue };
        let rest = rest.strip_prefix('"').unwrap_or(rest);
        let Some(rest) = rest.strip_prefix("b/") else { continue };
        if let Some(g2) = tail_split(rest) {
            return Some((g1.to_string(), g2.to_string()));
        }
    }
    None
}

fn after_two(raw: &str) -> &str {
    match raw.char_indices().nth(2) {
        Some((i, _)) => &raw[i..],
        None => "",
    }
}

fn finish(file: &mut Option<DiffFile>, files: &mut Vec<DiffFile>) {
    if let Some(mut f) = file.take() {
        f.path = f.new_path.clone().or_else(|| f.old_path.clone()).unwrap_or_default();
        files.push(f);
    }
}

pub fn parse_unified_diff(text: &str) -> Vec<DiffFile> {
    let mut files: Vec<DiffFile> = Vec::new();
    let mut file: Option<DiffFile> = None;
    let mut has_hunk = false;
    let (mut old_no, mut new_no, mut old_left, mut new_left) = (0i64, 0i64, 0i64, 0i64);
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    for raw in lines {
        let first = raw.as_bytes().first().copied();
        let in_hunk = has_hunk && (old_left > 0 || new_left > 0);
        if in_hunk && matches!(first, Some(b' ' | b'+' | b'-') | None | Some(b'\r')) && (first != Some(b'\r') || raw == "\r") {
            let f = file.as_mut().expect("hunk implies file");
            let hunk = f.hunks.last_mut().expect("has_hunk implies hunk");
            let body = if matches!(first, Some(b' ' | b'+' | b'-')) { &raw[1..] } else { "" };
            let text = strip_cr(body).to_string();
            match first {
                Some(b'+') => {
                    hunk.lines.push(DiffLine { kind: LineType::Add, text, raw: raw.to_string(), old: None, new: Some(new_no) });
                    new_no += 1;
                    new_left -= 1;
                    f.added += 1;
                }
                Some(b'-') => {
                    hunk.lines.push(DiffLine { kind: LineType::Del, text, raw: raw.to_string(), old: Some(old_no), new: None });
                    old_no += 1;
                    old_left -= 1;
                    f.removed += 1;
                }
                _ => {
                    let full = if first == Some(b' ') { raw.to_string() } else { format!(" {raw}") };
                    hunk.lines.push(DiffLine { kind: LineType::Ctx, text, raw: full, old: Some(old_no), new: Some(new_no) });
                    old_no += 1;
                    new_no += 1;
                    old_left -= 1;
                    new_left -= 1;
                }
            }
            continue;
        }
        if first == Some(b'\\') {
            if has_hunk {
                if let Some(h) = file.as_mut().and_then(|f| f.hunks.last_mut()) {
                    h.lines.push(DiffLine { kind: LineType::Note, text: strip_cr(after_two(raw)).to_string(), raw: raw.to_string(), old: None, new: None });
                }
            }
            continue;
        }
        if raw.starts_with("diff --git ") {
            finish(&mut file, &mut files);
            let mut f = DiffFile::default();
            has_hunk = false;
            if let Some((a, b)) = git_header(raw) {
                f.old_path = Some(a);
                f.new_path = Some(b);
            }
            file = Some(f);
            continue;
        }
        if file.is_none() {
            if !raw.starts_with("--- ") {
                continue;
            }
            file = Some(DiffFile::default());
        }
        let f = file.as_mut().expect("file set above");
        let clean = strip_cr(raw);
        if let Some(h) = parse_hunk_header(clean) {
            f.hunks.push(DiffHunk {
                header: clean.to_string(),
                old_start: h.old_start,
                old_count: h.old_count,
                new_start: h.new_start,
                new_count: h.new_count,
                section: h.section.to_string(),
                lines: Vec::new(),
            });
            has_hunk = true;
            old_no = h.old_start;
            new_no = h.new_start;
            old_left = h.old_count;
            new_left = h.new_count;
            continue;
        }
        if let Some(r) = raw.strip_prefix("--- ") {
            f.old_path = strip_path(r);
            if f.old_path.is_none() {
                f.is_new = true;
            }
        } else if let Some(r) = raw.strip_prefix("+++ ") {
            f.new_path = strip_path(r);
            if f.new_path.is_none() {
                f.is_deleted = true;
            }
        } else if raw.starts_with("new file mode") {
            f.is_new = true;
        } else if raw.starts_with("deleted file mode") {
            f.is_deleted = true;
        } else if let Some(r) = raw.strip_prefix("rename from ") {
            f.is_rename = true;
            f.old_path = Some(strip_cr(r).to_string());
        } else if let Some(r) = raw.strip_prefix("rename to ") {
            f.is_rename = true;
            f.new_path = Some(strip_cr(r).to_string());
        } else if raw.starts_with("Binary files ") || raw.starts_with("GIT binary patch") {
            f.binary = true;
        }
    }
    finish(&mut file, &mut files);
    for f in &mut files {
        if f.is_new {
            f.old_path = None;
        }
        if f.is_deleted {
            f.new_path = None;
        }
        f.path = f.new_path.clone().or_else(|| f.old_path.clone()).unwrap_or_default();
    }
    files
}

pub fn hunk_patch(file: &DiffFile, hunk: &DiffHunk) -> String {
    let a = file.old_path.as_deref().unwrap_or(&file.path);
    let b = file.new_path.as_deref().unwrap_or(&file.path);
    let mut out = format!("diff --git a/{a} b/{b}\n--- a/{a}\n+++ b/{b}\n{}\n", hunk.header);
    for l in &hunk.lines {
        out.push_str(&l.raw);
        out.push('\n');
    }
    out
}

pub fn first_changed_line(file: &DiffFile) -> Option<i64> {
    for h in &file.hunks {
        if let Some(n) = h.lines.iter().find(|l| l.kind == LineType::Add).and_then(|l| l.new) {
            if n != 0 {
                return Some(n);
            }
        }
    }
    file.hunks.first().map(|h| h.new_start.max(1))
}
