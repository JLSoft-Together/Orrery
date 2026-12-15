use super::cache;
use super::dto::Event;
use super::source::{Conn, SessionSource, SourceMsg};
use super::state::MonitorState;
use super::tree::{RailTree, build};
use gpui::{AppContext, Context, Task};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

const SAVE_DELAY: Duration = Duration::from_secs(10);

pub struct VmModel {
    pub state: MonitorState,
    pub conn: Conn,
    pub tree: Rc<RailTree>,
    pub screens: HashMap<String, Arc<str>>,
    pub received: bool,
    persist: bool,
    save_pending: bool,
    _pump: Option<Task<()>>,
}

impl VmModel {
    pub fn empty() -> VmModel {
        VmModel {
            state: MonitorState::default(),
            conn: Conn::Connecting,
            tree: Rc::new(RailTree::default()),
            screens: HashMap::new(),
            received: false,
            persist: false,
            save_pending: false,
            _pump: None,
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
        let mut model = VmModel::empty();
        model.persist = persist;
        model._pump = Some(pump);
        if persist {
            model.load_cache(cx);
        }
        model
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
            self.schedule_save(cx);
        }
        if changed {
            cx.notify();
        }
    }

    pub fn rebuild(&mut self) {
        self.tree = Rc::new(build(&self.state, jiff::Timestamp::now()));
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
            assert_eq!(m.tree.session_count, 6);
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
}
