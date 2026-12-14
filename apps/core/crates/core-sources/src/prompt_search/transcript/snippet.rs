use crate::prompt_search::nfc::fold_text;
use crate::prompt_search::text::snippet_of;

use super::TS_TEXT_WINDOW;

pub fn window_of<'a>(text: &'a str, terms: &[String]) -> &'a str {
    if text.len() <= TS_TEXT_WINDOW {
        return text;
    }
    let lower = text.to_ascii_lowercase();
    let pos = terms.iter().filter_map(|t| lower.find(t.as_str())).min().unwrap_or(0);
    let mut a = pos.saturating_sub(TS_TEXT_WINDOW / 2);
    while !text.is_char_boundary(a) {
        a -= 1;
    }
    let mut b = (a + TS_TEXT_WINDOW).min(text.len());
    while !text.is_char_boundary(b) {
        b -= 1;
    }
    &text[a..b]
}

fn hits_in(line: &str, terms: &[String]) -> usize {
    let f = fold_text(line);
    terms.iter().filter(|t| f.contains(t.as_str())).count()
}

pub fn snippet_lines(masked: &str, terms: &[String], max: usize) -> Option<Vec<String>> {
    let lines: Vec<&str> = masked.split('\n').map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut best: Option<usize> = None;
    let mut best_n = 0usize;
    for (i, l) in lines.iter().enumerate() {
        let n = hits_in(l, terms);
        if n > best_n {
            best_n = n;
            best = Some(i);
            if n == terms.len() {
                break;
            }
        }
    }
    let i = best?;
    let first = snippet_of(lines[i], terms, max);
    if let Some(next) = lines.get(i + 1) {
        return Some(vec![first, snippet_of(next, terms, max)]);
    }
    if let Some(prev) = i.checked_sub(1).and_then(|j| lines.get(j)) {
        return Some(vec![snippet_of(prev, terms, max), first]);
    }
    Some(vec![first])
}

pub fn one_line(text: &str, terms: &[String], max: usize) -> String {
    snippet_of(text, terms, max)
}
