struct Hunk {
    find: Vec<Vec<u8>>,
    repl: Vec<Repl>,
    hint: usize,
    at_start: bool,
    at_end: bool,
}

enum Repl {
    Keep(usize),
    Add(Vec<u8>),
}

fn parse(text: &str) -> Option<Hunk> {
    let lines: Vec<&str> = text.split('\n').collect();
    let head = lines.get(3)?.strip_prefix("@@ -")?;
    let plus = head.split(" +").nth(1)?;
    let nums: Vec<&str> = plus.split(" @@").next()?.split(',').collect();
    let start: usize = nums.first()?.parse().ok()?;
    let count: usize = nums.get(1).map(|c| c.parse().ok()).unwrap_or(Some(1))?;
    let mut body: Vec<&str> = lines[4..].to_vec();
    if body.last() == Some(&"") {
        body.pop();
    }
    let mut find: Vec<Vec<u8>> = Vec::new();
    let mut repl: Vec<Repl> = Vec::new();
    let mut kinds: Vec<char> = Vec::new();
    let mut i = 0;
    while i < body.len() {
        let line = body[i];
        let kind = line.chars().next()?;
        let no_eol = body.get(i + 1).map(|n| n.starts_with('\\')).unwrap_or(false);
        let mut raw = line.as_bytes()[kind.len_utf8()..].to_vec();
        if !no_eol {
            raw.push(b'\n');
        }
        match kind {
            ' ' => {
                repl.push(Repl::Keep(find.len()));
                find.push(raw);
            }
            '+' => find.push(raw),
            '-' => repl.push(Repl::Add(raw)),
            _ => return None,
        }
        kinds.push(kind);
        i += if no_eol { 2 } else { 1 };
    }
    let trail = kinds.iter().rev().take_while(|k| **k == ' ').count();
    Some(Hunk {
        find,
        repl,
        hint: if count == 0 { start } else { start.saturating_sub(1) },
        at_start: start <= 1,
        at_end: trail == 0,
    })
}

fn norm(line: &[u8]) -> &[u8] {
    let l = line.strip_suffix(b"\n").unwrap_or(line);
    l.strip_suffix(b"\r").unwrap_or(l)
}

fn locate(lines: &[&[u8]], h: &Hunk, loose: bool) -> Option<usize> {
    let m = h.find.len();
    if m > lines.len() {
        return None;
    }
    let last = lines.len() - m;
    let fits = |p: usize| {
        if (h.at_start && p != 0) || (h.at_end && p != last) {
            return false;
        }
        h.find.iter().enumerate().all(|(k, f)| if loose { norm(lines[p + k]) == norm(f) } else { lines[p + k] == f.as_slice() })
    };
    let hint = h.hint.min(last);
    for d in 0..=lines.len() {
        if d <= hint && fits(hint - d) {
            return Some(hint - d);
        }
        if d > 0 && hint + d <= last && fits(hint + d) {
            return Some(hint + d);
        }
    }
    None
}

pub fn revert(content: &[u8], patch: &str) -> Option<Vec<u8>> {
    let h = parse(patch)?;
    let lines: Vec<&[u8]> = content.split_inclusive(|b| *b == b'\n').collect();
    let (p, loose) = match locate(&lines, &h, false) {
        Some(p) => (p, false),
        None => (locate(&lines, &h, true)?, true),
    };
    let crlf = lines.get(p).map(|l| l.ends_with(b"\r\n")).unwrap_or(false);
    let mut out: Vec<u8> = Vec::with_capacity(content.len());
    for l in &lines[..p] {
        out.extend_from_slice(l);
    }
    for r in &h.repl {
        match r {
            Repl::Keep(k) => out.extend_from_slice(lines[p + k]),
            Repl::Add(raw) => {
                let mut raw = raw.clone();
                if loose && raw.ends_with(b"\n") {
                    let has_cr = raw.ends_with(b"\r\n");
                    if crlf && !has_cr {
                        raw.insert(raw.len() - 1, b'\r');
                    } else if !crlf && has_cr {
                        raw.remove(raw.len() - 2);
                    }
                }
                out.extend_from_slice(&raw);
            }
        }
    }
    for l in &lines[p + h.find.len()..] {
        out.extend_from_slice(l);
    }
    Some(out)
}
