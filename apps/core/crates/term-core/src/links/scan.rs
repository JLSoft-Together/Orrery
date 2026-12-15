pub(crate) struct Raw {
    pub start: usize,
    pub end: usize,
    pub kind: RawKind,
}

pub(crate) enum RawKind {
    Url,
    FileUrl,
    Path { path_end: usize, line: Option<u64>, col: Option<u64> },
}

fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_box(c: char) -> bool {
    ('\u{2500}'..='\u{257f}').contains(&c)
}

fn url_char(c: char) -> bool {
    !is_space(c) && !"\"'<>`".contains(c) && !is_box(c)
}

fn file_url_char(c: char) -> bool {
    !is_space(c) && !"\"'<>`".contains(c)
}

fn path_char(c: char) -> bool {
    !is_space(c) && !"\"'<>|*?:;,()[]{}`".contains(c)
}

fn run(c: &[char], from: usize, f: fn(char) -> bool) -> usize {
    c[from.min(c.len())..].iter().take_while(|&&x| f(x)).count()
}

fn starts(c: &[char], at: usize, pat: &str) -> bool {
    let n = pat.chars().count();
    c.len() >= at + n && c[at..at + n].iter().copied().eq(pat.chars())
}

fn digits(c: &[char], at: usize) -> Option<(u64, usize)> {
    let n = c[at.min(c.len())..].iter().take_while(|x| x.is_ascii_digit()).count();
    if n == 0 {
        return None;
    }
    let v = c[at..at + n].iter().fold(0u64, |a, d| a.saturating_mul(10).saturating_add(u64::from(*d as u8 - b'0')));
    Some((v, at + n))
}

fn suffix(c: &[char], at: usize) -> (Option<u64>, Option<u64>, usize) {
    match c.get(at) {
        Some(':') => {
            let Some((line, p)) = digits(c, at + 1) else {
                return (None, None, at);
            };
            if c.get(p) == Some(&':') {
                if let Some((col, q)) = digits(c, p + 1) {
                    return (Some(line), Some(col), q);
                }
            }
            (Some(line), None, p)
        }
        Some('(') => {
            let Some((line, p)) = digits(c, at + 1) else {
                return (None, None, at);
            };
            if c.get(p) == Some(&',') {
                let mut q = p + 1;
                if c.get(q).is_some_and(|&x| is_space(x)) {
                    q += 1;
                }
                if let Some((col, r)) = digits(c, q) {
                    if c.get(r) == Some(&')') {
                        return (Some(line), Some(col), r + 1);
                    }
                }
                return (None, None, at);
            }
            if c.get(p) == Some(&')') {
                (Some(line), None, p + 1)
            } else {
                (None, None, at)
            }
        }
        _ => (None, None, at),
    }
}

fn path_at(c: &[char], i: usize) -> Option<Raw> {
    let prev = if i > 0 { Some(c[i - 1]) } else { None };
    let mut prefixes: [Option<usize>; 3] = [None; 3];
    if c[i].is_ascii_alphabetic() && c.get(i + 1) == Some(&':') && matches!(c.get(i + 2), Some('\\' | '/')) && !prev.is_some_and(is_word) {
        prefixes[0] = Some(3);
    }
    if c[i] == '/' && !prev.is_some_and(|p| is_word(p) || ".~/\\:-".contains(p)) {
        prefixes[1] = Some(1);
    }
    if !prev.is_some_and(|p| is_word(p) || "/\\:.@-".contains(p)) {
        prefixes[2] = Some(0);
    }
    for plen in prefixes.into_iter().flatten() {
        let n = run(c, i + plen, path_char);
        if n == 0 {
            continue;
        }
        let path_end = i + plen + n;
        let (line, col, end) = suffix(c, path_end);
        return Some(Raw { start: i, end, kind: RawKind::Path { path_end, line, col } });
    }
    None
}

fn match_at(c: &[char], i: usize) -> Option<Raw> {
    if c[i] == 'h' {
        let after = if starts(c, i, "https://") {
            Some(i + 8)
        } else if starts(c, i, "http://") {
            Some(i + 7)
        } else {
            None
        };
        if let Some(a) = after {
            let n = run(c, a, url_char);
            if n > 0 {
                return Some(Raw { start: i, end: a + n, kind: RawKind::Url });
            }
        }
    } else if c[i] == 'f' && starts(c, i, "file://") {
        let n = run(c, i + 7, file_url_char);
        if n > 0 {
            return Some(Raw { start: i, end: i + 7 + n, kind: RawKind::FileUrl });
        }
    }
    path_at(c, i)
}

pub(crate) fn scan(c: &[char]) -> Vec<Raw> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        match match_at(c, i) {
            Some(m) => {
                i = m.end;
                out.push(m);
            }
            None => i += 1,
        }
    }
    out
}
