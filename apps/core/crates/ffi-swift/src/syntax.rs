use core_syntax::{Highlighter, Lang, Scope, Span};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SyntaxSpanDto {
    pub start: u32,
    pub end: u32,
    pub scope: u8,
}

struct Offsets {
    utf16_at: Vec<u32>,
    byte_at: Vec<u32>,
}

impl Offsets {
    fn of(text: &str) -> Offsets {
        let mut utf16_at = vec![0u32; text.len() + 1];
        let mut byte_at = Vec::with_capacity(text.len() + 1);
        let mut units = 0u32;
        for (i, c) in text.char_indices() {
            for k in 0..c.len_utf8() {
                utf16_at[i + k] = units;
            }
            for _ in 0..c.len_utf16() {
                byte_at.push(i as u32);
            }
            units += c.len_utf16() as u32;
        }
        utf16_at[text.len()] = units;
        byte_at.push(text.len() as u32);
        Offsets { utf16_at, byte_at }
    }

    fn byte(&self, utf16: u32) -> usize {
        let i = (utf16 as usize).min(self.byte_at.len() - 1);
        self.byte_at[i] as usize
    }

    fn boundary(&self, utf16: u32) -> bool {
        let i = utf16 as usize;
        i < self.byte_at.len() && (i == 0 || self.byte_at[i] != self.byte_at[i - 1])
    }

    fn utf16(&self, byte: usize) -> u32 {
        self.utf16_at[byte.min(self.utf16_at.len() - 1)]
    }

    fn dto(&self, spans: Vec<Span>) -> Vec<SyntaxSpanDto> {
        spans
            .into_iter()
            .filter_map(|s| {
                let (start, end) = (self.utf16(s.start), self.utf16(s.end));
                (start < end).then_some(SyntaxSpanDto {
                    start,
                    end,
                    scope: scope_code(s.scope),
                })
            })
            .collect()
    }
}

fn scope_code(scope: Scope) -> u8 {
    Scope::ALL.iter().position(|s| *s == scope).unwrap_or(0) as u8
}

#[uniffi::export]
pub fn syntax_spans(lang: String, text: String, start: u32, end: u32) -> Vec<SyntaxSpanDto> {
    let offsets = Offsets::of(&text);
    let range = offsets.byte(start)..offsets.byte(end);
    offsets.dto(core_syntax::highlight(&lang, &text, range))
}

#[uniffi::export]
pub fn syntax_within_limit(text: String) -> bool {
    core_syntax::within_limit(&text)
}

#[uniffi::export]
pub fn syntax_supports(lang: String) -> bool {
    Lang::from_name(&lang).is_some()
}

struct State {
    h: Option<Highlighter>,
    offsets: Offsets,
    limited: bool,
}

#[derive(uniffi::Object)]
pub struct SyntaxHighlighter {
    state: Mutex<State>,
}

#[uniffi::export]
impl SyntaxHighlighter {
    #[uniffi::constructor]
    pub fn new(lang: String) -> Arc<SyntaxHighlighter> {
        let h = Lang::from_name(&lang).and_then(Highlighter::new);
        Arc::new(SyntaxHighlighter {
            state: Mutex::new(State {
                h,
                offsets: Offsets::of(""),
                limited: false,
            }),
        })
    }

