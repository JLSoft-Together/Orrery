use serde::{Deserialize, Serialize};

use crate::js::js_trim;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Inline {
    Text { v: String },
    Code { v: String },
    Strong { c: Vec<Inline> },
    Em { c: Vec<Inline> },
    Link { href: String, c: Vec<Inline> },
}

pub fn safe_href(url: &str) -> Option<String> {
    let t = js_trim(url);
    let lower = t.to_ascii_lowercase();
    (lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")).then(|| t.to_string())
}

fn push_text(out: &mut Vec<Inline>, v: &str) {
    if v.is_empty() {
        return;
    }
    if let Some(Inline::Text { v: last }) = out.last_mut() {
        last.push_str(v);
    } else {
        out.push(Inline::Text { v: v.to_string() });
    }
}

fn index_of(src: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || src.len() < needle.len() {
        return None;
    }
    (from..=src.len() - needle.len()).find(|&i| src[i..i + needle.len()] == *needle)
}

fn find_close(src: &[char], from: usize, marker: &[char]) -> Option<usize> {
    let mut at = index_of(src, marker, from);
    while let Some(a) = at {
        if a > from && src[a - 1] != ' ' {
            return Some(a);
        }
        at = index_of(src, marker, a + 1);
    }
    None
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn code_span(inner: &[char]) -> String {
    let flat = inner.len() >= 2 && inner[0] == ' ' && inner[inner.len() - 1] == ' ' && !inner[1..inner.len() - 1].iter().any(|c| is_line_end(*c));
    let slice = if flat { &inner[1..inner.len() - 1] } else { inner };
    slice.iter().collect()
}

pub fn parse_inline(src: &str) -> Vec<Inline> {
    let chars: Vec<char> = src.chars().collect();
    inline_at(&chars, 0)
}

fn inline_at(src: &[char], depth: usize) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut i = 0;
    let mut plain = String::new();
    macro_rules! flush {
        () => {
            push_text(&mut out, &plain);
            plain.clear();
        };
    }
    while i < src.len() {
        let ch = src[i];
        if ch == '\\' && i + 1 < src.len() && "\\`*_[]()#>~|-".contains(src[i + 1]) {
            plain.push(src[i + 1]);
            i += 2;
            continue;
        }
        if ch == '`' {
            let mut ticks = 1;
            while src.get(i + ticks) == Some(&'`') {
                ticks += 1;
            }
            let marker = vec!['`'; ticks];
            if let Some(end) = index_of(src, &marker, i + ticks) {
                flush!();
                out.push(Inline::Code { v: code_span(&src[i + ticks..end]) });
                i = end + ticks;
                continue;
            }
        }
        if depth < 4 && i + 1 < src.len() && (ch == '*' || ch == '_') && src[i + 1] == ch {
            let marker = [ch, ch];
            if let Some(end) = find_close(src, i + 2, &marker) {
                if end > i + 2 && src[i + 2] != ' ' {
                    flush!();
                    out.push(Inline::Strong { c: inline_at(&src[i + 2..end], depth + 1) });
                    i = end + 2;
                    continue;
                }
            }
        }
        if depth < 4 && (ch == '*' || ch == '_') && src.get(i + 1) != Some(&' ') && src.get(i + 1) != Some(&ch) {
            let word_before = ch == '_' && i > 0 && is_word(src[i - 1]);
            let end = if word_before { None } else { find_close(src, i + 1, &[ch]) };
            if let Some(end) = end.filter(|e| *e > i + 1) {
                if !(ch == '_' && src.get(end + 1).is_some_and(|c| is_word(*c))) {
                    flush!();
                    out.push(Inline::Em { c: inline_at(&src[i + 1..end], depth + 1) });
                    i = end + 1;
                    continue;
                }
            }
        }
        if ch == '[' {
            if let Some(close) = index_of(src, &[']'], i + 1) {
                if src.get(close + 1) == Some(&'(') {
                    if let Some(paren) = index_of(src, &[')'], close + 2).filter(|p| *p > close) {
                        let href_raw: String = src[close + 2..paren].iter().collect();
                        let label = &src[i + 1..close];
                        flush!();
                        match safe_href(&href_raw) {
                            Some(href) => out.push(Inline::Link { href, c: inline_at(label, depth + 1) }),
                            None => push_text(&mut out, &label.iter().collect::<String>()),
                        }
                        i = paren + 1;
                        continue;
                    }
                }
            }
        }
        plain.push(ch);
        i += 1;
    }
    flush!();
    out
}
