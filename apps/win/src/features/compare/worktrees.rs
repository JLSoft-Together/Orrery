use super::diff::{DiffList, Shown};
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::Dismiss;
use crate::vm::channels::hub;
use crate::vm::fetch::Fetch;
use crate::vm::git_remote::OpError;
use crate::vm::wt_compare::{self as wt, AgentAt, DiffEntry, DiffList as Files, FilePatch, Outcome, Pair, Side, Ticket, UndoTicket};
use core_vm::diff::parse_unified_diff;
use gpui::{App, AppContext, Context, EventEmitter, FocusHandle, Focusable, SharedString, UniformListScrollHandle};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    From,
    Into,
}

pub struct WtCompareView {
    pub(super) focus: FocusHandle,
    repo: String,
    agents: Vec<AgentAt>,
    pub(super) sides: Fetch<Vec<Side>>,
    from: Option<String>,
    into: Option<String>,
    pub(super) files: Fetch<Files>,
    selected: Option<String>,
    pub(super) patch: Fetch<FilePatch>,
    pub(super) diff: DiffList,
    pub(super) results: BTreeMap<String, Outcome>,
    undos: BTreeMap<(String, String), UndoTicket>,
    busy: Option<String>,
    pub(super) scroll: UniformListScrollHandle,
    side_seq: u64,
    list_seq: u64,
    patch_seq: u64,
}

impl EventEmitter<Dismiss> for WtCompareView {}

impl Focusable for WtCompareView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl WtCompareView {
    pub fn new(repo: String, agents: Vec<AgentAt>, cx: &mut Context<Self>) -> WtCompareView {
        let mut v = WtCompareView {
            focus: cx.focus_handle(),
            repo,
            agents,
            sides: Fetch::Idle,
            from: None,
            into: None,
            files: Fetch::Idle,
            selected: None,
            patch: Fetch::Idle,
            diff: DiffList::default(),
            results: BTreeMap::new(),
            undos: BTreeMap::new(),
            busy: None,
            scroll: UniformListScrollHandle::new(),
            side_seq: 0,
            list_seq: 0,
            patch_seq: 0,
        };
        v.load_sides(cx);
        v
    }

    pub fn sides(&self) -> &[Side] {
        self.sides.ready().map(Vec::as_slice).unwrap_or_default()
    }

    pub fn pair(&self) -> Option<Pair> {
        Pair::of(self.sides(), self.from.as_deref(), self.into.as_deref())
    }

    pub fn picked(&self, role: Role) -> Option<&str> {
        match role {
            Role::From => self.from.as_deref(),
            Role::Into => self.into.as_deref(),
        }
    }

    pub fn files(&self) -> &[DiffEntry] {
        self.files.ready().map(|f| f.files.as_slice()).unwrap_or_default()
    }

    pub fn files_error(&self) -> Option<&OpError> {
        self.files.error()
    }

    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    pub fn result(&self, path: &str) -> Option<&Outcome> {
        self.results.get(path)
    }

    pub fn busy(&self) -> Option<&str> {
        self.busy.as_deref()
    }

    pub fn head(&self, role: Role, cx: &App) -> Option<SharedString> {
        let pair = self.pair()?;
        let (side, key) = match role {
            Role::From => (pair.from, "x5.wt.headFrom"),
            Role::Into => (pair.into, "x5.wt.headInto"),
        };
        let agents = wt::agents_in(&self.agents, self.sides(), &side);
        let who = if agents.is_empty() { t(cx, "x5.wt.noAgent").to_string() } else { agents.join(", ") };
        Some(t_args(cx, key, &[("branch", side.branch), ("path", side.path), ("agent", who)]))
    }

    pub(super) fn agent_line(&self, side: &Side) -> Vec<String> {
        wt::agents_in(&self.agents, self.sides(), side)
    }

