use super::editor_buf::{Buffer, Pos};

pub const INDENT: &str = "    ";
pub const HISTORY_MAX: usize = 500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sel {
    pub anchor: Pos,
    pub head: Pos,
}

impl Sel {
    pub fn caret(p: Pos) -> Sel {
        Sel { anchor: p, head: p }
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    pub fn range(&self) -> (Pos, Pos) {
        if self.anchor <= self.head { (self.anchor, self.head) } else { (self.head, self.anchor) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub start: usize,
    pub old: String,
    pub new: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Type,
    Delete,
    Other,
}

struct Group {
    changes: Vec<Change>,
    before: Sel,
    after: Sel,
    kind: Kind,
}

struct Marked {
    start: Pos,
    end: Pos,
    base_old: String,
    before: Sel,
}

#[derive(Default)]
pub struct EditorState {
    buf: Buffer,
    sel: Sel,
    goal: Option<usize>,
    undo: Vec<Group>,
    redo: Vec<Group>,
    log: Vec<Change>,
    marked: Option<Marked>,
}

impl EditorState {
    pub fn new(text: &str) -> EditorState {
        EditorState { buf: Buffer::new(text), ..EditorState::default() }
    }

    pub fn set_text(&mut self, text: &str) {
        *self = EditorState::new(text);
    }

    pub fn buf(&self) -> &Buffer {
        &self.buf
    }

    pub fn sel(&self) -> Sel {
        self.sel
    }

    pub fn is_composing(&self) -> bool {
        self.marked.is_some()
    }

    pub fn take_changes(&mut self) -> Vec<Change> {
        std::mem::take(&mut self.log)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn raw(&mut self, a: Pos, b: Pos, text: &str) -> Pos {
        let (a, b) = (self.buf.clamp(a), self.buf.clamp(b));
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        let start = self.buf.byte_of(a);
        let (old, end) = self.buf.replace(a, b, text);
        self.log.push(Change { start, old, new: text.to_owned() });
        end
    }

    fn record(&mut self, ch: Change, before: Sel, kind: Kind) {
        self.redo.clear();
        let after = self.sel;
        if kind != Kind::Other
            && let Some(g) = self.undo.last_mut()
            && g.kind == kind
            && g.after == before
        {
            g.changes.push(ch);
            g.after = after;
            return;
        }
        self.undo.push(Group { changes: vec![ch], before, after, kind });
        if self.undo.len() > HISTORY_MAX {
            self.undo.remove(0);
        }
    }

    fn edit(&mut self, a: Pos, b: Pos, text: &str, kind: Kind) {
        let before = self.sel;
        let n = self.log.len();
        let end = self.raw(a, b, text);
        let ch = self.log[n].clone();
        self.sel = Sel::caret(end);
        self.goal = None;
        self.record(ch, before, kind);
    }

    pub fn insert(&mut self, text: &str) {
        if self.marked.is_some() {
            return;
        }
        let text = text.replace('\r', "");
        let (a, b) = self.sel.range();
        if text.is_empty() && a == b {
            return;
        }
        let kind = if text.chars().count() == 1 && text != "\n" { Kind::Type } else { Kind::Other };
        self.edit(a, b, &text, kind);
    }

    pub fn newline(&mut self) {
        if self.marked.is_some() {
            return;
        }
        let (a, b) = self.sel.range();
        let indent = self.buf.indent_of(a.line);
        let keep = &indent[..indent.len().min(a.col)];
        let text = format!("\n{keep}");
        self.edit(a, b, &text, Kind::Other);
    }

    pub fn indent(&mut self) {
        self.insert(INDENT);
    }

    pub fn backspace(&mut self) -> bool {
        if self.marked.is_some() {
            return false;
        }
        let (a, b) = self.sel.range();
        if a != b {
            self.edit(a, b, "", Kind::Delete);
            return true;
        }
        if a == Pos::default() {
            return false;
        }
        let p = self.buf.prev(a);
        self.edit(p, a, "", Kind::Delete);
        true
    }

    pub fn delete_forward(&mut self) -> bool {
        if self.marked.is_some() {
            return false;
        }
        let (a, b) = self.sel.range();
        if a != b {
            self.edit(a, b, "", Kind::Delete);
            return true;
        }
        let n = self.buf.next(a);
        if n == a {
            return false;
        }
        self.edit(a, n, "", Kind::Delete);
        true
    }

    pub fn word_at_caret(&self) -> Option<String> {
        let (a, b) = self.sel.range();
        if a != b {
            let text = self.buf.slice(a, b);
            return (a.line == b.line && !text.trim().is_empty() && text.chars().count() <= 120).then(|| text.trim().to_owned());
        }
        let r = self.buf.word_at(self.sel.head);
        (r.start != r.end).then(|| self.buf.slice(r.start, r.end))
    }

    pub fn selected_text(&self) -> String {
        let (a, b) = self.sel.range();
        self.buf.slice(a, b)
    }

    pub fn cut(&mut self) -> Option<String> {
        if self.sel.is_empty() || self.marked.is_some() {
            return None;
        }
        let text = self.selected_text();
        let (a, b) = self.sel.range();
        self.edit(a, b, "", Kind::Other);
        Some(text)
    }

    fn revert(&mut self, ch: &Change) {
        let (a, b) = (self.buf.pos_of(ch.start), self.buf.pos_of(ch.start + ch.new.len()));
        self.raw(a, b, &ch.old);
    }

    fn reapply(&mut self, ch: &Change) {
        let (a, b) = (self.buf.pos_of(ch.start), self.buf.pos_of(ch.start + ch.old.len()));
        self.raw(a, b, &ch.new);
    }

    pub fn undo(&mut self) -> bool {
        if self.marked.is_some() {
            return false;
        }
        let Some(g) = self.undo.pop() else { return false };
        for ch in g.changes.iter().rev() {
            self.revert(ch);
        }
        self.sel = self.clamp_sel(g.before);
        self.goal = None;
        self.redo.push(g);
        true
    }

    pub fn redo(&mut self) -> bool {
        if self.marked.is_some() {
            return false;
        }
        let Some(g) = self.redo.pop() else { return false };
        for ch in &g.changes {
            self.reapply(ch);
        }
        self.sel = self.clamp_sel(g.after);
        self.goal = None;
        self.undo.push(g);
        true
    }

    fn clamp_sel(&self, s: Sel) -> Sel {
        Sel { anchor: self.buf.clamp(s.anchor), head: self.buf.clamp(s.head) }
    }

    pub fn move_to(&mut self, p: Pos, extend: bool) {
        self.set_head(self.buf.clamp(p), extend, false);
    }

    fn set_head(&mut self, p: Pos, extend: bool, keep_goal: bool) {
        self.sel.head = p;
        if !extend {
            self.sel.anchor = p;
        }
        if !keep_goal {
            self.goal = None;
        }
    }

    pub fn left(&mut self, extend: bool) {
        if !extend && !self.sel.is_empty() {
            self.sel = Sel::caret(self.sel.range().0);
            self.goal = None;
            return;
        }
        self.set_head(self.buf.prev(self.sel.head), extend, false);
    }

    pub fn right(&mut self, extend: bool) {
        if !extend && !self.sel.is_empty() {
            self.sel = Sel::caret(self.sel.range().1);
            self.goal = None;
            return;
        }
        self.set_head(self.buf.next(self.sel.head), extend, false);
    }

    pub fn up(&mut self, extend: bool) {
        self.vertical(-1, extend);
    }

    pub fn down(&mut self, extend: bool) {
        self.vertical(1, extend);
    }

    pub fn vertical(&mut self, delta: isize, extend: bool) {
        let head = self.sel.head;
        let target = head.line as isize + delta;
        if target < 0 {
            return self.set_head(Pos::default(), extend, false);
        }
        if target as usize >= self.buf.line_count() {
            return self.set_head(self.buf.end(), extend, false);
        }
        let goal = *self.goal.get_or_insert_with(|| self.buf.chars_before(head));
        let p = self.buf.at_char_col(target as usize, goal);
        self.set_head(p, extend, true);
    }

    pub fn home(&mut self, extend: bool) {
        let head = self.sel.head;
        let first = self.buf.indent_of(head.line).len();
        let col = if head.col == first { 0 } else { first };
        self.set_head(Pos { line: head.line, col }, extend, false);
    }

    pub fn end(&mut self, extend: bool) {
        let line = self.sel.head.line;
        self.set_head(Pos { line, col: self.buf.line(line).len() }, extend, false);
    }

    pub fn doc_start(&mut self, extend: bool) {
        self.set_head(Pos::default(), extend, false);
    }

    pub fn doc_end(&mut self, extend: bool) {
        self.set_head(self.buf.end(), extend, false);
    }

    pub fn select_all(&mut self) {
        self.sel = Sel { anchor: Pos::default(), head: self.buf.end() };
        self.goal = None;
    }

    pub fn select_word(&mut self, p: Pos) {
        let r = self.buf.word_at(p);
        self.sel = Sel { anchor: r.start, head: r.end };
    }
}

mod ime;

#[cfg(test)]
mod tests;
