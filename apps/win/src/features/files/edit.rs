use super::doc::ViewMode;
use super::edit_model::{DiskView, EditNote, Leave, SaveOutcome, block_key, block_of, disk_action, read_disk, save_args, save_outcome};
use super::load::hub_of;
use super::view::{FilesView, Viewer};
use crate::ui::kit::{CodeEditor, EditorEvent, MinimapRow, now_ms};
use crate::vm::channels::{Reply, request};
use core_vm::editor::edit_block::{DiskChange, KeyInfo, is_edit_key, is_save_key};
use core_vm::editor::session::EditorSession;
use gpui::{AppContext, Context, Entity, KeyDownEvent, Subscription, Window};
use serde_json::json;
use std::rc::Rc;

pub(super) struct EditState {
    pub id: u64,
    pub editor: Entity<CodeEditor>,
    pub path: String,
    pub session: EditorSession,
    pub mtime_ms: f64,
    pub note: Option<EditNote>,
    pub mini: Rc<Vec<MinimapRow>>,
    pub focus_pending: bool,
    pub checking: bool,
    pub leave: Option<Leave>,
    pub leave_after_save: bool,
    _sub: Subscription,
}

pub fn key_info(ev: &KeyDownEvent) -> KeyInfo {
    let ks = &ev.keystroke;
    let m = ks.modifiers;
    let code = match ks.key.chars().next() {
        Some(c) if ks.key.chars().count() == 1 && c.is_ascii_alphabetic() => format!("Key{}", c.to_ascii_uppercase()),
        _ => String::new(),
    };
    KeyInfo { code, key: ks.key.clone(), ctrl_key: m.control, meta_key: m.platform, alt_key: m.alt, shift_key: m.shift }
}

impl FilesView {
    pub fn is_editing(&self) -> bool {
        self.edit.is_some()
    }

    pub fn is_dirty(&self) -> bool {
        self.edit.as_ref().is_some_and(|e| e.session.is_dirty())
    }

    pub fn edit_note(&self) -> Option<&EditNote> {
        self.edit.as_ref().and_then(|e| e.note.as_ref())
    }

    pub fn edit_text(&self, cx: &gpui::App) -> Option<String> {
        self.edit.as_ref().map(|e| e.editor.read(cx).text())
    }

    pub fn editor(&self) -> Option<&Entity<CodeEditor>> {
        self.edit.as_ref().map(|e| &e.editor)
    }

    pub fn pending_leave(&self) -> Option<&Leave> {
        self.edit.as_ref().and_then(|e| e.leave.as_ref())
    }

