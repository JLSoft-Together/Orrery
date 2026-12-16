mod engine;
mod grammar;
mod lang;
mod paint;
mod scope;

pub use engine::Highlighter;
pub use lang::{Lang, SUPPORTED};
pub use scope::Scope;
use std::ops::Range;

pub const MAX_HIGHLIGHT_CHARS: usize = 400_000;
pub const MAX_FILE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub scope: Scope,
}

pub fn within_limit(text: &str) -> bool {
    text.len() <= MAX_FILE_BYTES && text.encode_utf16().count() <= MAX_HIGHLIGHT_CHARS
}

pub fn highlight(lang: &str, text: &str, range: Range<usize>) -> Vec<Span> {
    let Some(lang) = Lang::from_name(lang) else {
        return Vec::new();
    };
    if !within_limit(text) {
        return Vec::new();
    }
    let Some(mut h) = Highlighter::new(lang) else {
        return Vec::new();
    };
    h.set_text(text);
    h.highlight(range)
}

#[cfg(test)]
mod tests;
