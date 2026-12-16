use super::{Lang, LineState, START, Span, SyntaxKind, line_states, tokenize};
use core_syntax::{Highlighter, Lang as CoreLang, Scope, within_limit};
use std::ops::Range;

pub const WINDOW_LINES: usize = 128;

enum Engine {
    Tree(Box<Highlighter>),
    Legacy(Lang, Vec<LineState>),
    Plain,
}

pub struct CodeSyntax {
    engine: Engine,
    starts: Vec<usize>,
    window: Range<usize>,
    cache: Vec<Vec<Span>>,
    limited: bool,
}

pub fn kind_of(scope: Scope) -> SyntaxKind {
    match scope {
        Scope::Keyword => SyntaxKind::Keyword,
        Scope::String => SyntaxKind::String,
        Scope::Number => SyntaxKind::Number,
        Scope::Comment => SyntaxKind::Comment,
        Scope::Type => SyntaxKind::Type,
        Scope::Func => SyntaxKind::Function,
        Scope::Var => SyntaxKind::Key,
        Scope::Punct => SyntaxKind::Punct,
    }
}

fn line_starts(text: &str) -> Vec<usize> {
    let mut out = vec![0];
    out.extend(text.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1));
    out
}

fn core_name(path: &str) -> &str {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(_, ext)| ext)
}

impl CodeSyntax {
    pub fn new(path: &str, text: &str) -> CodeSyntax {
        let core = CoreLang::from_name(core_name(path));
        let legacy = Lang::detect(path);
        let limited = !within_limit(text) && (core.is_some() || legacy.is_some());
        let starts = line_starts(text);
        let engine = if limited {
            Engine::Plain
        } else if let Some(mut h) = core.and_then(Highlighter::new) {
            h.set_text(text);
            Engine::Tree(Box::new(h))
        } else if let Some(l) = legacy {
            Engine::Legacy(l, line_states(l, text.split('\n').map(|s| s.strip_suffix('\r').unwrap_or(s))))
        } else {
            Engine::Plain
        };
        CodeSyntax { engine, starts, window: 0..0, cache: Vec::new(), limited }
    }

    pub fn is_limited(&self) -> bool {
        self.limited
    }

    pub fn is_plain(&self) -> bool {
        matches!(self.engine, Engine::Plain)
    }

    pub fn is_tree(&self) -> bool {
        matches!(self.engine, Engine::Tree(_))
    }

    pub fn line_count(&self) -> usize {
        self.starts.len()
    }

    pub fn edit(&mut self, start: usize, old_len: usize, replacement: &str) -> bool {
        let Engine::Tree(h) = &mut self.engine else { return false };
        if !h.edit(start, old_len, replacement) {
            return false;
        }
        self.starts = line_starts(h.text());
        self.window = 0..0;
        self.cache.clear();
        true
    }

    pub fn line(&mut self, ix: usize, text: &str) -> Vec<Span> {
        match &self.engine {
            Engine::Plain => Vec::new(),
            Engine::Legacy(l, states) => tokenize(*l, text, states.get(ix).copied().unwrap_or(START)).0,
            Engine::Tree(_) => {
                if ix >= self.starts.len() {
                    return Vec::new();
                }
                if !self.window.contains(&ix) {
                    self.fill(ix);
                }
                self.cache.get(ix - self.window.start).cloned().unwrap_or_default()
            }
        }
    }