    pub fn edit_block_key(&self) -> Option<&'static str> {
        self.edit_block
    }

    pub fn begin_edit(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.open.clone() else { return };
        if self.viewer != Viewer::Text || self.edit.is_some() || self.edit_busy {
            return;
        }
        if hub_of(cx).is_none() {
            self.edit_block = Some("files.edit.block.unavailable");
            cx.notify();
            return;
        }
        self.edit_busy = true;
        self.edit_block = None;
        let mine = self.token;
        let p = path.clone();
        request(cx, "ccm:read-file", vec![json!(path)], move |v: &mut FilesView, reply, cx| v.edit_loaded(mine, p, reply, cx));
        cx.notify();
    }

    fn edit_loaded(&mut self, mine: u64, path: String, reply: Reply, cx: &mut Context<Self>) {
        self.edit_busy = false;
        if self.token != mine || self.open.as_deref() != Some(path.as_str()) {
            return;
        }
        let view = reply.ok().and_then(|v| super::edit_model::parse_view(&v));
        if let Some(b) = block_of(view.as_ref()) {
            self.edit_block = Some(block_key(b));
            cx.notify();
            return;
        }
        let Some(view) = view else { return };
        self.install_editor(path, view, cx);
    }

    fn install_editor(&mut self, path: String, view: DiskView, cx: &mut Context<Self>) {
        self.edit_gen += 1;
        let editor = cx.new(|cx| CodeEditor::new(&path, &view.text, cx));
        let sub = cx.subscribe(&editor, |this, _, ev: &EditorEvent, cx| match ev {
            EditorEvent::Changed => this.on_edited(cx),
        });
        let mini = Rc::new(editor.read(cx).minimap_rows());
        self.doc.set_mode(ViewMode::Source);
        self.fsel.reset();
        self.edit = Some(EditState {
            id: self.edit_gen,
            editor,
            path,
            session: EditorSession::new(),
            mtime_ms: view.mtime_ms,
            note: None,
            mini,
            focus_pending: true,
            checking: false,
            leave: None,
            leave_after_save: false,
            _sub: sub,
        });
        self.schedule_outline(cx);
        cx.notify();
    }

    fn on_edited(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        e.session.edit(now_ms() as f64);
        if matches!(e.note, Some(EditNote::Failed(_))) {
            e.note = None;
        }
        e.mini = Rc::new(e.editor.read(cx).minimap_rows());
        self.schedule_outline(cx);
        cx.notify();
    }

    pub fn save(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if matches!(e.note, Some(EditNote::Conflict(_) | EditNote::Gone)) {
            return;
        }
        let Some(rev) = e.session.begin_save() else { return };
        let (id, path, mtime, text) = (e.id, e.path.clone(), e.mtime_ms, e.editor.read(cx).text());
        request(cx, "ccm:file-write", save_args(&path, &text, mtime), move |v: &mut FilesView, reply, cx| v.saved(id, rev, reply, cx));
        cx.notify();
    }

    fn saved(&mut self, id: u64, rev: u64, reply: Reply, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.id == id) else { return };
        match save_outcome(&reply) {
            SaveOutcome::Saved(m) => {
                e.session.finish_save(rev, true);
                e.mtime_ms = m;
                e.note = None;
                if e.leave_after_save && !e.session.is_dirty() {
                    e.leave_after_save = false;
                    if let Some(to) = e.leave.take() {
                        self.proceed(to, cx);
                        return;
                    }
                }
            }
            SaveOutcome::Conflict => {
                e.session.finish_save(rev, false);
                e.leave_after_save = false;
                self.check_disk(true, cx);
            }
            SaveOutcome::Failed(key) => {
                e.session.finish_save(rev, false);
                e.leave_after_save = false;
                e.note = Some(EditNote::Failed(key));
            }
        }
        cx.notify();
    }

    pub(super) fn edit_disk_changed(&mut self, cx: &mut Context<Self>) {
        self.check_disk(false, cx);
    }

    fn check_disk(&mut self, forced: bool, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if e.checking || (e.session.saving.is_some() && !forced) {
            return;
        }
        e.checking = true;
        let (id, path) = (e.id, e.path.clone());
        let hub = crate::vm::channels::hub(cx);
        let task = cx.background_spawn(async move { read_disk(&*hub, &path) });
        cx.spawn(async move |this, cx| {
            let next = task.await;
            let _ = this.update(cx, |v, cx| v.disk_checked(id, forced, next, cx));
        })
        .detach();
    }

    fn disk_checked(&mut self, id: u64, forced: bool, next: Option<DiskView>, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.id == id) else { return };
        e.checking = false;
        if e.session.saving.is_some() {
            return;
        }
        let Some(view) = next.filter(DiskView::is_text) else {
            e.note = Some(EditNote::Gone);
            cx.notify();
            return;
        };
        if forced {
            e.note = Some(EditNote::Conflict(view.mtime_ms));
            cx.notify();
            return;
        }
        match disk_action(Some(&view), e.mtime_ms, e.session.is_dirty()) {
            DiskChange::Ignore => {}
            DiskChange::Conflict => e.note = Some(EditNote::Conflict(view.mtime_ms)),
            DiskChange::Reload => self.apply_disk(view, cx),
        }
        cx.notify();
    }

    fn apply_disk(&mut self, view: DiskView, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if block_of(Some(&view)).is_some() {
            e.note = Some(EditNote::Failed("files.edit.block.encoding"));
            return;
        }
        let path = e.path.clone();
        e.editor.update(cx, |ed, cx| ed.set_text(&path, &view.text, cx));
        e.mtime_ms = view.mtime_ms;
        e.session.mark_clean();
        e.note = None;
        e.mini = Rc::new(e.editor.read(cx).minimap_rows());
        self.schedule_outline(cx);
    }

    pub fn conflict_reload(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_ref() else { return };
        let (id, path) = (e.id, e.path.clone());
        request(cx, "ccm:read-file", vec![json!(path)], move |v: &mut FilesView, reply, cx| {
            if v.edit.as_ref().is_none_or(|e| e.id != id) {
                return;
            }
            match reply.ok().and_then(|r| super::edit_model::parse_view(&r)).filter(DiskView::is_text) {
                Some(view) => v.apply_disk(view, cx),
                None => {
                    if let Some(e) = v.edit.as_mut() {
                        e.note = Some(EditNote::Gone);
                    }
                }
            }
            cx.notify();
        });
    }

    pub fn conflict_keep(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        let Some(EditNote::Conflict(m)) = e.note.clone() else { return };
        e.mtime_ms = m;
        e.note = None;
        e.session.failed = false;
        self.save(cx);
    }

    pub fn finish_edit(&mut self, cx: &mut Context<Self>) {
        self.guard_leave(Leave::Close, cx);
    }

    pub(super) fn guard_leave(&mut self, to: Leave, cx: &mut Context<Self>) -> bool {
        let Some(e) = self.edit.as_mut() else { return false };
        if let Leave::Open(p, _) = &to
            && *p == e.path
        {
            return true;
        }
        if e.session.is_dirty() {
            e.leave = Some(to);
            cx.notify();
            return true;
        }
        self.proceed(to, cx);
        true
    }

    fn proceed(&mut self, to: Leave, cx: &mut Context<Self>) {
        let Some(e) = self.edit.take() else { return };
        match to {
            Leave::Close => self.start_load(&e.path, cx),
            Leave::Open(p, line) => {
                self.target = line;
                self.start_load(&p, cx);
            }
        }
    }

    pub fn leave_save(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        e.leave_after_save = true;
        self.save(cx);
    }

    pub fn leave_discard(&mut self, cx: &mut Context<Self>) {
        if let Some(to) = self.edit.as_mut().and_then(|e| e.leave.take()) {
            self.proceed(to, cx);
        }
    }

    pub fn leave_cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = self.edit.as_mut() {
            e.leave = None;
            e.leave_after_save = false;
            cx.notify();
        }
    }

    pub(super) fn drop_edit(&mut self) {
        self.edit = None;
        self.edit_block = None;
        self.edit_busy = false;
    }

    pub(super) fn edit_key(&mut self, ev: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) -> bool {
        let info = key_info(ev);
        let mac = cfg!(target_os = "macos");
        if self.edit.is_some() {
            if is_save_key(&info, mac) {
                self.save(cx);
                return true;
            }
            return false;
        }
        if is_edit_key(&info) && self.focus.is_focused(window) && self.viewer == Viewer::Text && !self.doc.tree_on() {
            self.begin_edit(cx);
            return true;
        }
        false
    }

    pub(super) fn take_editor_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(e) = self.edit.as_mut().filter(|e| e.focus_pending) {
            e.focus_pending = false;
            let h = gpui::Focusable::focus_handle(e.editor.read(cx), cx);
            window.focus(&h, cx);
        }
    }
}
