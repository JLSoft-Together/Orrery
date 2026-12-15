use serde::{Deserialize, Serialize};

pub const WORD_DIFF_LIMIT: usize = 250_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordMark {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WordMode {
    #[default]
    Words,
    Chars,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordDiff {
    pub old: Vec<Vec<WordMark>>,
    pub new: Vec<Vec<WordMark>>,
}

struct Tok<'a> {
    text: &'a str,
    line: usize,
    start: usize,
    len16: usize,
}

fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

fn class(c: char) -> u8 {
    if c.is_ascii_alphanumeric() || c == '_' {
        0
    } else if js_space(c) {
        1
    } else {
        2
    }
}

fn tokenize<'a>(lines: &'a [String], mode: WordMode) -> Vec<Tok<'a>> {
    let mut out = Vec::new();
    for (line, text) in lines.iter().enumerate() {
        let mut pos16 = 0usize;
        let mut open: Option<(usize, usize, u8)> = None;
        let flush = |open: &mut Option<(usize, usize, u8)>, end: usize, end16: usize, out: &mut Vec<Tok<'a>>| {
            if let Some((b, s16, _)) = open.take() {
                out.push(Tok { text: &text[b..end], line, start: s16, len16: end16 - s16 });
            }
        };
        for (b, c) in text.char_indices() {
            let w16 = c.len_utf16();
            let cl = if mode == WordMode::Chars { 2 } else { class(c) };
            match open {
                Some((_, _, oc)) if oc == cl && cl != 2 => {}
                _ => {
                    flush(&mut open, b, pos16, &mut out);
                    open = Some((b, pos16, cl));
                }
            }
            pos16 += w16;
            if cl == 2 {
                flush(&mut open, b + c.len_utf8(), pos16, &mut out);
            }
        }
        flush(&mut open, text.len(), pos16, &mut out);
    }
    out
}

fn marks(toks: &[Tok<'_>], keep: &[bool], line_count: usize) -> Vec<Vec<WordMark>> {
    let mut out: Vec<Vec<WordMark>> = vec![Vec::new(); line_count];
    for (k, t) in toks.iter().enumerate() {
        if keep[k] {
            continue;
        }
        let list = &mut out[t.line];
        let end = t.start + t.len16;
        match list.last_mut() {
            Some(last) if last.end == t.start => last.end = end,
            _ => list.push(WordMark { start: t.start, end }),
        }
    }
    out
}

pub fn word_diff(old_lines: &[String], new_lines: &[String], mode: WordMode) -> Option<WordDiff> {
    let a = tokenize(old_lines, mode);
    let b = tokenize(new_lines, mode);
    let mut head = 0;
    while head < a.len() && head < b.len() && a[head].text == b[head].text {
        head += 1;
    }
    let mut tail = 0;
    while tail < a.len() - head && tail < b.len() - head && a[a.len() - 1 - tail].text == b[b.len() - 1 - tail].text {
        tail += 1;
    }
    let ai = &a[head..a.len() - tail];
    let bi = &b[head..b.len() - tail];
    let (n, m) = (ai.len(), bi.len());
    if n * m > WORD_DIFF_LIMIT {
        return if mode == WordMode::Chars { word_diff(old_lines, new_lines, WordMode::Words) } else { None };
    }
    let mut keep_a = vec![false; n];
    let mut keep_b = vec![false; m];
    if n > 0 && m > 0 {
        let w = m + 1;
        let mut dp = vec![0u32; (n + 1) * w];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                dp[i * w + j] = if ai[i].text == bi[j].text { dp[(i + 1) * w + j + 1] + 1 } else { dp[(i + 1) * w + j].max(dp[i * w + j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if ai[i].text == bi[j].text {
                keep_a[i] = true;
                keep_b[j] = true;
                i += 1;
                j += 1;
            } else if dp[(i + 1) * w + j] >= dp[i * w + j + 1] {
                i += 1;
            } else {
                j += 1;
            }
        }
    }
    Some(WordDiff { old: marks(ai, &keep_a, old_lines.len()), new: marks(bi, &keep_b, new_lines.len()) })
}
