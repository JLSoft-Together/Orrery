use std::sync::LazyLock;

use regex::Regex;

macro_rules! ws {
    () => {
        r"\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}"
    };
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("redact regex")
}

static ANSI_CSI: LazyLock<Regex> = LazyLock::new(|| re(r"\x1b\[[0-?]*[ -/]*[@-~]"));
static CONTROL: LazyLock<Regex> = LazyLock::new(|| re(r"[\x00-\x08\x0B-\x1F\x7F]"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| re(concat!("[", ws!(), "]+")));
static SECRET: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?-u:\b)(?:sk-[A-Za-z0-9_-]{8,}|gh[pousr]_[A-Za-z0-9]{16,}|github_pat_[A-Za-z0-9_]{16,}|xox[abprs]-[A-Za-z0-9-]{8,}|AKIA[0-9A-Z]{12,}|eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,})")
});
static SECRET_PARAM: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"([?&](?i-u:token|access_token|id_token|key|api_key|apikey|secret|password|passwd|auth|sig|signature|code)=)[^&#",
        ws!(),
        r#""']+"#
    ))
});
static OPAQUE: LazyLock<Regex> = LazyLock::new(|| re(r"(?-u:\b)[A-Za-z0-9_-]{40,}(?-u:\b)"));
static BEARER: LazyLock<Regex> =
    LazyLock::new(|| re(concat!(r"(?-u:\b)((?i-u:bearer|basic|token))[", ws!(), r"]+[A-Za-z0-9._~+/=-]{8,}")));
static KEY_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r#"(?-u:\b)((?i-u:api[_-]?key|token|secret|password|passwd|authorization|auth|session|cookie)["']?["#,
        ws!(),
        r"]*[:=][",
        ws!(),
        r#"]*["']?)[^"#,
        ws!(),
        r#""',;]+"#
    ))
});
static EMAIL: LazyLock<Regex> = LazyLock::new(|| re(r"(?-u:\b)[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}(?-u:\b)"));
static HEX: LazyLock<Regex> = LazyLock::new(|| re(r"(?-u:\b)[0-9a-fA-F]{32,}(?-u:\b)"));

pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\x0B' | '\x0C' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

pub fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

pub fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

pub fn truncate(text: &str, max: usize) -> String {
    let len = utf16_len(text);
    if len <= max {
        return text.to_owned();
    }
    let keep = if max == 0 { len - 1 } else { max - 1 };
    let mut out = String::with_capacity(text.len().min(keep * 4) + 3);
    let mut used = 0;
    for c in text.chars() {
        used += c.len_utf16();
        if used > keep {
            break;
        }
        out.push(c);
    }
    out.push('…');
    out
}

pub fn sanitize(text: &str, max: usize) -> String {
    let s = ANSI_CSI.replace_all(text, "");
    let s = CONTROL.replace_all(&s, " ");
    let s = SPACES.replace_all(&s, " ");
    let s = js_trim(&s);
    let s = SECRET.replace_all(s, "[redacted]");
    let s = SECRET_PARAM.replace_all(&s, "${1}[redacted]");
    let s = OPAQUE.replace_all(&s, "[redacted]");
    truncate(&s, max)
}

fn is_b64(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'+' || b == b'/'
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn base64_at(b: &[u8], i: usize) -> Option<usize> {
    let prev_word = i > 0 && is_word(b[i - 1]);
    let cur_word = b.get(i).is_some_and(|&c| is_word(c));
    if prev_word == cur_word {
        return None;
    }
    let mut j = i;
    while j < b.len() && is_b64(b[j]) {
        j += 1;
    }
    if j - i < 32 {
        return None;
    }
    let mut k = j;
    while k < b.len() && k - j < 2 && b[k] == b'=' {
        k += 1;
    }
    match b.get(k) {
        Some(&n) if is_b64(n) || n == b'=' => None,
        _ => Some(k),
    }
}

fn mask_base64(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut i = 0;
    while i < b.len() {
        if !text.is_char_boundary(i) {
            i += 1;
            continue;
        }
        if let Some(end) = base64_at(b, i) {
            out.push_str(&text[last..i]);
            out.push_str("[redacted]");
            last = end;
            i = end;
            continue;
        }
        i += 1;
    }
    out.push_str(&text[last..]);
    out
}

pub fn redact_line(text: &str, max: usize) -> String {
    let s = BEARER.replace_all(text, "${1} [redacted]");
    let s = KEY_VALUE.replace_all(&s, "${1}[redacted]");
    let s = EMAIL.replace_all(&s, "[email]");
    let s = HEX.replace_all(&s, "[redacted]");
    let s = mask_base64(&s);
    sanitize(&s, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_counts_utf16_and_never_splits_a_char() {
        assert_eq!(truncate("abc", 3), "abc");
        assert_eq!(truncate("abcd", 3), "ab…");
        assert_eq!(truncate("ab😀cd", 4), "ab…");
        assert_eq!(truncate("ab😀cd", 5), "ab😀…");
        assert_eq!(truncate("abc", 0), "ab…");
    }

    #[test]
    fn base64_needs_a_clean_end() {
        let run = "A".repeat(32);
        assert_eq!(mask_base64(&format!("{run}==")), "[redacted]");
        assert_eq!(mask_base64(&format!("{run}===")), format!("{run}==="));
        assert_eq!(mask_base64(&format!("- /{run}")), "- /[redacted]");
        assert_eq!(mask_base64(&format!("x/{run}")), "[redacted]");
        assert_eq!(mask_base64(&format!("é{run} ")), "é[redacted] ");
    }
}