    pub fn load_sides(&mut self, cx: &mut Context<Self>) {
        self.side_seq += 1;
        let mine = self.side_seq;
        if self.sides.ready().is_none() {
            self.sides = Fetch::Loading;
        }
        let (hub, repo) = (hub(cx), self.repo.clone());
        let task = cx.background_spawn(async move { wt::load_sides(hub.as_ref(), &repo) });
        cx.spawn(async move |this, cx| {
            let got = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.side_seq == mine {
                    v.sides = Fetch::from_result(got);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub fn pick(&mut self, role: Role, path: &str, cx: &mut Context<Self>) {
        if self.busy.is_some() || !self.sides().iter().any(|s| s.path == path) {
            return;
        }
        let path = Some(path.to_owned());
        let (mine, other) = match role {
            Role::From => (&mut self.from, &mut self.into),
            Role::Into => (&mut self.into, &mut self.from),
        };
        if *other == path {
            *other = None;
        }
        *mine = path;
        self.pair_changed(cx);
    }

    pub fn swap(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        std::mem::swap(&mut self.from, &mut self.into);
        self.pair_changed(cx);
    }

    fn pair_changed(&mut self, cx: &mut Context<Self>) {
        self.results.clear();
        self.files = Fetch::Idle;
        self.clear_selection();
        self.list_seq += 1;
        self.load_files(cx);
        cx.notify();
    }

    fn clear_selection(&mut self) {
        self.selected = None;
        self.patch = Fetch::Idle;
        self.patch_seq += 1;
        self.diff.set(None);
    }

    pub fn load_files(&mut self, cx: &mut Context<Self>) {
        let Some(pair) = self.pair() else { return };
        self.list_seq += 1;
        let mine = self.list_seq;
        if self.files.ready().is_none() {
            self.files = Fetch::Loading;
        }
        let hub = hub(cx);
        let task = cx.background_spawn(async move { wt::load_list(hub.as_ref(), &pair) });
        cx.spawn(async move |this, cx| {
            let got = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.list_seq != mine {
                    return;
                }
                v.files = Fetch::from_result(got);
                if v.selected.as_ref().is_some_and(|s| !v.files().iter().any(|f| &f.path == s)) {
                    v.clear_selection();
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn select(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(pair) = self.pair().filter(|_| self.busy.is_none()) else { return };
        if !self.files().iter().any(|f| f.path == path) {
            return;
        }
        self.clear_selection();
        self.selected = Some(path.to_owned());
        self.patch = Fetch::Loading;
        let mine = self.patch_seq;
        let (hub, path) = (hub(cx), path.to_owned());
        let task = cx.background_spawn(async move {
            let got = wt::load_patch(hub.as_ref(), &pair, &path);
            let shown = got.as_ref().ok().filter(|p| !p.too_large).map(|p| Shown::of(&parse_unified_diff(&p.text).into_iter().next().unwrap_or_default()));
            (got, shown)
        });
        cx.spawn(async move |this, cx| {
            let (got, shown) = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.patch_seq == mine {
                    v.patch = Fetch::from_result(got);
                    v.diff.set(shown.map(Arc::new));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub fn set_two(&mut self, two: bool, cx: &mut Context<Self>) {
        self.diff.set_two(two);
        cx.notify();
    }

    fn ticket(&self) -> Option<Ticket> {
        let path = self.selected.clone()?;
        let delete = self.files().iter().find(|f| f.path == path)?.only_in_target();
        let shown = self.patch.ready().filter(|p| !p.too_large)?.clone();
        Some(Ticket { repo: self.repo.clone(), pair: self.pair()?, path, shown, delete })
    }

    pub fn undo_for(&self, path: &str) -> Option<&UndoTicket> {
        let into = self.pair()?.into.path;
        self.undos.get(&(into, path.to_owned()))
    }

    pub fn can_undo(&self) -> bool {
        self.busy.is_none() && self.selected.as_deref().is_some_and(|p| self.undo_for(p).is_some())
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.selected.clone().filter(|_| self.can_undo()) else { return };
        let Some(ticket) = self.undo_for(&path).cloned() else { return };
        let dir = ticket.dir.clone();
        self.busy = Some(path.clone());
        let hub = hub(cx);
        let task = cx.background_spawn(async move { wt::undo(hub.as_ref(), &ticket) });
        cx.spawn(async move |this, cx| {
            let outcome = task.await;
            let _ = this.update(cx, |v, cx| v.undone(dir, path, outcome, cx));
        })
        .detach();
        cx.notify();
    }

    fn undone(&mut self, dir: String, path: String, outcome: Outcome, cx: &mut Context<Self>) {
        self.busy = None;
        let spent = match &outcome {
            Outcome::Undone => true,
            Outcome::UndoFailed(e) => matches!(e.code.as_str(), "expired" | "stale"),
            _ => false,
        };
        if spent {
            self.undos.remove(&(dir, path.clone()));
        }
        self.results.insert(path, outcome);
        self.load_sides(cx);
        cx.notify();
    }

    pub fn can_take(&self) -> bool {
        self.busy.is_none() && self.ticket().is_some()
    }

    pub fn take(&mut self, cx: &mut Context<Self>) {
        let Some(ticket) = self.ticket().filter(|_| self.busy.is_none()) else { return };
        self.busy = Some(ticket.path.clone());
        self.results.remove(&ticket.path);
        let (hub, path) = (hub(cx), ticket.path.clone());
        let task = cx.background_spawn(async move { wt::take_undoable(hub.as_ref(), &ticket) });
        cx.spawn(async move |this, cx| {
            let (outcome, undo) = task.await;
            let _ = this.update(cx, |v, cx| {
                if let Some(u) = undo {
                    v.undos.insert((u.dir.clone(), path.clone()), u);
                }
                v.taken(path, outcome, cx)
            });
        })
        .detach();
        cx.notify();
    }

    fn taken(&mut self, path: String, outcome: Outcome, cx: &mut Context<Self>) {
        self.busy = None;
        if outcome != Outcome::Cancelled {
            let stale = matches!(&outcome, Outcome::Failed(e) if e.code == "stale");
            self.results.insert(path.clone(), outcome);
            self.load_sides(cx);
            self.load_files(cx);
            if stale && self.selected.as_deref() == Some(path.as_str()) {
                self.select(&path, cx);
            }
        }
        cx.notify();
    }
}
