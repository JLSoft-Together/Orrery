use serde::Serialize;

use crate::js::js_space;

const KNOWN_EXT: &str = "html htm css scss sass less js mjs cjs jsx ts mts cts tsx vue svelte astro json jsonc json5 yaml yml toml ini env xml svg md mdx txt log csv sql sh bash zsh ps1 bat cmd py rb go rs java kt kts swift c h cc cpp hpp cs php lua dart gradle properties lock dockerfile makefile png jpg jpeg gif webp ico pdf";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum LinkTarget {
    Url { url: String },
    File {
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        line: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        col: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FoundLink {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub target: LinkTarget,
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_path_char(c: char) -> bool {
    !js_space(c) && !matches!(c, '"' | '\'' | '<' | '>' | '|' | '*' | '?' | ':' | ';' | ',' | '(' | ')' | '[' | ']' | '{' | '}' | '`')
}

fn is_box(c: char) -> bool {
    ('\u{2500}'..='\u{257f}').contains(&c)
}

pub(crate) fn is_absolute(p: &str) -> bool {
    let mut it = p.chars();
    let drive = matches!((it.next(), it.next(), it.next()), (Some(a), Some(':'), Some('\\' | '/')) if a.is_ascii_alphabetic());
    drive || p.starts_with('/')
}

fn take_while(chars: &[char], from: usize, f: impl Fn(char) -> bool) -> usize {
    chars[from..].iter().take_while(|c| f(**c)).count()
}

fn starts(chars: &[char], at: usize, lit: &str) -> bool {
    let l: Vec<char> = lit.chars().collect();
    chars.len() >= at + l.len() && chars[at..at + l.len()] == l[..]
}

fn digits(chars: &[char], from: usize) -> usize {
    take_while(chars, from, |c| c.is_ascii_digit())
}

struct Suffix {
    end: usize,
    line: String,
    col: Option<String>,
}

fn parse_suffix(chars: &[char], q: usize) -> Option<Suffix> {
    let s = |a: usize, b: usize| chars[a..b].iter().collect::<String>();
    if chars.get(q) == Some(&':') {
        let n = digits(chars, q + 1);
        if n == 0 {
            return None;
        }
        let line = s(q + 1, q + 1 + n);
        let mut end = q + 1 + n;
        let mut col = None;
        if chars.get(end) == Some(&':') {
            let m = digits(chars, end + 1);
            if m > 0 {
                col = Some(s(end + 1, end + 1 + m));
                end += 1 + m;
            }
        }
        return Some(Suffix { end, line, col });
    }
    if chars.get(q) == Some(&'(') {
        let n = digits(chars, q + 1);
        if n == 0 {
            return None;
        }
        let line = s(q + 1, q + 1 + n);
        let mut end = q + 1 + n;
        let mut col = None;
        if chars.get(end) == Some(&',') {
            let mut a = end + 1;
            if chars.get(a).is_some_and(|c| js_space(*c)) {
                a += 1;
            }
            let m = digits(chars, a);
            if m > 0 {
                col = Some(s(a, a + m));
                end = a + m;
            }
        }
        if chars.get(end) == Some(&')') {
            return Some(Suffix { end: end + 1, line, col });
        }
    }
    None
}

fn trim_url(url: &str) -> String {
    let mut out = url.trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '"']).to_string();
    while out.ends_with(')') && out.matches(')').count() > out.matches('(').count() {
        out.pop();
    }
    out
}

fn ext_of(base: &str) -> Option<String> {
    let dot = base.rfind('.')?;
    let ext = &base[dot + 1..];
    let ok = !ext.is_empty() && ext.len() <= 10 && ext.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && ext.chars().all(|c| c.is_ascii_alphanumeric());
    ok.then(|| ext.to_lowercase())
}

fn file_target(raw: &str, line: Option<&str>, col: Option<&str>) -> Option<(String, Option<u64>, Option<u64>)> {
    let path = raw.trim_end_matches('.');
    if path.is_empty() || path.contains("//") {
        return None;
    }
    let base = path.rsplit(['\\', '/']).next().unwrap_or("");
    let ext = ext_of(base);
    let line_no: Option<u64> = line.and_then(|l| l.parse().ok());
    if is_absolute(path) {
        if ext.is_none() && line_no.is_none() {
            return None;
        }
        if path.chars().count() < 3 {
            return None;
        }
    } else {
        let ext = ext?;
        let has_dir = path.contains(['\\', '/']);
        if !has_dir && !KNOWN_EXT.split(' ').any(|k| k == ext) {
            return None;
        }
    }
    let line_out = line_no.filter(|n| *n != 0);
    let col_out = col.and_then(|c| c.parse::<u64>().ok()).filter(|n| *n != 0);
    Some((path.to_string(), line_out, col_out))
}

enum Hit {
    Url(usize),
    FileUrl(usize),
    Path { end: usize, suffix: Option<Suffix> },
}

fn match_at(chars: &[char], p: usize) -> Option<Hit> {
    if starts(chars, p, "http://") || starts(chars, p, "https://") {
        let head = if starts(chars, p, "http://") { 7 } else { 8 };
        let n = take_while(chars, p + head, |c| !js_space(c) && !matches!(c, '"' | '\'' | '<' | '>' | '`') && !is_box(c));
        if n > 0 {
            return Some(Hit::Url(p + head + n));
        }
    }
    if starts(chars, p, "file://") {
        let n = take_while(chars, p + 7, |c| !js_space(c) && !matches!(c, '"' | '\'' | '<' | '>' | '`'));
        if n > 0 {
            return Some(Hit::FileUrl(p + 7 + n));
        }
    }
    let prev = if p > 0 { Some(chars[p - 1]) } else { None };
    let path_from = |prefix: usize| {
        let n = take_while(chars, p + prefix, is_path_char);
        (n > 0).then_some(p + prefix + n)
    };
    let c0 = chars[p];
    if prev.is_none_or(|b| !is_word(b)) && c0.is_ascii_alphabetic() && chars.get(p + 1) == Some(&':') && matches!(chars.get(p + 2), Some('\\' | '/')) {
        if let Some(end) = path_from(3) {
            return Some(Hit::Path { end, suffix: parse_suffix(chars, end) });
        }
    }
    if prev.is_none_or(|b| !(is_word(b) || matches!(b, '.' | '~' | '/' | '\\' | ':' | '-'))) && c0 == '/' {
        if let Some(end) = path_from(1) {
            return Some(Hit::Path { end, suffix: parse_suffix(chars, end) });
        }
    }
    if prev.is_none_or(|b| !(is_word(b) || matches!(b, '/' | '\\' | ':' | '.' | '@' | '-'))) {
        if let Some(end) = path_from(0) {
            return Some(Hit::Path { end, suffix: parse_suffix(chars, end) });
        }
    }
    None
}

pub fn find_links(text: &str) -> Vec<FoundLink> {
    let chars: Vec<char> = text.chars().collect();
    let mut at16 = Vec::with_capacity(chars.len() + 1);
    let mut n = 0;
    at16.push(0);
    for c in &chars {
        n += c.len_utf16();
        at16.push(n);
    }
    let slice = |a: usize, b: usize| chars[a..b].iter().collect::<String>();
    let mut out = Vec::new();
    let mut p = 0;
    while p < chars.len() {
        let Some(hit) = match_at(&chars, p) else {
            p += 1;
            continue;
        };
        match hit {
            Hit::Url(end) => {
                let url = trim_url(&slice(p, end));
                let len = url.chars().count();
                out.push(FoundLink { start: at16[p], end: at16[p + len], text: url.clone(), target: LinkTarget::Url { url } });
                p = end;
            }
            Hit::FileUrl(end) => {
                let raw = trim_url(&slice(p, end));
                let len = raw.chars().count();
                if let Some(path) = file_url_to_path(&raw) {
                    out.push(FoundLink { start: at16[p], end: at16[p + len], text: raw, target: LinkTarget::File { path, line: None, col: None } });
                }
                p = end;
            }
            Hit::Path { end, suffix } => {
                let raw = slice(p, end);
                let whole_end = suffix.as_ref().map_or(end, |s| s.end);
                if let Some((path, line, col)) = file_target(&raw, suffix.as_ref().map(|s| s.line.as_str()), suffix.as_ref().and_then(|s| s.col.as_deref())) {
                    let (stop, text) = if line.is_some() { (at16[whole_end], slice(p, whole_end)) } else { (at16[p] + path.encode_utf16().count(), path.clone()) };
                    out.push(FoundLink { start: at16[p], end: stop, text, target: LinkTarget::File { path, line, col } });
                }
                p = whole_end;
            }
        }
    }
    out
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let h = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(h, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn dot_segments(path: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    let segs: Vec<&str> = path.split('/').collect();
    for (i, s) in segs.iter().enumerate().skip(1) {
        let last = i == segs.len() - 1;
        match *s {
            "." | "%2e" | "%2E" => {
                if last {
                    stack.push("");
                }
            }
            ".." | ".%2e" | ".%2E" | "%2e." | "%2E." | "%2e%2e" | "%2E%2E" | "%2e%2E" | "%2E%2e" => {
                stack.pop();
                if last {
                    stack.push("");
                }
            }
            other => stack.push(other),
        }
    }
    format!("/{}", stack.join("/"))
}

pub fn file_url_to_path(url: &str) -> Option<String> {
    if url.len() < 5 || !url.is_char_boundary(5) || !url[..5].eq_ignore_ascii_case("file:") {
        return None;
    }
    let rest = url[5..].replace('\\', "/");
    let (host, path) = match rest.strip_prefix("//") {
        Some(a) => {
            let end = a.find(['/', '?', '#']).unwrap_or(a.len());
            (&a[..end], &a[end..])
        }
        None => ("", rest.as_str()),
    };
    let path = &path[..path.find(['?', '#']).unwrap_or(path.len())];
    let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
    if host.chars().any(|c| matches!(c, ' ' | '#' | '%' | ':' | '<' | '>' | '?' | '@' | '[' | '\\' | ']' | '^' | '|')) {
        return None;
    }
    let host = host.to_lowercase();
    let host = if host == "localhost" { String::new() } else { host };
    let decoded = percent_decode(&dot_segments(&path))?;
    if !host.is_empty() {
        return Some(format!("//{host}{decoded}"));
    }
    let b = decoded.as_bytes();
    if b.len() >= 4 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' && b[3] == b'/' {
        return Some(decoded[1..].to_string());
    }
    Some(decoded)
}

pub fn join_path(cwd: &str, rel: &str) -> String {
    let cb: Vec<char> = cwd.chars().collect();
    let has_drive = cb.len() >= 2 && cb[0].is_ascii_alphabetic() && cb[1] == ':';
    let sep = if cwd.contains('\\') || has_drive { "\\" } else { "/" };
    let drive: String = if has_drive { cb[..2].iter().collect() } else { String::new() };
    let rest: String = cb[drive.chars().count()..].iter().collect();
    let mut stack: Vec<&str> = Vec::new();
    for part in rest.split(['\\', '/']).chain(rel.split(['\\', '/'])) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            stack.pop();
        } else {
            stack.push(part);
        }
    }
    format!("{drive}{sep}{}", stack.join(sep))
}

