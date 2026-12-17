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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkRule {
    #[default]
    Web,
    Local,
}

#[derive(Clone, Copy, Default)]
struct Memo {
    known: bool,
    from: usize,
    hit: Option<usize>,
}

impl Memo {
    fn get(&mut self, from: usize, find: impl FnOnce() -> Option<usize>) -> Option<usize> {
        let fresh = self.known && from >= self.from && self.hit.is_none_or(|h| h > from);
        if !fresh {
            *self = Memo { known: true, from, hit: find() };
        }
        self.hit
    }
}

struct Ticks {
    run: Vec<u32>,
    longest: Vec<u32>,
}

impl Ticks {
    fn of(src: &[char]) -> Ticks {
        if !src.contains(&'`') {
            return Ticks { run: Vec::new(), longest: Vec::new() };
        }
        let mut t = Ticks { run: vec![0; src.len() + 1], longest: vec![0; src.len() + 1] };
        for i in (0..src.len()).rev() {
            t.run[i] = if src[i] == '`' { t.run[i + 1] + 1 } else { 0 };
            t.longest[i] = t.longest[i + 1].max(t.run[i]);
        }
        t
    }

    fn close(&self, from: usize, ticks: usize) -> Option<usize> {
        let want = u32::try_from(ticks).ok()?;
        if *self.longest.get(from)? < want {
            return None;
        }
        (from..self.run.len()).find(|p| self.run[*p] >= want)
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
    parse_inline_with(src, LinkRule::Web)
}

pub fn parse_inline_with(src: &str, rule: LinkRule) -> Vec<Inline> {
    let chars: Vec<char> = src.chars().collect();
    inline_at(&chars, 0, rule)
}

fn inline_at(src: &[char], depth: usize, rule: LinkRule) -> Vec<Inline> {
    let mut out = Vec::new();
    let tick_runs = Ticks::of(src);
    let pairs = if rule == LinkRule::Local { super::link_local::bracket_pairs(src) } else { Vec::new() };
    let (mut strong, mut em) = ([Memo::default(); 2], [Memo::default(); 2]);
    let (mut bracket, mut paren_at) = (Memo::default(), Memo::default());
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
            let ticks = tick_runs.run[i] as usize;
            if let Some(end) = tick_runs.close(i + ticks, ticks) {
                flush!();
                out.push(Inline::Code { v: code_span(&src[i + ticks..end]) });
                i = end + ticks;
                continue;
            }
        }
        if depth < 4 && i + 1 < src.len() && (ch == '*' || ch == '_') && src[i + 1] == ch {
            let marker = [ch, ch];
            if let Some(end) = strong[usize::from(ch == '_')].get(i + 2, || find_close(src, i + 2, &marker)) {
                if end > i + 2 && src[i + 2] != ' ' {
                    flush!();
                    out.push(Inline::Strong { c: inline_at(&src[i + 2..end], depth + 1, rule) });
                    i = end + 2;
                    continue;
                }
            }
        }
        if depth < 4 && (ch == '*' || ch == '_') && src.get(i + 1) != Some(&' ') && src.get(i + 1) != Some(&ch) {
            let word_before = ch == '_' && i > 0 && is_word(src[i - 1]);
            let end = if word_before { None } else { em[usize::from(ch == '_')].get(i + 1, || find_close(src, i + 1, &[ch])) };
            if let Some(end) = end.filter(|e| *e > i + 1) {
                if !(ch == '_' && src.get(end + 1).is_some_and(|c| is_word(*c))) {
                    flush!();
                    out.push(Inline::Em { c: inline_at(&src[i + 1..end], depth + 1, rule) });
                    i = end + 1;
                    continue;
                }
            }
        }
        if ch == '[' && rule == LinkRule::Local {
            if let Some(l) = super::link_local::link_at(src, i, &pairs) {
                let label = &src[i + 1..l.close];
                if plain.ends_with('!') {
                    plain.pop();
                    plain.extend(label);
                } else {
                    flush!();
                    let inner = if depth < 4 { inline_at(label, depth + 1, rule) } else { vec![Inline::Text { v: label.iter().collect() }] };
                    match l.href {
                        Some(href) => out.push(Inline::Link { href, c: inner }),
                        None => out.extend(inner),
                    }
                }
                i = l.end;
                continue;
            }
        } else if ch == '[' {
            if let Some(close) = bracket.get(i + 1, || index_of(src, &[']'], i + 1)) {
                if src.get(close + 1) == Some(&'(') {
                    if let Some(paren) = paren_at.get(close + 2, || index_of(src, &[')'], close + 2)).filter(|p| *p > close) {
                        let href_raw: String = src[close + 2..paren].iter().collect();
                        let label = &src[i + 1..close];
                        flush!();
                        match safe_href(&href_raw) {
                            Some(href) => out.push(Inline::Link { href, c: inline_at(label, depth + 1, rule) }),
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
