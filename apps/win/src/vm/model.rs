use super::cache;
use super::commands::{CoreCommand, SessionCommands, clean_alias};
use super::dto::Event;
use super::git::GitSource;
use super::machines::{MachineInfo, PeerMachine, Questions};
use super::source::{Conn, SessionSource, SourceMsg};
use super::state::MonitorState;
use super::tree::{RailTree, build_with};
use super::worktrees::WorktreeIndex;
use gpui::{AppContext, Context, Task};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

const SAVE_DELAY: Duration = Duration::from_secs(10);
pub const FAST_TICK: Duration = Duration::from_secs(1);
pub const SLOW_TICK: Duration = Duration::from_secs(30);

pub fn tick_interval(youngest_secs: Option<i64>) -> Duration {
    match youngest_secs {
        Some(s) if s < 60 => FAST_TICK,
        _ => SLOW_TICK,
    }
}

pub struct VmModel {
    pub state: MonitorState,
    pub conn: Conn,
    pub tree: Rc<RailTree>,
    pub screens: HashMap<String, Arc<str>>,
    pub received: bool,
    pub local: MachineInfo,
    pub peers: Vec<PeerMachine>,
    pub questions: Questions,
    pub worktrees: WorktreeIndex,
    pub pinned: std::collections::BTreeSet<String>,
    git: Option<Arc<dyn GitSource>>,
    commands: Option<Arc<dyn SessionCommands>>,
    persist: bool,
    save_pending: bool,
    _pump: Option<Task<()>>,
    _tick: Option<Task<()>>,
}

impl VmModel {
    pub fn empty() -> VmModel {
        VmModel {
            state: MonitorState::default(),
            conn: Conn::Connecting,
            tree: Rc::new(RailTree::default()),
            screens: HashMap::new(),
            received: false,
            local: MachineInfo::local(),
            peers: Vec::new(),
            questions: Questions::new(),
            worktrees: WorktreeIndex::default(),
            pinned: Default::default(),
            git: None,
            commands: None,
            persist: false,
            save_pending: false,
            _pump: None,
            _tick: None,
        }
    }

    pub fn start(source: Box<dyn SessionSource>, persist: bool, cx: &mut Context<Self>) -> VmModel {
        let (tx, rx) = async_channel::unbounded::<SourceMsg>();
        source.start(tx);
        let pump = cx.spawn(async move |this, cx| {
            while let Ok(first) = rx.recv().await {
                let mut batch = vec![first];
                while let Ok(m) = rx.try_recv() {
                    batch.push(m);
                }
                if this.update(cx, |m, cx| m.apply_batch(batch, cx)).is_err() {
                    break;
                }
            }
        });
        let tick = cx.spawn(async move |this, cx| {
            loop {
                let Ok(wait) = this.update(cx, |m, _| tick_interval(m.tree.youngest)) else { break };
                cx.background_executor().timer(wait).await;
                if this.update(cx, |m, cx| m.tick(cx)).is_err() {
                    break;
                }
            }
        });
        let mut model = VmModel::empty();
        model.persist = persist;
        model._pump = Some(pump);
        model._tick = Some(tick);
        if persist {
            model.load_cache(cx);
        }
        model
    }

    pub fn set_machines(&mut self, peers: Vec<PeerMachine>, questions: Questions, cx: &mut Context<Self>) {
        self.peers = peers;
        self.questions = questions;
        self.rebuild();
        cx.notify();
    }

    pub fn set_commands(&mut self, commands: Arc<dyn SessionCommands>) {
        self.commands = Some(commands);
    }

    pub fn set_pinned(&mut self, ids: impl IntoIterator<Item = String>, cx: &mut Context<Self>) {
        self.pinned = ids.into_iter().collect();
        self.after_local_change(cx);
    }

    pub fn toggle_pin(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let on = !self.pinned.remove(id);
        if on {
            self.pinned.insert(id.to_owned());
        }
        let list: Vec<String> = self.pinned.iter().cloned().collect();
        super::prefs_store::update(cx, |p| p.pinned = list);
        self.after_local_change(cx);
        on
    }

    pub fn rename(&mut self, id: &str, raw: &str, cx: &mut Context<Self>) -> bool {
        if self.state.terminal(id).is_none() {
            return false;
        }
        let alias = clean_alias(raw);
        let mut patch = serde_json::Map::new();
        patch.insert("id".into(), id.into());
        patch.insert("alias".into(), alias.clone().map_or(serde_json::Value::Null, Into::into));
        self.state.apply(Event::TerminalPatch(patch));
        self.after_local_change(cx);
        self.commands.as_ref().is_some_and(|c| c.send(CoreCommand::Alias { id: id.to_owned(), alias }))
    }

