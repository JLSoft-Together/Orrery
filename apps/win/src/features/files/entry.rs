use super::edit_model::EditNote;
use super::edit_model::Leave;
use super::load::hub_of;
use super::view::{FilesView, Viewer};
use crate::ui::kit::TextInput;
use super::entry_model::{EntryOutcome, check_name, create_args, entry_outcome, name_of, parent_of, rename_args, shell_path, trash_args, within};
use super::tree_sync::norm;
use crate::vm::channels::{Reply, request};
use crate::vm::files::join;
use core_vm::explorer::menu::{ExplorerKey, KeyInput, explorer_key};
use gpui::{AppContext, Context, Entity, KeyDownEvent, Pixels, Point, Subscription, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryOp {
    New { parent: String, dir: bool },
    Rename { path: String, dir: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrashAsk {
    pub path: String,
    pub name: String,
    pub dir: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EntryMenu {
    pub at: Point<Pixels>,
    pub path: String,
    pub dir: bool,
}

pub(super) struct EntryUi {
    pub op: Option<EntryOp>,
    pub input: Entity<TextInput>,
    pub error: Option<&'static str>,
    pub trash: Option<TrashAsk>,
    pub menu: Option<EntryMenu>,
    pub last_dir: Option<String>,
    pub busy: bool,
    pub focus_pending: bool,
    _sub: Subscription,
}

impl EntryUi {
    pub fn new(cx: &mut Context<FilesView>) -> EntryUi {
        let input = cx.new(|cx| TextInput::new(crate::ui::i18n::t(cx, "files.entry.name"), None, cx));
        let sub = cx.subscribe(&input, |this, input, _: &crate::ui::kit::InputEvent, cx| {
            if this.entry.error.take().is_some() {
                input.update(cx, |i, cx| i.set_invalid(false, cx));
                cx.notify();
            }
        });
        EntryUi { op: None, input, error: None, trash: None, menu: None, last_dir: None, busy: false, focus_pending: false, _sub: sub }
    }
}

pub fn explorer_input(ev: &KeyDownEvent) -> KeyInput<'_> {
    let ks = &ev.keystroke;
    let m = ks.modifiers;
    let key = match ks.key.as_str() {
        "delete" => "Delete",
        "backspace" => "Backspace",
        "f6" => "F6",
        "enter" => "Enter",
        "f10" => "F10",
        "menu" => "ContextMenu",
        other => other,
    };
    KeyInput { key, shift: m.shift, ctrl: m.control, meta: m.platform, alt: m.alt }
}

impl FilesView {
    pub fn entry_op(&self) -> Option<&EntryOp> {
        self.entry.op.as_ref()
    }

    pub fn entry_trash(&self) -> Option<&TrashAsk> {
        self.entry.trash.as_ref()
    }

    pub fn entry_error(&self) -> Option<&'static str> {
        self.entry.error
    }

    pub fn entry_menu(&self) -> Option<&EntryMenu> {
        self.entry.menu.as_ref()
    }

    pub fn entry_input(&self) -> &Entity<TextInput> {
        &self.entry.input
    }

    pub fn note_dir(&mut self, dir: &str) {
        self.entry.last_dir = Some(dir.to_owned());
    }

    fn target_dir(&self) -> String {
        self.entry.last_dir.clone().or_else(|| self.open.as_deref().map(|p| parent_of(p).to_owned())).filter(|d| within(d, &self.tree.root)).unwrap_or_else(|| self.tree.root.clone())
    }

    fn dirty_within(&self, path: &str) -> bool {
        self.edit.as_ref().is_some_and(|e| e.session.is_dirty() && within(&e.path, path))
    }

    fn start_op(&mut self, op: EntryOp, text: &str, cx: &mut Context<Self>) {
        self.entry.menu = None;
        self.entry.trash = None;
        self.entry.error = None;
        self.entry.op = Some(op);
        self.entry.focus_pending = true;
        self.entry.input.update(cx, |i, cx| {
            i.set_invalid(false, cx);
            i.set_text(text, cx);
        });
        cx.notify();
    }

    pub fn start_new(&mut self, dir: bool, parent: Option<String>, cx: &mut Context<Self>) {
        let parent = parent.unwrap_or_else(|| self.target_dir());
        self.start_op(EntryOp::New { parent, dir }, "", cx);
    }

    pub fn start_rename(&mut self, path: &str, dir: bool, cx: &mut Context<Self>) {
        if self.dirty_within(path) {
            self.entry.error = Some("files.entry.dirty");
            self.entry.op = Some(EntryOp::Rename { path: path.to_owned(), dir });
            cx.notify();
            return;
        }
        self.start_op(EntryOp::Rename { path: path.to_owned(), dir }, name_of(path), cx);
    }

    pub fn start_trash(&mut self, path: &str, dir: bool, cx: &mut Context<Self>) {
        self.entry.menu = None;
        self.entry.op = None;
        self.entry.error = None;
        if self.dirty_within(path) {
            self.entry.error = Some("files.entry.dirty");
        }
        self.entry.trash = Some(TrashAsk { path: path.to_owned(), name: name_of(path).to_owned(), dir });
        cx.notify();
    }

    pub fn open_entry_menu(&mut self, at: Point<Pixels>, path: &str, dir: bool, cx: &mut Context<Self>) {
        self.entry.menu = Some(EntryMenu { at, path: path.to_owned(), dir });
        cx.notify();
    }

    pub fn close_entry_menu(&mut self, cx: &mut Context<Self>) {
        if self.entry.menu.take().is_some() {
            cx.notify();
        }
    }

    pub fn reveal_in_explorer(&mut self, path: &str, cx: &mut Context<Self>) {
        self.close_entry_menu(cx);
        cx.reveal_path(std::path::Path::new(&shell_path(path)));
    }

    pub fn cancel_entry(&mut self, cx: &mut Context<Self>) {
        self.entry.op = None;
        self.entry.trash = None;
        self.entry.error = None;
        cx.notify();
    }

    pub fn commit_entry(&mut self, cx: &mut Context<Self>) {
        let Some(op) = self.entry.op.clone().filter(|_| !self.entry.busy) else { return };
        if self.entry.error == Some("files.entry.dirty") {
            return;
        }
        if let EntryOp::Rename { path, .. } = &op
            && self.dirty_within(path)
        {
            self.entry_fail("files.entry.dirty", cx);
            return;
        }
        let name = self.entry.input.read(cx).text().to_owned();
        if let Some(key) = check_name(&name) {
            self.entry_fail(key, cx);
            return;
        }
        if hub_of(cx).is_none() {
            self.entry_fail("files.entry.err.failed", cx);
            return;
        }
        self.entry.busy = true;
        let root = self.tree.root.clone();
        let (channel, args) = match &op {
            EntryOp::New { parent, dir } => ("ccm:create-entry", create_args(&root, parent, &name, *dir)),
            EntryOp::Rename { path, .. } => ("ccm:rename-entry", rename_args(&root, path, &name)),
        };
        request(cx, channel, args, move |v: &mut FilesView, reply, cx| v.entry_done(op, name, reply, cx));
        cx.notify();
    }

    fn entry_fail(&mut self, key: &'static str, cx: &mut Context<Self>) {
        self.entry.error = Some(key);
        self.entry.input.update(cx, |i, cx| i.set_invalid(true, cx));
        cx.notify();
    }

    fn entry_done(&mut self, op: EntryOp, name: String, reply: Reply, cx: &mut Context<Self>) {
        self.entry.busy = false;
        match entry_outcome(&reply) {
            EntryOutcome::Invalid(key) | EntryOutcome::Failed(key) => self.entry_fail(key, cx),
            EntryOutcome::Done => {
                self.entry.op = None;
                self.entry.error = None;
                match op {
                    EntryOp::New { parent, dir } => self.created(&parent, &name, dir, cx),
                    EntryOp::Rename { path, .. } => self.renamed(&path, &name, cx),
                }
                cx.notify();
            }
        }
    }

    fn created(&mut self, parent: &str, name: &str, dir: bool, cx: &mut Context<Self>) {
        if parent != self.tree.root && !self.tree.expanded.contains(parent) {
            self.toggle(parent, cx);
        }
        self.resync(parent.to_owned(), cx);
        let path = join(parent, name);
        self.entry.last_dir = Some(if dir { path.clone() } else { parent.to_owned() });
        if !dir {
            self.reveal(&path, None, cx);
        }
    }

    fn renamed(&mut self, from: &str, name: &str, cx: &mut Context<Self>) {
        let parent = parent_of(from).to_owned();
        let to = join(&parent, name);
        self.resync(parent, cx);
        let Some(open) = self.open.clone().filter(|o| within(o, from)) else { return };
        if self.dirty_within(from) {
            let at = from.trim_end_matches(['/', '\\']).len();
            let moved = format!("{to}{}", open.get(at..).unwrap_or(&norm(&open)[norm(from).len()..]));
            if let Some(e) = self.edit.as_mut() {
                e.path.clone_from(&moved);
            }
            self.open = Some(moved);
            self.draft_arm(cx);
            self.refresh_problems(cx);
            return;
        }
        if norm(&open) == norm(from) {
            self.drop_edit(cx);
            self.start_load(&to, cx);
        } else {
            self.close_doc(cx);
        }
    }

    pub fn confirm_trash(&mut self, cx: &mut Context<Self>) {
        let Some(ask) = self.entry.trash.clone().filter(|_| !self.entry.busy) else { return };
        if self.entry.error == Some("files.entry.dirty") {
            return;
        }
        if hub_of(cx).is_none() {
            return;
        }
        if self.dirty_within(&ask.path) {
            self.entry.error = Some("files.entry.dirty");
            cx.notify();
            return;
        }
        self.entry.busy = true;
        let args = trash_args(&self.tree.root, &ask.path);
        request(cx, "ccm:trash-entry", args, move |v: &mut FilesView, reply, cx| v.trashed(ask, reply, cx));
    }

    fn trashed(&mut self, ask: TrashAsk, reply: Reply, cx: &mut Context<Self>) {
        self.entry.busy = false;
        match entry_outcome(&reply) {
            EntryOutcome::Done => {
                self.entry.trash = None;
                self.entry.error = None;
                self.resync(parent_of(&ask.path).to_owned(), cx);
                if self.dirty_within(&ask.path) {
                    if let Some(e) = self.edit.as_mut() {
                        e.note = Some(EditNote::Gone);
                    }
                } else if self.open.as_deref().is_some_and(|o| within(o, &ask.path)) {
                    self.close_doc(cx);
                }
            }
            EntryOutcome::Invalid(key) | EntryOutcome::Failed(key) => self.entry.error = Some(key),
        }
        cx.notify();
    }

    pub(super) fn close_doc(&mut self, cx: &mut Context<Self>) {
        self.drop_edit(cx);
        self.open = None;
        self.viewer = Viewer::None;
        self.token += 1;
        self.lines = std::sync::Arc::new(Vec::new());
        self.items = std::sync::Arc::new(Vec::new());
        self.outline.items = None;
        cx.notify();
    }

    pub(super) fn entry_key(&mut self, ev: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) -> bool {
        if !self.focus.is_focused(window) || self.edit.is_some() {
            return false;
        }
        let Some(open) = self.open.clone() else { return false };
        match explorer_key(&explorer_input(ev), cfg!(target_os = "macos")) {
            Some(ExplorerKey::Rename) => self.start_rename(&open, false, cx),
            Some(ExplorerKey::Trash) => self.start_trash(&open, false, cx),
            _ => return false,
        }
        true
    }

    pub(super) fn take_entry_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.entry.focus_pending {
            self.entry.focus_pending = false;
            let h = gpui::Focusable::focus_handle(self.entry.input.read(cx), cx);
            window.focus(&h, cx);
        }
    }

    pub(super) fn leave_for_open(&mut self, path: &str, cx: &mut Context<Self>) -> bool {
        self.guard_leave(Leave::Open(path.to_owned(), self.target), cx)
    }
}

