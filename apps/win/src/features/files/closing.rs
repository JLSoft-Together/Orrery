use super::autosave;
use super::drafts;
use super::edit_model::{EditNote, Leave, save_args};
use super::entry_model::name_of;
use super::registry;
use super::view::FilesView;
use crate::ui::kit::delayed;
use crate::vm::channels::{self, ChannelEvent};
use crate::vm::prefs_store::{self, PrefsStore};
use gpui::{App, AppContext, Context, Entity, Global};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

const SAVE_ALL_EVENT: &str = "ccm:editor-save-all";
const DRAFT_FLUSH_EVENT: &str = "ccm:editor-draft-flush";
const REPORT_RETRY: Duration = Duration::from_secs(1);

pub(super) type Closer = Box<dyn FnOnce(&mut App)>;
pub(super) type Waiter = Box<dyn FnOnce(bool, &mut App)>;

const EXIT_WAIT: Duration = Duration::from_millis(200);

#[derive(Default)]
struct Report {
    approved: bool,
    sent: Option<(Vec<Value>, bool)>,
    busy: bool,
    failed: bool,
    retrying: bool,
}

impl Global for Report {}

pub(super) fn watch(view: &Entity<FilesView>, cx: &mut App) {
    if !cx.has_global::<Report>() {
        cx.set_global(Report::default());
        let bus = channels::install_bus(cx);
        cx.subscribe(&bus, |_, ev: &ChannelEvent, cx| {
            if ev.name == SAVE_ALL_EVENT {
                save_all(ev.payload.clone(), cx);
            } else if ev.name == DRAFT_FLUSH_EVENT {
                flush_drafts(ev.payload.clone(), cx);
            }
        })
        .detach();
        if cx.has_global::<PrefsStore>() {
            cx.observe_global::<PrefsStore>(report).detach();
        }
    }
    cx.observe(view, |_, cx| report(cx)).detach();
    cx.observe_release(view, |_, cx| cx.defer(report)).detach();
}

fn report(cx: &mut App) {
    if cx.global::<Report>().busy {
        return;
    }
    let files: Vec<Value> = registry::views(cx).iter().filter_map(|v| v.read(cx).dirty_file()).collect();
    let auto = prefs_store::try_get(cx).is_some_and(|p| autosave::is_on(p.choice("autoSave")));
    let next = (files, auto);
    let state = cx.global::<Report>();
    let last = state.sent.as_ref();
    if last == Some(&next) || (last.is_none() && !state.failed && next.0.is_empty()) {
        return;
    }
    let args = vec![Value::Array(next.0.clone()), Value::Bool(auto)];
    let state = cx.global_mut::<Report>();
    state.sent = Some(next);
    state.busy = true;
    state.failed = false;
    let hub = channels::hub(cx);
    let task = cx.background_spawn(async move { hub.call("ccm:editor-dirty", &args) });
    cx.spawn(async move |cx| {
        let lost = task.await.is_err();
        cx.update(|cx| {
            let state = cx.global_mut::<Report>();
            state.busy = false;
            if !lost {
                report(cx);
                return;
            }
            let newer = registry::views(cx).iter().filter_map(|v| v.read(cx).dirty_file()).collect::<Vec<Value>>();
            let state = cx.global_mut::<Report>();
            let changed = state.sent.as_ref().is_some_and(|s| s.0 != newer);
            state.sent = None;
            state.failed = true;
            if changed {
                report(cx);
            } else {
                retry_report(cx);
            }
        });
    })
    .detach();
}

fn retry_report(cx: &mut App) {
    let state = cx.global_mut::<Report>();
    if std::mem::replace(&mut state.retrying, true) {
        return;
    }
    channels::install_bus(cx).update(cx, |_, cx| {
        delayed(cx, REPORT_RETRY, |_, cx| {
            cx.global_mut::<Report>().retrying = false;
            cx.defer(report);
        });
    });
}

pub(super) fn approve_exit(cx: &mut App) {
    if cx.has_global::<Report>() {
        cx.global_mut::<Report>().approved = true;
    }
}

pub(super) fn write_on_exit(cx: &mut App) {
    let approved = cx.try_global::<Report>().is_some_and(|r| r.approved);
    let drafts = drafts::exit_jobs(cx);
    let auto = prefs_store::try_get(cx).is_some_and(|p| autosave::is_on(p.choice("autoSave")));
    let mut saves: Vec<Vec<Value>> = Vec::new();
    if auto && !approved && cx.has_global::<Report>() {
        saves.extend(registry::views(cx).iter().filter_map(|v| v.read(cx).exit_write(cx)));
    }
    if drafts.is_empty() && saves.is_empty() {
        return;
    }
    let hub = channels::hub(cx);
    let (done, wait) = mpsc::channel();
    let writer = std::thread::Builder::new().name("files-exit-save".into()).spawn(move || {
        drafts::run_jobs(&hub, &drafts);
        for args in saves {
            let _ = hub.call("ccm:file-write", &args);
        }
        let _ = done.send(());
    });
    if writer.is_ok() {
        let _ = wait.recv_timeout(EXIT_WAIT);
    }
}

fn flush_drafts(id: Value, cx: &mut App) {
    let jobs = drafts::exit_jobs(cx);
    let hub = channels::hub(cx);
    cx.background_spawn(async move {
        drafts::run_jobs(&hub, &jobs);
        let _ = hub.call("ccm:editor-save-reply", &[id, json!(true)]);
    })
    .detach();
}

