use crate::vm::channels::{self, ChannelEvent};
use crate::vm::run_dto::parse_run_event;
use crate::vm::run_problems::{Change, RunProblems, scan_lines};
use core_vm::editor::problems::ProblemRun;
use gpui::{App, AppContext, Context, Entity, Global, Subscription, Task};
use std::collections::BTreeSet;
use std::time::Duration;

pub const SCAN_DELAY: Duration = Duration::from_millis(500);
pub const NOTIFY_DELAY: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct ProblemStore {
    model: RunProblems,
    stale: BTreeSet<String>,
    timer: Option<Task<()>>,
    busy: bool,
    telling: Option<Task<()>>,
    _sub: Option<Subscription>,
}

struct Shared(Entity<ProblemStore>);

impl Global for Shared {}

pub fn install(cx: &mut App) {
    if cx.has_global::<Shared>() {
        return;
    }
    let bus = channels::install_bus(cx);
    let store = cx.new(|cx| {
        let sub = cx.subscribe(&bus, |this: &mut ProblemStore, _, ev: &ChannelEvent, cx| this.on_event(ev, cx));
        ProblemStore { _sub: Some(sub), ..ProblemStore::default() }
    });
    cx.set_global(Shared(store));
}

pub fn store(cx: &App) -> Option<Entity<ProblemStore>> {
    cx.try_global::<Shared>().map(|s| s.0.clone())
}

impl ProblemStore {
    pub fn runs(&self) -> Vec<ProblemRun> {
        self.model.runs()
    }

    fn on_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        if ev.name != "ccm:run-event" {
            return;
        }
        let Some(e) = parse_run_event(&ev.payload) else { return };
        match self.model.apply(&e) {
            Change::None => {}
            Change::Runs => self.tell(cx),
            Change::Scan(id) => {
                self.stale.insert(id);
                self.arm(cx);
            }
        }
    }

    fn tell(&mut self, cx: &mut Context<Self>) {
        if self.telling.is_some() {
            return;
        }
        self.telling = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NOTIFY_DELAY).await;
            let _ = this.update(cx, |v, cx| {
                v.telling = None;
                cx.notify();
            });
        }));
    }

    fn arm(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SCAN_DELAY).await;
            let _ = this.update(cx, |v, cx| v.scan(cx));
        }));
    }

    fn scan(&mut self, cx: &mut Context<Self>) {
        let jobs: Vec<_> = std::mem::take(&mut self.stale).into_iter().filter_map(|id| self.model.scan_input(&id).map(|input| (id, input))).collect();
        let task = cx.background_spawn(async move { jobs.into_iter().map(|(id, input)| (id, scan_lines(&input.lines, &input.cwd), input.merge)).collect::<Vec<_>>() });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                v.busy = false;
                let mut changed = false;
                for (id, list, merge) in found {
                    changed |= v.model.set_scanned(&id, list, merge);
                }
                if changed {
                    v.tell(cx);
                }
                if !v.stale.is_empty() {
                    v.arm(cx);
                }
            });
        })
        .detach();
    }
}
