use super::autosave;
use super::edit_model::{EditNote, Leave, save_args};
use super::entry_model::name_of;
use super::registry;
use super::view::FilesView;
use crate::vm::channels::{self, ChannelEvent};
use crate::vm::prefs_store::{self, PrefsStore};
use gpui::{App, AppContext, Context, Entity, Global};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

const SAVE_ALL_EVENT: &str = "ccm:editor-save-all";

pub(super) type Closer = Box<dyn FnOnce(&mut App)>;
pub(super) type Waiter = Box<dyn FnOnce(bool, &mut App)>;

const EXIT_WAIT: Duration = Duration::from_millis(200);

#[derive(Default)]
struct Report {
    approved: bool,
    sent: Option<(Vec<Value>, bool)>,
    busy: bool,
}

impl Global for Report {}

pub(super) fn watch(view: &Entity<FilesView>, cx: &mut App) {
    if !cx.has_global::<Report>() {
        cx.set_global(Report::default());
        let bus = channels::install_bus(cx);
        cx.subscribe(&bus, |_, ev: &ChannelEvent, cx| {
            if ev.name == SAVE_ALL_EVENT {
                save_all(ev.payload.clone(), cx);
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
    let last = cx.global::<Report>().sent.as_ref();
    if last == Some(&next) || (last.is_none() && next.0.is_empty()) {
        return;
    }
    let args = vec![Value::Array(next.0.clone()), Value::Bool(auto)];
    let state = cx.global_mut::<Report>();
    state.sent = Some(next);
    state.busy = true;
    let hub = channels::hub(cx);
    let task = cx.background_spawn(async move { hub.call("ccm:editor-dirty", &args) });
    cx.spawn(async move |cx| {
        let _ = task.await;
        cx.update(|cx| {
            cx.global_mut::<Report>().busy = false;
            report(cx);
        });
    })
    .detach();
}

pub(super) fn approve_exit(cx: &mut App) {
    if cx.has_global::<Report>() {
        cx.global_mut::<Report>().approved = true;
    }
}

pub(super) fn write_on_exit(cx: &mut App) {
    let auto = prefs_store::try_get(cx).is_some_and(|p| autosave::is_on(p.choice("autoSave")));
    if !auto || cx.try_global::<Report>().is_none_or(|r| r.approved) {
        return;
    }
    let jobs: Vec<Vec<Value>> = registry::views(cx).iter().filter_map(|v| v.read(cx).exit_write(cx)).collect();
    if jobs.is_empty() {
        return;
    }
    let hub = channels::hub(cx);
    let (done, wait) = mpsc::channel();
    let writer = std::thread::Builder::new().name("files-exit-save".into()).spawn(move || {
        for args in jobs {
            let _ = hub.call("ccm:file-write", &args);
        }
        let _ = done.send(());
    });
    if writer.is_ok() {
        let _ = wait.recv_timeout(EXIT_WAIT);
    }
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
        let Some(e) = self.edit.take() else { return };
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

    fn save_then(&mut self, done: Waiter, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.session.is_dirty()) else {
            done(true, cx);
            return;
        };
        if e.blocked || matches!(e.note, Some(EditNote::Conflict(_) | EditNote::Gone)) {
            done(false, cx);
            return;
        }
        e.waiting = Some(done);
        self.save(cx);
    }
}