fn reply(id: Value, ok: bool, cx: &mut App) {
    let hub = channels::hub(cx);
    cx.background_spawn(async move { hub.call("ccm:editor-save-reply", &[id, json!(ok)]) }).detach();
}

fn save_all(id: Value, cx: &mut App) {
    let dirty: Vec<_> = registry::views(cx).into_iter().filter(|v| v.read(cx).is_dirty()).collect();
    if dirty.is_empty() {
        reply(id, true, cx);
        return;
    }
    let left = Rc::new(Cell::new((dirty.len(), true)));
    for view in dirty {
        let (left, id) = (left.clone(), id.clone());
        let done: Waiter = Box::new(move |ok, cx| {
            let (n, all) = left.get();
            left.set((n - 1, all && ok));
            if n == 1 {
                reply(id, all && ok, cx);
            }
        });
        view.update(cx, |f, cx| f.save_then(done, cx));
    }
}

impl FilesView {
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
        if !matches!(to, Leave::Tab) {
            e.closer = None;
        }
        if e.session.is_dirty() {
            e.leave = Some(to);
            e.leave_after_save = e.session.saving.is_some();
            e.autosave.cancel();
            cx.notify();
            return true;
        }
        self.proceed(to, cx);
        true
    }

    pub(super) fn proceed(&mut self, to: Leave, cx: &mut Context<Self>) {
        let Some(mut e) = self.edit.take() else { return };
        e.draft.clear(cx);
        if let Some(done) = e.waiting {
            done(true, cx);
        }
        match to {
            Leave::Close => self.start_load(&e.path, cx),
            Leave::Tab => {
                self.start_load(&e.path, cx);
                if let Some(done) = e.closer {
                    done(cx);
                }
            }
            Leave::Open(p, line) => {
                self.target = line;
                self.start_load(&p, cx);
            }
        }
    }

    pub fn leave_save(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if matches!(e.note, Some(EditNote::Conflict(_))) {
            e.leave_blocked = true;
            cx.notify();
            return;
        }
        e.leave_blocked = false;
        if !e.session.is_dirty() && e.session.saving.is_none() {
            if let Some(to) = e.leave.take() {
                self.proceed(to, cx);
            }
            return;
        }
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
            e.leave_blocked = false;
            e.leave_after_save = false;
            e.closer = None;
            self.arm_autosave(cx);
            cx.notify();
        }
    }

    fn dirty_file(&self) -> Option<Value> {
        let e = self.edit.as_ref().filter(|e| e.session.is_dirty())?;
        Some(json!({"path": e.path, "name": name_of(&e.path)}))
    }

    fn exit_write(&self, cx: &App) -> Option<Vec<Value>> {
        let e = self.edit.as_ref().filter(|e| e.session.is_dirty() && !e.blocked)?;
        if matches!(e.note, Some(EditNote::Conflict(_) | EditNote::Gone)) {
            return None;
        }
        Some(save_args(&e.path, &e.editor.read(cx).text(), e.mtime_ms, true))
    }

    pub fn request_close(&mut self, done: Box<dyn FnOnce(&mut App)>, cx: &mut Context<Self>) {
        let auto = prefs_store::try_get(cx).is_some_and(|p| autosave::is_on(p.choice("autoSave")));
        let Some(e) = self.edit.as_mut().filter(|e| e.session.is_dirty()) else {
            done(cx);
            return;
        };
        e.closer = Some(done);
        let save = auto && !e.blocked && !matches!(e.note, Some(EditNote::Gone));
        self.guard_leave(Leave::Tab, cx);
        if save {
            self.leave_save(cx);
        }
    }

    pub(super) fn save_then(&mut self, done: Waiter, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.session.is_dirty()) else {
            done(true, cx);
            return;
        };
        if e.blocked || matches!(e.note, Some(EditNote::Conflict(_) | EditNote::Gone)) {
            done(false, cx);
            return;
        }
        e.waiting = Some(match e.waiting.take() {
            Some(first) => Box::new(move |ok, cx| {
                first(ok, cx);
                done(ok, cx);
            }),
            None => done,
        });
        self.save(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::{ChannelHub, FakeChannels};
    use crate::vm::files::LocalFileSource;
    use gpui::{EntityInputHandler, TestAppContext};
    use std::cell::RefCell;
    use std::sync::Arc;

    #[gpui::test]
    fn a_second_waiter_does_not_drop_the_first(cx: &mut TestAppContext) {
        let read = json!({"kind": "text", "path": "/r/a.rs", "text": "a\n", "size": 2, "mtimeMs": 1.0});
        let fake = Arc::new(FakeChannels::default().with("ccm:read-file", read).with("ccm:file-write", json!({"ok": true, "mtimeMs": 2.0})));
        cx.update(|cx| crate::window::main_win::install_globals(&crate::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx));
        cx.update(|cx| cx.set_global(ChannelHub(fake)));
        let (view, cx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
        view.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
        cx.run_until_parked();
        view.update(cx, |v, cx| v.begin_edit(cx));
        cx.run_until_parked();
        let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
        cx.update(|window, app| editor.update(app, |e, cx| e.replace_text_in_range(None, "x", window, cx)));
        let got = Rc::new(RefCell::new(Vec::new()));
        for n in [1, 2] {
            let got = got.clone();
            view.update(cx, |v, cx| v.save_then(Box::new(move |ok, _| got.borrow_mut().push((n, ok))), cx));
        }
        cx.run_until_parked();
        assert_eq!(*got.borrow(), [(1, true), (2, true)]);
    }
}
