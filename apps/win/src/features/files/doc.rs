use super::json::JsonDoc;
use super::md_rows::MdDoc;
use super::parsed::{Notes, Parsed};
use crate::ui::tokens::Size;
use crate::vm::file_view::FileKind;
use gpui::{ListAlignment, ListOffset, ListState, ScrollHandle};
use std::collections::HashMap;
use std::collections::BTreeSet;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    #[default]
    Preview,
    Source,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ask {
    #[default]
    Idle,
    Asking,
    Refused,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gate {
    #[default]
    Unknown,
    Ready,
    NotReady,
}

pub(super) struct Doc {
    pub gate: Gate,
    pub path: String,
    pub kind: FileKind,
    pub mode: ViewMode,
    pub md: Option<Rc<MdDoc>>,
    pub md_list: ListState,
    pub tables: HashMap<usize, ScrollHandle>,
    pub json: Option<JsonDoc>,
    pub notes: Notes,
    pub parse_error: Option<String>,
    pub show_error: bool,
    pub kept: Option<(String, BTreeSet<String>)>,
    pub ask: Ask,
    pub external: Option<&'static str>,
}

impl Default for Doc {
    fn default() -> Doc {
        Doc { gate: Gate::Unknown, path: String::new(), kind: FileKind::Code, mode: ViewMode::Source, md: None, md_list: ListState::new(0, ListAlignment::Top, Size::PALETTE_LIST), tables: HashMap::new(), json: None, notes: Notes::default(), parse_error: None, show_error: false, kept: None, ask: Ask::Idle, external: None }
    }
}

impl Doc {
    pub fn begin(&mut self, path: &str) {
        if let Some(j) = self.json.take() {
            self.kept = Some((std::mem::take(&mut self.path), j.expanded()));
        }
        path.clone_into(&mut self.path);
        self.kind = crate::vm::file_view::kind_of(path);
        self.mode = ViewMode::Source;
        self.md = None;
        self.notes = Notes::default();
        self.parse_error = None;
        self.show_error = false;
        self.ask = Ask::Idle;
        self.external = None;
        self.gate = Gate::Unknown;
    }

    pub fn install(&mut self, kind: FileKind, md: Option<MdDoc>, data: Option<Result<Parsed, String>>, with_line: bool) {
        self.kind = kind;
        self.md_list.reset(md.as_ref().map_or(0, |d| d.rows.len()));
        self.tables.clear();
        self.md = md.map(Rc::new);
        self.mode = if kind == FileKind::Markdown && !with_line { ViewMode::Preview } else { ViewMode::Source };
        match data {
            Some(Ok(v)) => {
                let restore = self.kept.take().filter(|(k, _)| *k == self.path).map(|(_, s)| s);
                self.json = Some(JsonDoc::new(v.value, restore));
                self.notes = v.notes;
            }
            Some(Err(e)) => self.parse_error = Some(e),
            None => {}
        }
    }

    pub fn replace(&mut self, kind: FileKind, md: Option<MdDoc>, data: Option<Result<Parsed, String>>) {
        let (mode, path, at) = (self.mode, self.path.clone(), self.md_list.logical_scroll_top());
        let same_kind = self.kind == kind;
        let picked = self.json.as_ref().map_or(0, |j| j.selected);
        self.begin(&path);
        self.install(kind, md, data, false);
        if same_kind {
            self.set_mode(mode);
            self.md_list.scroll_to(ListOffset { item_ix: at.item_ix, offset_in_item: at.offset_in_item });
        }
        if let Some(j) = self.json.as_mut() {
            j.selected = picked.min(j.rows().len().saturating_sub(1));
        }
    }

    pub fn swap_md(&mut self, md: MdDoc) {
        let at = self.md_list.logical_scroll_top();
        let rows = md.rows.len();
        self.md_list.reset(rows);
        self.tables.clear();
        self.md = Some(Rc::new(md));
        self.md_list.scroll_to(ListOffset { item_ix: at.item_ix.min(rows.saturating_sub(1)), offset_in_item: at.offset_in_item });
    }

    pub fn tree_on(&self) -> bool {
        self.mode == ViewMode::Preview && self.json.is_some()
    }

    pub fn md_on(&self) -> bool {
        self.mode == ViewMode::Preview && self.md.is_some()
    }

    pub fn can_toggle(&self) -> bool {
        self.md.is_some() || matches!(self.kind, FileKind::Json | FileKind::Yaml)
    }

    pub fn set_mode(&mut self, mode: ViewMode) {
        self.show_error = false;
        if mode == ViewMode::Preview && matches!(self.kind, FileKind::Json | FileKind::Yaml) && self.json.is_none() {
            self.show_error = self.parse_error.is_some();
            self.mode = ViewMode::Source;
            return;
        }
        self.mode = mode;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn parsed(value: Value) -> Option<Result<Parsed, String>> {
        Some(Ok(Parsed { value, notes: Notes::default() }))
    }

    fn md() -> Option<MdDoc> {
        Some(super::super::md_rows::md_doc(core_vm::markdown::layout_local("# a")))
    }

    #[test]
    fn markdown_opens_as_preview_unless_a_line_was_asked() {
        let mut doc = Doc::default();
        doc.begin("/r/a.md");
        doc.install(FileKind::Markdown, md(), None, false);
        assert!(doc.md_on() && doc.can_toggle());
        doc.begin("/r/a.md");
        doc.install(FileKind::Markdown, md(), None, true);
        assert!(!doc.md_on());
        doc.set_mode(ViewMode::Preview);
        assert!(doc.md_on());
        doc.begin("/r/a.rs");
        doc.install(FileKind::Code, None, None, false);
        assert!(!doc.can_toggle() && !doc.md_on() && !doc.tree_on());
    }

    #[test]
    fn a_bad_tree_falls_back_to_code_with_the_error() {
        let mut doc = Doc::default();
        doc.begin("/r/a.json");
        doc.install(FileKind::Json, None, Some(Err("bad".into())), false);
        assert!(doc.can_toggle());
        doc.set_mode(ViewMode::Preview);
        assert!(!doc.tree_on() && doc.show_error && doc.mode == ViewMode::Source);
        doc.set_mode(ViewMode::Source);
        assert!(!doc.show_error);
        doc.begin("/r/b.json");
        doc.install(FileKind::Json, None, parsed(json!({"a": 1})), false);
        doc.set_mode(ViewMode::Preview);
        assert!(doc.tree_on() && !doc.show_error);
    }

    #[test]
    fn reopening_the_same_json_keeps_open_nodes_and_another_file_does_not() {
        let data = || parsed(json!({"a": {"b": 1}, "c": [1]}));
        let mut doc = Doc::default();
        doc.begin("/r/a.json");
        doc.install(FileKind::Json, None, data(), false);
        doc.json.as_mut().expect("json").activate(1);
        let open = doc.json.as_ref().expect("json").rows().len();
        doc.begin("/r/x.txt");
        doc.begin("/r/a.json");
        doc.install(FileKind::Json, None, data(), false);
        assert_eq!(doc.json.as_ref().expect("json").rows().len(), open);
        doc.begin("/r/other.json");
        doc.install(FileKind::Json, None, data(), false);
        assert!(doc.json.as_ref().expect("json").rows().len() < open);
    }
}