    pub fn dismiss(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if !self.state.terminal(id).is_some_and(|t| t.ended_at.is_some()) {
            return false;
        }
        self.state.apply(Event::TerminalRemoved(id.to_owned()));
        self.after_local_change(cx);
        self.commands.as_ref().is_some_and(|c| c.send(CoreCommand::Dismiss { id: id.to_owned() }))
    }

    fn after_local_change(&mut self, cx: &mut Context<Self>) {
        self.rebuild();
        cx.notify();
    }

    pub fn set_git(&mut self, git: Arc<dyn GitSource>, cx: &mut Context<Self>) {
        self.git = Some(git);
        self.ensure_worktrees(cx);
    }

    pub fn refresh_worktrees(&mut self, cx: &mut Context<Self>) {
        let ask = self.worktrees.refresh(std::time::Instant::now());
        self.query_worktrees(ask, cx);
        self.ensure_worktrees(cx);
    }

    fn ensure_worktrees(&mut self, cx: &mut Context<Self>) {
        if self.git.is_none() {
            return;
        }
        let cwds: Vec<String> = self.state.terminals.iter().filter_map(|t| t.cwd.clone()).collect();
        let ask = self.worktrees.ensure(cwds.iter().map(String::as_str));
        self.query_worktrees(ask, cx);
    }

