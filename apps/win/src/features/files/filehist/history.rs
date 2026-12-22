use super::DEADLINE;
use super::version_diff::VersionDiff;
use super::history_model::{Current, Picks, RestoreOutcome, Slot, Version, only_eol_differs, parse_current, parse_text, parse_versions, plain_eol, restore_args, restore_outcome};
use super::host::NoticeFn;
use crate::ui::kit::{CodeScroll, Timer};
use crate::ui::i18n::t;
use crate::vm::channels::{ChannelError, ChannelHub, Reply, request};
use core_vm::diff::{TEXT_DIFF_CONTEXT, text_diff};
use gpui::{AppContext, Context, EventEmitter};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryEvent {
    Restored,
    Closed,
}

#[derive(Debug, PartialEq)]
pub enum DiffPane {
    Idle,
    Loading,
    Same,
    EolOnly,
    Ready(Box<VersionDiff>),
    Failed(&'static str),
}

pub struct HistoryView {
    pub(super) path: String,
    pub(super) list: Slot<Vec<Version>>,
    pub(super) current: Slot<Current>,
    texts: BTreeMap<String, Slot<String>>,
    pub(super) picks: Picks,
    pub(super) diff: DiffPane,
    pub(super) confirm: Option<(String, f64)>,
    pub(super) restoring: bool,
    pub(super) note: Option<&'static str>,
    pub(super) code: CodeScroll,
    epoch: u64,
    diff_token: u64,
    check_token: u64,
    load_timer: Timer,
    diff_timer: Timer,
    notice: Option<NoticeFn>,
}

impl EventEmitter<HistoryEvent> for HistoryView {}

impl HistoryView {
    pub fn new(path: String, notice: Option<NoticeFn>, cx: &mut Context<Self>) -> HistoryView {
        let mut v = HistoryView {
            path,
            list: Slot::Loading,
            current: Slot::Loading,
            texts: BTreeMap::new(),
            picks: Picks::default(),
            diff: DiffPane::Idle,
            confirm: None,
            restoring: false,
            note: None,
            code: CodeScroll::viewer(),
            epoch: 0,
            diff_token: 0,
            check_token: 0,
            load_timer: Timer::default(),
            diff_timer: Timer::default(),
            notice,
        };
        v.load(cx);
        v
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn list(&self) -> &Slot<Vec<Version>> {
        &self.list
    }

    pub fn current(&self) -> &Slot<Current> {
        &self.current
    }

    pub fn diff(&self) -> &DiffPane {
        &self.diff
    }

    pub fn picks(&self) -> &Picks {
        &self.picks
    }

    pub fn note(&self) -> Option<&'static str> {
        self.note
    }

    pub fn confirming(&self) -> bool {
        self.confirm.is_some()
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.epoch += 1;
        self.check_token += 1;
        let mine = self.epoch;
        self.list = Slot::Loading;
        self.current = Slot::Loading;
        self.texts.clear();
        self.confirm = None;
        self.restoring = false;
        self.set_diff(DiffPane::Idle);
        self.load_timer.set(cx, DEADLINE, move |v: &mut HistoryView, cx| {
            if v.epoch == mine {
                v.time_out(cx);
            }
        });
        self.ask_list(mine, cx);
        request(cx, "ccm:read-file", vec![json!(self.path)], move |v: &mut HistoryView, reply, cx| {
            if v.epoch == mine {
                v.current = parse_current(&reply);
                v.settled();
                v.rebuild(cx);
            }
        });
        cx.notify();
    }

    fn ask_list(&mut self, mine: u64, cx: &mut Context<Self>) {
        request(cx, "ccm:lh-list", vec![json!(self.path)], move |v: &mut HistoryView, reply, cx| {
            if v.epoch == mine {
                v.listed(reply, cx);
            }
        });
    }

    fn listed(&mut self, reply: Reply, cx: &mut Context<Self>) {
        self.list = parse_versions(&reply);
        if let Slot::Ready(list) = &self.list {
            self.picks.retain(list);
            if self.picks.picked.is_none()
                && let Some(first) = list.first()
            {
                self.picks.pick(&first.id.clone());
            }
        }
        self.settled();
        self.rebuild(cx);
    }