    fn fill(&mut self, ix: usize) {
        let Engine::Tree(h) = &self.engine else { return };
        let first = ix.saturating_sub(WINDOW_LINES / 4);
        let last = (first + WINDOW_LINES).min(self.starts.len());
        let text = h.text();
        let from = self.starts[first];
        let to = self.starts.get(last).copied().unwrap_or(text.len());
        let mut lines: Vec<Vec<Span>> = vec![Vec::new(); last - first];
        for s in h.highlight(from..to) {
            let mut at = self.starts.partition_point(|p| *p <= s.start).saturating_sub(1).max(first);
            while at < last && self.starts[at] < s.end {
                let begin = self.starts[at];
                let mut end = self.starts.get(at + 1).copied().unwrap_or(text.len());
                if end > begin && text.as_bytes()[end - 1] == b'\n' {
                    end -= 1;
                    if end > begin && text.as_bytes()[end - 1] == b'\r' {
                        end -= 1;
                    }
                }
                let (a, b) = (s.start.max(begin), s.end.min(end));
                if a < b {
                    lines[at - first].push(Span { range: a - begin..b - begin, kind: kind_of(s.scope) });
                }
                at += 1;
            }
        }
        self.window = first..last;
        self.cache = lines;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rust_text() -> String {
        "fn main() {\n    let s = \"tiếng\";\r\n    /* a\n b */\n}\n".to_owned()
    }

    #[test]
    fn tree_spans_are_line_relative_and_on_boundaries() {
        let text = rust_text();
        let mut c = CodeSyntax::new("a.rs", &text);
        assert!(c.is_tree());
        let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
        let mut kinds = Vec::new();
        for (ix, l) in lines.iter().enumerate() {
            for s in c.line(ix, l) {
                assert!(s.range.end <= l.len() && l.is_char_boundary(s.range.start) && l.is_char_boundary(s.range.end), "{ix} {l:?}");
                kinds.push((l[s.range.clone()].to_owned(), s.kind));
            }
        }
        assert!(kinds.iter().any(|(t, k)| t == "fn" && *k == SyntaxKind::Keyword));
        assert!(kinds.iter().any(|(t, k)| t.contains("tiếng") && *k == SyntaxKind::String));
        assert!(kinds.iter().any(|(t, k)| t.contains("/*") && *k == SyntaxKind::Comment));
        assert!(kinds.iter().any(|(t, k)| t.contains("b */") && *k == SyntaxKind::Comment));
    }

    #[test]
    fn multi_line_comment_continues_into_next_line() {
        let text = "/* a\nb\nc */\nlet x = 1;\n";
        let mut c = CodeSyntax::new("a.rs", text);
        let mid = c.line(1, "b");
        assert_eq!(mid.len(), 1);
        assert_eq!((mid[0].range.clone(), mid[0].kind), (0..1, SyntaxKind::Comment));
    }

    #[test]
    fn swift_is_highlighted_by_tree_or_legacy_fallback() {
        let mut c = CodeSyntax::new("a.swift", "let x = 1\n");
        assert!(!c.is_plain());
        assert!(!c.line(0, "let x = 1").is_empty());
    }

    #[test]
    fn unknown_extension_is_plain_not_limited() {
        let c = CodeSyntax::new("a.unknownext", "hello");
        assert!(c.is_plain() && !c.is_limited());
    }

    #[test]
    fn over_limit_file_is_plain_and_flagged() {
        let text = "let x = 1;\n".repeat(core_syntax::MAX_FILE_BYTES / 10);
        let mut c = CodeSyntax::new("a.rs", &text);
        assert!(c.is_plain() && c.is_limited());
        assert!(c.line(0, "let x = 1;").is_empty());
    }

    #[test]
    fn edit_updates_spans() {
        let mut c = CodeSyntax::new("a.rs", "let x = 1;\n");
        assert!(c.edit(0, 3, "fn"));
        assert_eq!(c.line_count(), 2);
        let spans = c.line(0, "fn x = 1;");
        assert!(spans.iter().any(|s| s.range == (0..2) && s.kind == SyntaxKind::Keyword));
        assert!(!c.edit(1000, 1, ""));
    }

    #[test]
    fn only_window_is_computed() {
        let text = "let x = 1;\n".repeat(5000);
        let mut c = CodeSyntax::new("a.rs", &text);
        c.line(2500, "let x = 1;");
        assert!(c.window.len() <= WINDOW_LINES && c.window.contains(&2500));
        assert_eq!(c.cache.len(), c.window.len());
    }

    #[test]
    fn scope_maps_every_kind() {
        for s in Scope::ALL {
            let _ = kind_of(s);
        }
        assert_eq!(kind_of(Scope::Punct), SyntaxKind::Punct);
        assert_eq!(kind_of(Scope::Var), SyntaxKind::Key);
    }
}