    fn query_worktrees(&mut self, cwds: Vec<String>, cx: &mut Context<Self>) {
        let Some(git) = self.git.clone() else { return };
        for cwd in cwds {
            let git = git.clone();
            let ask = cwd.clone();
            let task = cx.background_spawn(async move { git.worktrees(&ask).unwrap_or_default() });
            cx.spawn(async move |this, cx| {
                let list = task.await;
                let _ = this.update(cx, |m, cx| {
                    if m.worktrees.apply(&cwd, &list) {
                        m.rebuild();
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub fn tick(&mut self, cx: &mut Context<Self>) {
        let next = self.build();
        if next != *self.tree {
            self.tree = Rc::new(next);
            cx.notify();
        }
    }

    pub fn state_of(&self, session: &str) -> Option<(&MachineInfo, &MonitorState)> {
        if self.state.terminal(session).is_some() {
            return Some((&self.local, &self.state));
        }
        self.peers.iter().find(|p| p.state.terminal(session).is_some()).map(|p| (&p.info, &p.state))
    }

    pub fn questions_of(&self, machine: &str) -> Option<&Questions> {
        if machine == self.local.id {
            return Some(&self.questions);
        }
        self.peers.iter().find(|p| p.info.id == machine).map(|p| &p.questions)
    }

    fn load_cache(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = cache::dir() else { return };
        let task = cx.background_spawn(async move { cache::load_from(&dir) });
        cx.spawn(async move |this, cx| {
            let Some(snap) = task.await else { return };
            let _ = this.update(cx, |m, cx| {
                if m.received {
                    return;
                }
                m.state = MonitorState::from_snapshot(snap);
                m.conn = Conn::Cached;
                m.rebuild();
                cx.notify();
            });
        })
        .detach();
    }

    pub fn apply_batch(&mut self, batch: Vec<SourceMsg>, cx: &mut Context<Self>) {
        let mut changed = false;
        let mut got_events = false;
        for msg in batch {
            match msg {
                SourceMsg::Conn(c) => {
                    if self.conn != c {
                        self.conn = c;
                        changed = true;
                    }
                }
                SourceMsg::Events(events) => {
                    for ev in events {
                        if matches!(ev, Event::Snapshot(_)) {
                            self.received = true;
                        }
                        changed |= self.state.apply(ev);
                        got_events = true;
                    }
                }
                SourceMsg::Screen { terminal_id, ansi } => {
                    self.screens.insert(terminal_id, Arc::from(ansi));
                    changed = true;
                }
            }
        }
        if got_events {
            self.rebuild();
            self.ensure_worktrees(cx);
            self.schedule_save(cx);
        }
        if changed {
            cx.notify();
        }
    }

    fn build(&self) -> RailTree {
        let mut tree = build_with(&self.state, &self.peers, Some(&self.worktrees.table), jiff::Timestamp::now());
        super::tree::apply_pins(&mut tree, &self.pinned);
        tree
    }

    pub fn rebuild(&mut self) {
        self.tree = Rc::new(self.build());
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        if !self.persist || self.save_pending || !self.received {
            return;
        }
        self.save_pending = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let Ok(snap) = this.update(cx, |m, _| {
                m.save_pending = false;
                m.state.to_snapshot()
            }) else {
                return;
            };
            let Some(dir) = cache::dir() else { return };
            let _ = cx.background_spawn(async move { cache::save_to(&dir, &snap) }).await;
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::fixture::FixtureSource;
    use gpui::TestAppContext;

    #[gpui::test]
    async fn fixture_source_fills_model(cx: &mut TestAppContext) {
        let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
        cx.run_until_parked();
        vm.read_with(cx, |m, _| {
            assert_eq!(m.conn, Conn::Fixture);
            assert!(m.received);
            assert_eq!(m.tree.session_count, 3);
            assert_eq!(m.screens.len(), 2);
        });
    }

    #[gpui::test]
    fn batch_coalesces_into_one_notify(cx: &mut TestAppContext) {
        let vm = cx.new(|_| VmModel::empty());
        let notified = std::rc::Rc::new(std::cell::Cell::new(0));
        let n = notified.clone();
        let _sub = cx.update(|cx| cx.observe(&vm, move |_, _| n.set(n.get() + 1)));
        vm.update(cx, |m, cx| {
            let snap = crate::vm::fixture::snapshot(jiff::Timestamp::now());
            m.apply_batch(vec![SourceMsg::Conn(Conn::Live), SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
        });
        cx.run_until_parked();
        assert_eq!(notified.get(), 1);
        vm.read_with(cx, |m, _| assert_eq!(m.conn, Conn::Live));
    }

    #[gpui::test]
    fn rename_and_dismiss_patch_locally_and_send(cx: &mut TestAppContext) {
        let vm = cx.new(|_| VmModel::empty());
        let rec = Arc::new(crate::vm::commands::RecordingCommands::default());
        let now = jiff::Timestamp::now();
        let mut snap = crate::vm::fixture::snapshot(now);
        snap.terminals[2].ended_at = Some(now.to_string());
        vm.update(cx, |m, cx| {
            m.set_commands(rec.clone());
            m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
            assert!(m.rename("t-rail", " Rail fix ", cx));
            assert!(!m.rename("nope", "x", cx));
            assert!(!m.dismiss("t-rail", cx));
            assert!(m.dismiss("t-log", cx));
        });
        vm.read_with(cx, |m, _| {
            assert_eq!(m.state.terminal("t-rail").and_then(|t| t.alias.as_deref()), Some("Rail fix"));
            assert!(m.state.terminal("t-log").is_none());
            assert!(m.tree.sessions().any(|(_, _, _, s)| s.title == "Rail fix"));
        });
        assert_eq!(rec.sent().len(), 2);
    }

    #[test]
    fn tick_is_fast_only_for_young_sessions() {
        assert_eq!(tick_interval(Some(5)), FAST_TICK);
        assert_eq!(tick_interval(Some(120)), SLOW_TICK);
        assert_eq!(tick_interval(None), SLOW_TICK);
    }

    #[gpui::test]
    fn machines_join_tree_and_idle_tick_is_silent(cx: &mut TestAppContext) {
        let vm = cx.new(|_| VmModel::empty());
        let now = jiff::Timestamp::now();
        vm.update(cx, |m, cx| {
            m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(crate::vm::fixture::snapshot(now)))])], cx);
            m.set_machines(crate::vm::fixture_peers::peers(now), crate::vm::fixture_peers::local_questions(), cx);
        });
        let notified = std::rc::Rc::new(std::cell::Cell::new(0));
        let n = notified.clone();
        let _sub = cx.update(|cx| cx.observe(&vm, move |_, _| n.set(n.get() + 1)));
        vm.update(cx, |m, cx| m.tick(cx));
        cx.run_until_parked();
        assert!(notified.get() <= 1);
        vm.update(cx, |m, cx| m.set_git(Arc::new(crate::vm::git_sample::SampleGitSource::default()), cx));
        cx.run_until_parked();
        vm.read_with(cx, |m, _| assert!(m.worktrees.table.lookup("/Users/dev/work/orrery-wt/fix-crop").is_some()));
        vm.read_with(cx, |m, _| {
            assert_eq!(m.tree.machines.len(), 3);
            assert_eq!(m.state_of("t-crop").map(|(i, _)| i.id.as_str()), Some("mac-mini"));
            assert_eq!(m.state_of("t-rail").map(|(i, _)| i.id.as_str()), Some("local"));
            assert!(m.questions_of("mac-mini").is_some_and(|q| q.contains_key("t-crop")));
        });
    }
}