    fn settled(&mut self) {
        if !matches!(self.list, Slot::Loading) && !matches!(self.current, Slot::Loading) {
            self.load_timer.cancel();
        }
    }

    pub fn time_out(&mut self, cx: &mut Context<Self>) {
        self.load_timer.cancel();
        if self.list != Slot::Loading && self.current != Slot::Loading {
            if self.diff == DiffPane::Loading {
                self.set_diff(DiffPane::Failed("filehist.timeout"));
                cx.notify();
            }
            return;
        }
        self.epoch += 1;
        if self.list == Slot::Loading {
            self.list = Slot::Failed("filehist.timeout");
        }
        if self.current == Slot::Loading {
            self.current = Slot::Failed("filehist.timeout");
        }
        cx.notify();
    }

    pub fn pick(&mut self, id: &str, cx: &mut Context<Self>) {
        self.picks.pick(id);
        self.confirm = None;
        self.note = None;
        self.rebuild(cx);
    }

    pub fn compare(&mut self, id: &str, cx: &mut Context<Self>) {
        self.picks.compare(id);
        self.confirm = None;
        self.note = None;
        self.rebuild(cx);
    }

    pub fn retry_diff(&mut self, cx: &mut Context<Self>) {
        self.texts.retain(|_, t| matches!(t, Slot::Ready(_)));
        self.rebuild(cx);
    }

    fn set_diff(&mut self, pane: DiffPane) {
        self.diff_token += 1;
        self.diff_timer.cancel();
        self.diff = pane;
    }

    fn rebuild(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let Some((old, new)) = self.list.ready().and_then(|l| self.picks.sides(l)) else { return self.set_diff(DiffPane::Idle) };
        self.set_diff(DiffPane::Loading);
        let mine = self.diff_token;
        let ids: Vec<String> = std::iter::once(old.clone()).chain(new.clone()).collect();
        let mut waiting = false;
        for id in ids {
            match self.texts.get(&id) {
                Some(Slot::Ready(_)) => {}
                Some(Slot::Failed(k)) => {
                    let k = *k;
                    return self.set_diff(DiffPane::Failed(k));
                }
                _ => {
                    waiting = true;
                    self.read_version(id, mine, cx);
                }
            }
        }
        if new.is_none() {
            match &self.current {
                Slot::Ready(_) => {}
                Slot::Failed(k) => {
                    let k = *k;
                    return self.set_diff(DiffPane::Failed(k));
                }
                Slot::Loading => waiting = true,
            }
        }
        self.diff_timer.set(cx, DEADLINE, move |v: &mut HistoryView, cx| {
            if v.diff_token == mine {
                v.time_out(cx);
            }
        });
        if !waiting {
            self.build(old, new, mine, cx);
        }
    }

    fn read_version(&mut self, id: String, mine: u64, cx: &mut Context<Self>) {
        self.texts.insert(id.clone(), Slot::Loading);
        let epoch = self.epoch;
        request(cx, "ccm:lh-read", vec![json!({"path": self.path, "id": id})], move |v: &mut HistoryView, reply, cx| {
            if v.epoch != epoch {
                return;
            }
            v.texts.insert(id, parse_text(&reply));
            if v.diff_token == mine {
                v.rebuild(cx);
            }
        });
    }