    pub fn is_supported(&self) -> bool {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).h.is_some()
    }

    pub fn set_text(&self, text: String) {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.limited = !core_syntax::within_limit(&text);
        let kept = if s.limited { "" } else { text.as_str() };
        if let Some(h) = s.h.as_mut() {
            h.set_text(kept);
        }
        s.offsets = Offsets::of(kept);
    }

    pub fn is_limited(&self) -> bool {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).limited
    }

    pub fn edit(&self, start_utf16: u32, old_len_utf16: u32, replacement: String) -> bool {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if s.limited {
            return false;
        }
        let end_utf16 = start_utf16.saturating_add(old_len_utf16);
        if !s.offsets.boundary(start_utf16) || !s.offsets.boundary(end_utf16) {
            return false;
        }
        let start = s.offsets.byte(start_utf16);
        let end = s.offsets.byte(end_utf16);
        let State { h, offsets, limited } = &mut *s;
        let Some(h) = h.as_mut() else {
            return false;
        };
        if !h.edit(start, end - start, &replacement) {
            return false;
        }
        let text = h.text().to_owned();
        *limited = !core_syntax::within_limit(&text);
        if *limited {
            h.set_text("");
            *offsets = Offsets::of("");
            return false;
        }
        *offsets = Offsets::of(&text);
        true
    }

    pub fn highlight(&self, start_utf16: u32, end_utf16: u32) -> Vec<SyntaxSpanDto> {
        let s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let Some(h) = s.h.as_ref() else {
            return Vec::new();
        };
        if s.limited {
            return Vec::new();
        }
        let range = s.offsets.byte(start_utf16)..s.offsets.byte(end_utf16);
        s.offsets.dto(h.highlight(range))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16_slice(text: &str, s: &SyntaxSpanDto) -> String {
        let u: Vec<u16> = text.encode_utf16().collect();
        String::from_utf16(&u[s.start as usize..s.end as usize]).unwrap()
    }

    fn len16(text: &str) -> u32 {
        text.encode_utf16().count() as u32
    }

    const SRC: &str = "// Tiếng Việt 😀\nlet s = \"xin chào 😀\"; fn main() {}\n";

    #[test]
    fn offsets_round_trip_non_bmp_and_vietnamese() {
        let o = Offsets::of(SRC);
        for (i, c) in SRC.char_indices() {
            assert_eq!(o.byte(o.utf16(i)), i);
            let mid = o.utf16(i) + c.len_utf16() as u32;
            assert!(o.byte(mid) >= i);
        }
        assert_eq!(o.utf16(SRC.len()), len16(SRC));
    }

    #[test]
    fn spans_slice_back_in_utf16() {
        let spans = syntax_spans("rs".into(), SRC.into(), 0, len16(SRC));
        let strs: Vec<(String, u8)> = spans.iter().map(|s| (utf16_slice(SRC, s), s.scope)).collect();
        assert!(strs.iter().any(|(t, sc)| t.contains("😀") && t.starts_with("//") && *sc == 3));
        assert!(strs.iter().any(|(t, sc)| t == "\"xin chào 😀\"" && *sc == 1));
        assert!(strs.iter().any(|(t, sc)| t == "fn" && *sc == 0));
        assert!(spans.windows(2).all(|w| w[0].end <= w[1].start));
    }

    #[test]
    fn range_in_utf16_selects_window() {
        let from = SRC.encode_utf16().position(|u| u == b'f' as u16).unwrap_or(0) as u32;
        let tail = syntax_spans("rs".into(), SRC.into(), from, len16(SRC));
        assert!(tail.iter().all(|s| s.start >= from));
        assert!(!tail.is_empty());
    }

    #[test]
    fn unknown_lang_and_limit_are_empty() {
        assert!(syntax_spans("zzz".into(), "x".into(), 0, 1).is_empty());
        assert!(!syntax_supports("zzz".into()));
        assert!(syntax_supports("rs".into()));
        assert!(syntax_within_limit("abc".into()));
        let big = "a".repeat(core_syntax::MAX_FILE_BYTES + 1);
        assert!(!syntax_within_limit(big.clone()));
        let h = SyntaxHighlighter::new("rs".into());
        h.set_text(big);
        assert!(h.is_limited());
        assert!(!SyntaxHighlighter::new("zzz".into()).is_supported());
        assert!(h.is_supported());
        assert!(h.highlight(0, 10).is_empty());
    }

    #[test]
    fn incremental_edit_matches_full_parse() {
        let h = SyntaxHighlighter::new("rs".into());
        h.set_text(SRC.into());
        let at = SRC.encode_utf16().position(|u| u == b'x' as u16).unwrap() as u32;
        assert!(h.edit(at, 0, "Việt 😀 ".into()));
        let edited = SRC.replacen("xin", "Việt 😀 xin", 1);
        let full = syntax_spans("rs".into(), edited.clone(), 0, len16(&edited));
        assert_eq!(h.highlight(0, len16(&edited)), full);
    }

    #[test]
    fn edit_replaces_range_and_rejects_split_surrogate() {
        let h = SyntaxHighlighter::new("rs".into());
        h.set_text("let a = \"😀\";".into());
        let emoji = "let a = \"".encode_utf16().count() as u32;
        assert!(!h.edit(emoji + 1, 1, "x".into()));
        assert!(!h.edit(emoji, 1, "x".into()));
        assert!(!h.edit(9999, 0, "x".into()));
        assert!(!h.edit(emoji, 9999, "x".into()));
        assert!(h.edit(emoji, 2, "x".into()));
        let out = h.highlight(0, 100);
        assert!(out.iter().any(|s| s.scope == 1));
    }

    #[test]
    fn scope_codes_follow_all_order() {
        for (i, s) in Scope::ALL.iter().enumerate() {
            assert_eq!(scope_code(*s) as usize, i);
        }
    }
}
