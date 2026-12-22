use super::autosave::Trigger;
use super::closing::{Closer, Waiter};
use super::doc::ViewMode;
use super::drafts::DraftState;
use super::edit_model::{Confirm, DiskView, EditNote, Leave, SaveOutcome, block_key, block_of, minimap_of, save_args, save_outcome};
use super::load::hub_of;
use super::view::{FilesView, Viewer};
use crate::ui::kit::{CodeEditor, EditorEvent, MinimapRow, Timer, now_ms};
use crate::vm::channels::{Reply, request};
use core_vm::editor::edit_block::{KeyInfo, is_edit_key, is_save_key};
use core_vm::editor::session::EditorSession;
use gpui::{AppContext, Context, Entity, KeyDownEvent, Subscription, Window};
use serde_json::json;
use std::rc::Rc;
use std::time::Duration;

const MINI_DEBOUNCE_MS: u64 = 400;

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
    pub leave_blocked: bool,
    pub confirm: Option<Confirm>,
    pub mini_token: u64,
    pub mini_timer: Timer,
    pub recheck: Timer,
    pub autosave: Timer,
    pub pending_trigger: Option<Trigger>,
    pub blocked: bool,
    pub closer: Option<Closer>,
    pub waiting: Option<Waiter>,
    pub writes: u64,
    pub draft: DraftState,
    pub retried_busy: bool,
    pub focus_subs: Vec<Subscription>,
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
            self.draft_drop_restore();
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
            EditorEvent::Caret => this.track_http_caret(cx),
        });
        let mini = Rc::new(editor.read(cx).minimap_rows());
        self.doc.set_mode(ViewMode::Source);
        self.fsel.reset();
        let draft = DraftState::new(&view.text, cx);
        self.edit = Some(EditState {
            draft,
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
            leave_blocked: false,
            confirm: None,
            mini_token: 0,
            mini_timer: Timer::default(),
            recheck: Timer::default(),
            autosave: Timer::default(),
            pending_trigger: None,
            blocked: false,
            closer: None,
            waiting: None,
            writes: 0,
            retried_busy: false,
            focus_subs: Vec::new(),
            _sub: sub,
        });
        self.sync_problem_marks(cx);
        self.schedule_outline(cx);
        self.refresh_split(cx);
        self.draft_apply(cx);
        cx.notify();
    }

    fn on_edited(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        e.session.edit(now_ms() as f64);
        if !e.blocked && matches!(e.note, Some(EditNote::Failed(_))) {
            e.note = None;
        }
        e.mini_timer.set(cx, Duration::from_millis(MINI_DEBOUNCE_MS), |v: &mut FilesView, cx| v.refresh_mini(cx));
        self.schedule_outline(cx);
        self.schedule_split(cx);
        self.arm_autosave(cx);
        self.draft_arm(cx);
        cx.notify();
    }

    pub(super) fn refresh_mini(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        e.mini_token += 1;
        let (id, mine, text) = (e.id, e.mini_token, e.editor.read(cx).text());
        let task = cx.background_spawn(async move { minimap_of(&text) });
        cx.spawn(async move |this, cx| {
            let rows = task.await;
            let _ = this.update(cx, |v, cx| {
                if let Some(e) = v.edit.as_mut().filter(|e| e.id == id && e.mini_token == mine) {
                    e.mini = Rc::new(rows);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn save(&mut self, cx: &mut Context<Self>) {
        self.save_with(false, cx);
    }

    pub(super) fn save_with(&mut self, auto: bool, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if matches!(e.note, Some(EditNote::Conflict(_))) {
            return;
        }
        if matches!(e.note, Some(EditNote::Gone)) {
            self.save_recreate(cx);
            return;
        }
        e.autosave.cancel();
        e.pending_trigger = None;
        let Some(rev) = e.session.begin_save() else { return };
        let (id, path, mtime, text) = (e.id, e.path.clone(), e.mtime_ms, e.editor.read(cx).text());
        e.draft.sent = Some(text.clone());
        request(cx, "ccm:file-write", save_args(&path, &text, mtime, auto), move |v: &mut FilesView, reply, cx| v.saved(id, rev, reply, cx));
        cx.notify();
    }

    pub(super) fn saved(&mut self, id: u64, rev: u64, reply: Reply, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.id == id) else { return };
        match save_outcome(&reply) {
            SaveOutcome::Saved(m) => {
                e.session.finish_save(rev, true);
                e.mtime_ms = m;
                e.writes += 1;
                e.note = None;
                e.blocked = false;
                e.retried_busy = false;
                let dirty = e.session.is_dirty();
                e.draft.base = e.draft.sent.take();
                if !dirty {
                    e.draft.clear(cx);
                }
                if dirty && (e.waiting.is_some() || (e.leave_after_save && e.leave.is_some())) {
                    self.save(cx);
                    return;
                }
                if !dirty {
                    if e.leave_after_save {
                        e.leave_after_save = false;
                        if let Some(to) = e.leave.take() {
                            self.proceed(to, cx);
                            return;
                        }
                    }
                    if let Some(done) = e.waiting.take() {
                        done(true, cx);
                        return;
                    }
                }
                self.arm_autosave(cx);
                if dirty {
                    self.draft_arm(cx);
                }
            }
            SaveOutcome::Conflict => {
                e.session.finish_save(rev, false);
                e.leave_after_save = false;
                if let Some(done) = e.waiting.take() {
                    done(false, cx);
                }
                self.check_disk(true, cx);
            }
            SaveOutcome::Failed(key) => {
                e.session.finish_save(rev, false);
                e.leave_after_save = false;
                e.note = Some(EditNote::Failed(key));
                if let Some(done) = e.waiting.take() {
                    done(false, cx);
                }
            }
        }
        cx.notify();
    }

    pub(super) fn apply_disk(&mut self, view: DiskView, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if block_of(Some(&view)).is_some() {
            e.note = Some(EditNote::Failed("files.edit.block.encoding"));
            e.blocked = true;
            e.autosave.cancel();
            return;
        }
        let path = e.path.clone();
        e.editor.update(cx, |ed, cx| ed.set_text(&path, &view.text, cx));
        e.mtime_ms = view.mtime_ms;
        e.session.mark_clean();
        e.autosave.cancel();
        e.blocked = false;
        e.note = None;
        e.confirm = None;
        e.draft.clear(cx);
        e.draft.base = Some(view.text.clone());
        self.refresh_mini(cx);
        self.schedule_outline(cx);
    }

    pub(super) fn drop_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(mut e) = self.edit.take() {
            if !e.session.is_dirty() {
                e.draft.clear(cx);
            }
            if let Some(done) = e.waiting {
                done(false, cx);
            }
        }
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
            if info.key == "f8" {
                self.step_problem(if info.shift_key { -1 } else { 1 }, cx);
                return true;
            }
            if let Some(kind) = super::goto::goto_key(&info.key, info.shift_key) {
                self.goto_at_caret(kind, cx);
                return true;
            }
            return false;
        }
        if self.viewer == Viewer::Text {
            if info.key == "f8" {
                self.step_problem(if info.shift_key { -1 } else { 1 }, cx);
                return true;
            }
            if let Some(kind) = super::goto::goto_key(&info.key, info.shift_key) {
                self.goto_at_caret(kind, cx);
                return true;
            }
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
            e.focus_subs = vec![
                cx.on_blur(&h, window, |v: &mut FilesView, _, cx| v.autosave(Trigger::Blur, cx)),
                cx.observe_window_activation(window, |v: &mut FilesView, window, cx| {
                    if !window.is_window_active() {
                        v.autosave(Trigger::Window, cx);
                    }
                }),
            ];
        }
    }
}