    fn build(&mut self, old: String, new: Option<String>, mine: u64, cx: &mut Context<Self>) {
        let text = |id: &str| self.texts.get(id).and_then(Slot::ready).cloned();
        let before = text(&old);
        let after = match &new {
            Some(id) => text(id),
            None => self.current.ready().map(|c| c.text.clone()),
        };
        let (Some(before), Some(after)) = (before, after) else { return };
        let path = self.path.clone();
        let task = cx.background_spawn(async move {
            if only_eol_differs(&before, &after) {
                return DiffPane::EolOnly;
            }
            let d = text_diff(&plain_eol(&before), &plain_eol(&after), "file", TEXT_DIFF_CONTEXT);
            if d.identical {
                return DiffPane::Same;
            }
            DiffPane::Ready(Box::new(VersionDiff::build(&path, &d.unified)))
        });
        cx.spawn(async move |this, cx| {
            let built = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.diff_token != mine {
                    return;
                }
                if let DiffPane::Ready(d) = &built {
                    v.code.sync(d.rows.len());
                    v.code.resync(d.rows.len());
                }
                v.set_diff(built);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn restorable(&self) -> bool {
        let Some(id) = self.picks.picked.as_deref() else { return false };
        let Some(current) = self.current.ready().filter(|c| c.block.is_none()) else { return false };
        let text = self.texts.get(id).and_then(Slot::ready);
        !self.restoring && self.picks.against.is_none() && text.is_some_and(|t| plain_eol(t) != plain_eol(&current.text))
    }

    pub fn ask_restore(&mut self, cx: &mut Context<Self>) {
        if !self.restorable() {
            return;
        }
        self.note = None;
        self.confirm = self.picks.picked.clone().zip(self.current.ready().map(|c| c.mtime_ms));
        cx.notify();
    }

    pub fn cancel_restore(&mut self, cx: &mut Context<Self>) {
        self.confirm = None;
        cx.notify();
    }

    pub fn confirm_restore(&mut self, cx: &mut Context<Self>) {
        let Some((id, mtime)) = self.confirm.take() else { return };
        let Some(text) = self.texts.get(&id).and_then(Slot::ready).cloned() else { return };
        if !self.restorable() || self.current.ready().is_none_or(|c| c.mtime_ms != mtime) {
            self.note = Some("filehist.history.restore.changed");
            cx.notify();
            return;
        }
        self.restoring = true;
        self.write(restore_args(&self.path, &text, mtime), cx);
        cx.notify();
    }

    fn write(&mut self, args: Vec<Value>, cx: &mut Context<Self>) {
        let hub = cx.try_global::<ChannelHub>().map(|h| h.0.clone());
        let call = cx.background_spawn(async move {
            match hub {
                Some(h) => h.call("ccm:file-write", &args),
                None => Err(ChannelError::Offline),
            }
        });
        let (notice, name) = (self.notice.clone(), self.path.rsplit(['/', '\\']).next().unwrap_or_default().to_owned());
        cx.spawn(async move |this, cx| {
            let key = match restore_outcome(&call.await) {
                RestoreOutcome::Done => "filehist.history.restore.done",
                RestoreOutcome::Conflict => "filehist.history.restore.changed",
                RestoreOutcome::Failed(k) => k,
            };
            if this.update(cx, |v, cx| v.written(key, cx)).is_err()
                && let Some(notice) = notice
            {
                cx.update(|cx| {
                    let text = format!("{name}: {}", t(cx, key));
                    notice(text, cx);
                });
            }
        })
        .detach();
    }

    fn written(&mut self, key: &'static str, cx: &mut Context<Self>) {
        self.note = Some(key);
        self.restoring = false;
        if key == "filehist.history.restore.done" {
            cx.emit(HistoryEvent::Restored);
        }
        self.load(cx);
    }

    pub fn disk_changed(&mut self, cx: &mut Context<Self>) {
        if self.restoring || self.current == Slot::Loading {
            return;
        }
        self.check_token += 1;
        let (mine, epoch) = (self.check_token, self.epoch);
        request(cx, "ccm:read-file", vec![json!(self.path)], move |v: &mut HistoryView, reply: Reply, cx| {
            if v.check_token != mine || v.epoch != epoch {
                return;
            }
            let fresh = parse_current(&reply);
            if fresh == v.current {
                return;
            }
            v.current = fresh;
            if v.confirm.take().is_some() {
                v.note = Some("filehist.history.restore.changed");
            }
            v.ask_list(epoch, cx);
            v.rebuild(cx);
        });
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        cx.emit(HistoryEvent::Closed);
    }

}