pub fn resolve_link(link: &FoundLink, cwd: Option<&str>) -> Option<LinkTarget> {
    match &link.target {
        LinkTarget::Url { .. } => Some(link.target.clone()),
        LinkTarget::File { path, line, col } => {
            if is_absolute(path) || path.starts_with("//") {
                return Some(link.target.clone());
            }
            let cwd = cwd.filter(|c| !c.is_empty())?;
            Some(LinkTarget::File { path: join_path(cwd, path), line: *line, col: *col })
        }
    }
}

pub fn is_loopback_url(url: &str) -> bool {
    let Some(colon) = url.find(':') else { return false };
    let scheme = &url[..colon];
    if scheme.is_empty() || !scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) || !scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        return false;
    }
    let rest = url[colon + 1..].replace('\\', "/");
    let Some(auth) = rest.strip_prefix("//") else { return false };
    let auth = &auth[..auth.find(['/', '?', '#']).unwrap_or(auth.len())];
    let hostport = auth.rsplit('@').next().unwrap_or("");
    let host = if hostport.starts_with('[') {
        match hostport.find(']') {
            Some(i) => &hostport[..=i],
            None => return false,
        }
    } else {
        hostport.split(':').next().unwrap_or("")
    };
    matches!(host.to_lowercase().as_str(), "localhost" | "127.0.0.1" | "[::1]")
}

pub fn osc_link_uri(data: &str) -> Option<String> {
    let i = data.find(';')?;
    let uri = &data[i + 1..];
    (!uri.is_empty()).then(|| uri.to_string())
}
