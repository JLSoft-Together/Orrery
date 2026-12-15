use crate::js::{collapse_space, cut_utf16, js_space, js_trim};

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn word_at(t: &[char], i: usize) -> bool {
    t.get(i).is_some_and(|c| word(*c))
}

fn boundary(t: &[char], i: usize) -> bool {
    (i > 0 && word_at(t, i - 1)) != word_at(t, i)
}

fn run_end(t: &[char], from: usize, class: impl Fn(char) -> bool) -> usize {
    let mut e = from;
    while t.get(e).is_some_and(|c| class(*c)) {
        e += 1;
    }
    e
}

fn starts_ci(t: &[char], i: usize, kw: &str) -> bool {
    let k: Vec<char> = kw.chars().collect();
    t.len() >= i + k.len() && t[i..i + k.len()].iter().zip(&k).all(|(a, b)| a.to_ascii_lowercase() == *b)
}

fn starts_cs(t: &[char], i: usize, kw: &str) -> bool {
    let k: Vec<char> = kw.chars().collect();
    t.len() >= i + k.len() && t[i..i + k.len()] == k[..]
}

fn skip_space(t: &[char], i: usize) -> usize {
    run_end(t, i, js_space)
}

type Matcher<'a> = &'a dyn Fn(&[char], usize) -> Option<(usize, String)>;

fn replace_all(text: &str, m: Matcher) -> String {
    let t: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut p = 0;
    while p < t.len() {
        match m(&t, p) {
            Some((end, rep)) if end > p => {
                out.push_str(&rep);
                p = end;
            }
            _ => {
                out.push(t[p]);
                p += 1;
            }
        }
    }
    out
}

fn bearer(t: &[char], p: usize) -> Option<(usize, String)> {
    if !boundary(t, p) {
        return None;
    }
    let kw = ["bearer", "basic", "token"].into_iter().find(|k| starts_ci(t, p, k))?;
    let after = p + kw.len();
    let s = skip_space(t, after);
    if s == after {
        return None;
    }
    let e = run_end(t, s, |c| c.is_ascii_alphanumeric() || "._~+/=-".contains(c));
    if e - s < 8 {
        return None;
    }
    let head: String = t[p..after].iter().collect();
    Some((e, format!("{head} [redacted]")))
}

const KEY_WORDS: [&str; 10] = ["api_key", "api-key", "apikey", "token", "secret", "password", "passwd", "authorization", "auth", "session"];

fn key_value(t: &[char], p: usize) -> Option<(usize, String)> {
    if !boundary(t, p) {
        return None;
    }
    for kw in KEY_WORDS.iter().copied().chain(["cookie"]) {
        if !starts_ci(t, p, kw) {
            continue;
        }
        let mut i = p + kw.chars().count();
        if matches!(t.get(i), Some('"' | '\'')) {
            i += 1;
        }
        i = skip_space(t, i);
        if !matches!(t.get(i), Some(':' | '=')) {
            continue;
        }
        i = skip_space(t, i + 1);
        if matches!(t.get(i), Some('"' | '\'')) {
            i += 1;
        }
        let e = run_end(t, i, |c| !js_space(c) && !matches!(c, '"' | '\'' | ',' | ';'));
        if e == i {
            continue;
        }
        let head: String = t[p..i].iter().collect();
        return Some((e, format!("{head}[redacted]")));
    }
    None
}

