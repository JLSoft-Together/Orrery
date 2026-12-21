use super::edit_model::{Confirm, DiskView, EditNote, disk_action, read_disk, recreate_args};
use super::entry_model::{create_args, name_of, parent_of};
use super::view::FilesView;
use crate::ui::kit::now_ms;
use crate::vm::channels::{Reply, request};
use core_vm::editor::edit_block::DiskChange;
use gpui::{AppContext, Context};
use serde_json::{Value, json};
use std::time::Duration;

const RECHECK_MS: u64 = 300;

impl FilesView {
    pub fn edit_confirm(&self) -> Option<Confirm> {
        self.edit.as_ref().and_then(|e| e.confirm)
    }

    pub fn leave_blocked(&self) -> bool {
        self.edit.as_ref().is_some_and(|e| e.leave_blocked)
    }

    pub fn edit_minimap_len(&self) -> Option<usize> {
        self.edit.as_ref().map(|e| e.mini.len())
    }

    pub(super) fn edit_disk_changed(&mut self, cx: &mut Context<Self>) {
        self.check_disk(false, cx);
    }

    pub(super) fn check_disk(&mut self, forced: bool, cx: &mut Context<Self>) {
        self.run_check(forced, true, cx);
    }

    fn run_check(&mut self, forced: bool, retry: bool, cx: &mut Context<Self>) {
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
            let _ = this.update(cx, |v, cx| v.disk_checked(id, forced, retry, next, cx));
        })
        .detach();
    }

    fn disk_checked(&mut self, id: u64, forced: bool, retry: bool, next: Option<DiskView>, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.id == id) else { return };
        if e.session.saving.is_some() {
            e.checking = false;
            return;
        }
        let Some(view) = next.filter(DiskView::is_text) else {
            if retry {
                e.recheck.set(cx, Duration::from_millis(RECHECK_MS), move |v: &mut FilesView, cx| v.retry_check(id, forced, cx));
                return;
            }
            e.checking = false;
            e.note = Some(EditNote::Gone);
            cx.notify();
            return;
        };
        e.checking = false;
        if matches!(e.note, Some(EditNote::Gone)) {
            e.note = None;
        }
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

    fn retry_check(&mut self, id: u64, forced: bool, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.id == id) else { return };
        e.checking = false;
        self.run_check(forced, false, cx);
    }

    fn ask(&mut self, what: Confirm, cx: &mut Context<Self>) {
        if let Some(e) = self.edit.as_mut().filter(|e| matches!(e.note, Some(EditNote::Conflict(_)))) {
            e.confirm = Some(what);
            cx.notify();
        }
    }

    pub fn conflict_reload(&mut self, cx: &mut Context<Self>) {
        self.ask(Confirm::Reload, cx);
    }

    pub fn conflict_keep(&mut self, cx: &mut Context<Self>) {
        let Some(EditNote::Conflict(m)) = self.edit.as_ref().and_then(|e| e.note.clone()) else { return };
        self.ask(Confirm::Keep(m), cx);
    }

    pub fn confirm_cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = self.edit.as_mut().filter(|e| e.confirm.is_some()) {
            e.confirm = None;
            cx.notify();
        }
    }

    pub fn confirm_accept(&mut self, cx: &mut Context<Self>) {
        match self.edit.as_mut().and_then(|e| e.confirm.take()) {
            Some(Confirm::Reload) => self.reload_now(cx),
            Some(Confirm::Keep(m)) => self.keep_now(m, cx),
            None => {}
        }
        cx.notify();
    }

    fn reload_now(&mut self, cx: &mut Context<Self>) {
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

    fn keep_now(&mut self, m: f64, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        e.mtime_ms = m;
        e.note = None;
        e.session.failed = false;
        self.save(cx);
    }

    pub(super) fn save_recreate(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if e.session.saving.is_some() {
            return;
        }
        if !e.session.is_dirty() {
            e.session.edit(now_ms() as f64);
        }
        let Some(rev) = e.session.begin_save() else { return };
        let (id, path) = (e.id, e.path.clone());
        let args = create_args(&self.tree.root, parent_of(&path), name_of(&path), false);
        request(cx, "ccm:create-entry", args, move |v: &mut FilesView, reply, cx| v.recreated(id, rev, reply, cx));
        cx.notify();
    }

    fn recreated(&mut self, id: u64, rev: u64, reply: Reply, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut().filter(|e| e.id == id) else { return };
        let field = |k: &str, want: &str| reply.as_ref().is_ok_and(|v| v.get(k).and_then(Value::as_str) == Some(want));
        if field("error", "exists") {
            e.session.finish_save(rev, false);
            e.leave_after_save = false;
            self.check_disk(true, cx);
            return;
        }
        let ok = reply.as_ref().is_ok_and(|v| v.get("ok") == Some(&Value::Bool(true)));
        if !ok {
            e.session.finish_save(rev, false);
            e.leave_after_save = false;
            e.note = Some(EditNote::Failed("files.edit.err.failed"));
            cx.notify();
            return;
        }
        let (path, text) = (e.path.clone(), e.editor.read(cx).text());
        request(cx, "ccm:file-write", recreate_args(&path, &text), move |v: &mut FilesView, reply, cx| v.saved(id, rev, reply, cx));
    }
}
