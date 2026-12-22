use super::edit_model::EditNote;
use super::view::FilesView;
use crate::ui::kit::{EditorState, Pos};
use crate::vm::explorer_find::SearchOpts;
use crate::vm::explorer_tabs::ExplorerTab;
use crate::vm::prefs_store;
use core_vm::editor::outline::declaration_query;
use gpui::Context;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goto {
    Definition,
    Usages,
}

const NO_WORD: &str = "files.goto.noWord";
const NO_WORD_WRAPPED: &str = "files.goto.noWordWrap";

fn line_word(line: &str, from: usize, to: usize) -> Option<String> {
    let mut st = EditorState::new(line);
    st.move_to(Pos::new(0, from), false);
    st.move_to(Pos::new(0, to), true);
    st.word_at_caret()
}

pub fn goto_key(key: &str, shift: bool) -> Option<Goto> {
    (key == "f12").then_some(if shift { Goto::Usages } else { Goto::Definition })
}

pub fn goto_plan(word: &str, kind: Goto) -> (String, SearchOpts) {
    match kind {
        Goto::Definition => (declaration_query(word), SearchOpts { regex: true, case: true, word: false }),
        Goto::Usages => (word.to_owned(), SearchOpts { regex: false, case: true, word: true }),
    }
}

impl FilesView {
    pub fn goto_at_caret(&mut self, kind: Goto, cx: &mut Context<Self>) {
        let word = match self.edit.as_ref() {
            Some(e) => e.editor.read(cx).word_at_caret(),
            None => self.viewer_word(),
        };
        let Some(word) = word else {
            if let Some(e) = self.edit.as_mut() {
                e.note = Some(EditNote::Failed(NO_WORD));
            } else {
                self.edit_block = Some(if self.wrap(cx) { NO_WORD_WRAPPED } else { NO_WORD });
            }
            cx.notify();
            return;
        };
        if matches!(self.edit_block, Some(NO_WORD | NO_WORD_WRAPPED)) {
            self.edit_block = None;
        }
        self.goto_symbol(&word, kind, cx);
    }

    pub fn viewer_word(&self) -> Option<String> {
        if self.doc.md_on() || self.doc.tree_on() {
            return None;
        }
        let (a, b) = match self.fsel.sel.filter(|s| !s.is_empty()) {
            Some(s) if s.anchor.item == s.head.item => (s.anchor, s.head),
            Some(_) => return None,
            None => (self.fsel.caret?, self.fsel.caret?),
        };
        line_word(self.lines.get(a.item)?, a.col, b.col)
    }

    pub fn goto_symbol(&mut self, word: &str, kind: Goto, cx: &mut Context<Self>) {
        let (text, opts) = goto_plan(word, kind);
        if prefs_store::try_get(cx).is_some_and(|p| p.files_side.collapsed) {
            self.toggle_side(cx);
        }
        self.set_tab(ExplorerTab::Search, cx);
        self.explore.search.opts = opts;
        self.explore.search.text.clone_from(&text);
        self.set_search(&text, cx);
        self.explore.debounce.cancel();
        self.run_search(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f12_maps_to_definition_and_shift_f12_to_usages() {
        assert_eq!(goto_key("f12", false), Some(Goto::Definition));
        assert_eq!(goto_key("f12", true), Some(Goto::Usages));
        assert_eq!(goto_key("f11", false), None);
        assert_eq!(goto_key("e", false), None);
    }

    #[test]
    fn plans_use_the_core_declaration_query_and_a_whole_word_search() {
        let (q, o) = goto_plan("a.b", Goto::Definition);
        assert_eq!(q, declaration_query("a.b"));
        assert!(o.regex && o.case && !o.word);
        let (q, o) = goto_plan("run", Goto::Usages);
        assert_eq!(q, "run");
        assert!(!o.regex && o.case && o.word);
    }
}