fn email(t: &[char], p: usize) -> Option<(usize, String)> {
    if !boundary(t, p) {
        return None;
    }
    let e = run_end(t, p, |c| c.is_ascii_alphanumeric() || "._%+-".contains(c));
    if e == p || t.get(e) != Some(&'@') {
        return None;
    }
    let s = e + 1;
    let m = run_end(t, s, |c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    for q in (s + 1..m).rev() {
        if t[q] != '.' {
            continue;
        }
        let tl = run_end(t, q + 1, |c| c.is_ascii_alphabetic());
        for w in (q + 3..=tl).rev() {
            if !word_at(t, w) {
                return Some((w, "[email]".into()));
            }
        }
    }
    None
}

fn hex(t: &[char], p: usize) -> Option<(usize, String)> {
    if !boundary(t, p) {
        return None;
    }
    let e = run_end(t, p, |c| c.is_ascii_hexdigit());
    (e - p >= 32 && !word_at(t, e)).then(|| (e, "[redacted]".into()))
}

fn base64(t: &[char], p: usize) -> Option<(usize, String)> {
    if !boundary(t, p) {
        return None;
    }
    let cls = |c: char| c.is_ascii_alphanumeric() || c == '+' || c == '/';
    let e = run_end(t, p, cls);
    if e - p < 32 {
        return None;
    }
    let c = run_end(t, e, |c| c == '=').min(e + 2);
    let ok = t.get(c).is_none_or(|n| !cls(*n) && *n != '=');
    ok.then(|| (c, "[redacted]".into()))
}

fn run_min(t: &[char], i: usize, min: usize, class: impl Fn(char) -> bool) -> Option<usize> {
    let e = run_end(t, i, class);
    (e - i >= min).then_some(e)
}

fn secret(t: &[char], p: usize) -> Option<(usize, String)> {
    if !boundary(t, p) {
        return None;
    }
    let idc = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let alnum = |c: char| c.is_ascii_alphanumeric();
    let end = if starts_cs(t, p, "sk-") {
        run_min(t, p + 3, 8, idc)
    } else if starts_cs(t, p, "gh") && matches!(t.get(p + 2), Some('p' | 'o' | 'u' | 's' | 'r')) && t.get(p + 3) == Some(&'_') {
        run_min(t, p + 4, 16, alnum)
    } else if starts_cs(t, p, "github_pat_") {
        run_min(t, p + 11, 16, |c| alnum(c) || c == '_')
    } else if starts_cs(t, p, "xox") && matches!(t.get(p + 3), Some('a' | 'b' | 'p' | 'r' | 's')) && t.get(p + 4) == Some(&'-') {
        run_min(t, p + 5, 8, |c| alnum(c) || c == '-')
    } else if starts_cs(t, p, "AKIA") {
        run_min(t, p + 4, 12, |c| c.is_ascii_digit() || c.is_ascii_uppercase())
    } else if starts_cs(t, p, "eyJ") {
        let a = run_min(t, p + 3, 8, idc).filter(|e| t.get(*e) == Some(&'.'));
        let b = a.and_then(|e| run_min(t, e + 1, 8, idc)).filter(|e| t.get(*e) == Some(&'.'));
        b.and_then(|e| run_min(t, e + 1, 8, idc))
    } else {
        None
    };
    end.map(|e| (e, "[redacted]".into()))
}

const PARAM_KEYS: [&str; 12] = ["token", "access_token", "id_token", "key", "api_key", "apikey", "secret", "password", "passwd", "auth", "sig", "signature"];

fn secret_param(t: &[char], p: usize) -> Option<(usize, String)> {
    if !matches!(t.get(p), Some('?' | '&')) {
        return None;
    }
    for kw in PARAM_KEYS.iter().copied().chain(["code"]) {
        if !starts_ci(t, p + 1, kw) {
            continue;
        }
        let i = p + 1 + kw.len();
        if t.get(i) != Some(&'=') {
            continue;
        }
        let e = run_end(t, i + 1, |c| !matches!(c, '&' | '#' | '"' | '\'') && !js_space(c));
        if e == i + 1 {
            continue;
        }
        let head: String = t[p..=i].iter().collect();
        return Some((e, format!("{head}[redacted]")));
    }
    None
}

fn opaque(t: &[char], p: usize) -> Option<(usize, String)> {
    if !boundary(t, p) {
        return None;
    }
    let e = run_end(t, p, |c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    (p + 40..=e).rev().find(|q| boundary(t, *q)).map(|q| (q, "[redacted]".into()))
}

fn strip_ansi(text: &str) -> String {
    let t: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < t.len() {
        if t[i] == '\u{1b}' && t.get(i + 1) == Some(&'[') {
            let a = run_end(&t, i + 2, |c| ('0'..='?').contains(&c));
            let b = run_end(&t, a, |c| (' '..='/').contains(&c));
            if t.get(b).is_some_and(|c| ('@'..='~').contains(c)) {
                i = b + 1;
                continue;
            }
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

fn truncate(s: &str, max: usize) -> String {
    if s.encode_utf16().count() > max {
        format!("{}…", cut_utf16(s, max.saturating_sub(1)))
    } else {
        s.to_string()
    }
}

pub fn sanitize(text: &str, max: usize) -> String {
    let no_ansi = strip_ansi(text);
    let ctl: String = no_ansi.chars().map(|c| if matches!(c, '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{7f}') { ' ' } else { c }).collect();
    let clean = js_trim(&collapse_space(&ctl)).to_string();
    let clean = replace_all(&clean, &secret);
    let clean = replace_all(&clean, &secret_param);
    let clean = replace_all(&clean, &opaque);
    truncate(&clean, max)
}

pub fn redact_line(text: &str, max: usize) -> String {
    let masked = replace_all(text, &bearer);
    let masked = replace_all(&masked, &key_value);
    let masked = replace_all(&masked, &email);
    let masked = replace_all(&masked, &hex);
    let masked = replace_all(&masked, &base64);
    sanitize(&masked, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_secret_shapes() {
        let out = redact_line("Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.abc mail bob@corp.io key 0123456789abcdef0123456789abcdef api_key=xyz", 300);
        assert!(!out.contains("eyJ") && !out.contains("bob@corp") && !out.contains("0123456789abcdef") && !out.contains("xyz"));
        assert!(out.contains("[email]"));
    }

    #[test]
    fn bearer_keeps_original_case() {
        assert_eq!(redact_line("a BEARER abcdefgh12 b", 300), "a BEARER [redacted] b");
    }

    #[test]
    fn param_and_truncate() {
        assert_eq!(sanitize("x?token=abc&y=1", 300), "x?token=[redacted]&y=1");
        assert_eq!(sanitize("abcdef", 4), "abc…");
    }
}
