use crate::lang::Lang;
use crate::paint::paint;
use crate::scope::{scope_of, Scope};
use crate::Span;
use std::ops::Range;
use std::sync::Arc;
use streaming_iterator::StreamingIterator;
use tree_sitter::{InputEdit, Parser, Point, Query, QueryCursor, Tree};

pub struct Highlighter {
    lang: Lang,
    parser: Parser,
    query: Arc<Query>,
    scopes: Vec<Option<Scope>>,
    text: String,
    tree: Option<Tree>,
}

impl Highlighter {
    pub fn new(lang: Lang) -> Option<Highlighter> {
        let mut parser = Parser::new();
        parser.set_language(&lang.language()).ok()?;
        let query = lang.query()?;
        let scopes = query
            .capture_names()
            .iter()
            .map(|n| scope_of(n))
            .collect();
        Some(Highlighter {
            lang,
            parser,
            query,
            scopes,
            text: String::new(),
            tree: None,
        })
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
        self.tree = self.parser.parse(&self.text, None);
    }

    pub fn edit(&mut self, start: usize, old_len: usize, replacement: &str) -> bool {
        let old_end = start.saturating_add(old_len);
        if old_end > self.text.len()
            || !self.text.is_char_boundary(start)
            || !self.text.is_char_boundary(old_end)
        {
            return false;
        }
        let start_position = point_at(&self.text, start);
        let old_end_position = point_at(&self.text, old_end);
        self.text.replace_range(start..old_end, replacement);
        let new_end = start + replacement.len();
        let new_end_position = point_at(&self.text, new_end);
        if let Some(tree) = self.tree.as_mut() {
            tree.edit(&InputEdit {
                start_byte: start,
                old_end_byte: old_end,
                new_end_byte: new_end,
                start_position,
                old_end_position,
                new_end_position,
            });
        }
        self.tree = self.parser.parse(&self.text, self.tree.as_ref());
        true
    }

    pub fn highlight(&self, range: Range<usize>) -> Vec<Span> {
        let Some(tree) = self.tree.as_ref() else {
            return Vec::new();
        };
        let end = range.end.min(self.text.len());
        let start = range.start.min(end);
        if start == end {
            return Vec::new();
        }
        let mut cursor = QueryCursor::new();
        cursor.set_byte_range(start..end);
        let mut caps: Vec<(usize, usize, usize, Scope)> = Vec::new();
        let mut it = cursor.matches(&self.query, tree.root_node(), self.text.as_bytes());
        while let Some(m) = it.next() {
            for c in m.captures() {
                let Some(scope) = self.scopes[c.index as usize] else {
                    continue;
                };
                let n = c.node;
                let (s, e) = (n.start_byte().max(start), n.end_byte().min(end));
                if s < e {
                    caps.push((m.pattern_index, s, e, scope));
                }
            }
        }
        paint(caps)
    }
}

fn point_at(text: &str, byte: usize) -> Point {
    let head = &text.as_bytes()[..byte];
    let row = head.iter().filter(|b| **b == b'\n').count();
    let line_start = head.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    Point {
        row,
        column: byte - line_start,
    }
}
