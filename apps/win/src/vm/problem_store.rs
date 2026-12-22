use crate::ui::i18n::{t, t_args};
use crate::vm::channels::{self, ChannelEvent, request};
use crate::vm::check_problems::{CheckPick, CheckState, Checks};
use crate::vm::problem_merge::{dedupe, within_root};
use crate::vm::run_dto::parse_run_event;
use crate::vm::run_problems::{Change, RunProblems, scan_lines};
use crate::vm::share;
use core_vm::editor::problems::{Problem, ProblemRun};
use gpui::{App, AppContext, Context, Entity, Global, Subscription, Task};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::time::Duration;

pub const SCAN_DELAY: Duration = Duration::from_millis(500);
pub const NOTIFY_DELAY: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct ProblemStore {
    model: RunProblems,
    checks: Checks,
    terminal: Vec<Problem>,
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

fn rebase(reply: &mut Value, root: &str) {
    let Ok(real) = std::fs::canonicalize(root) else { return };
    let real = real.to_string_lossy().into_owned();
    if real == root {
        return;
    }
    let Some(errors) = reply.get_mut("errors").and_then(Value::as_array_mut) else { return };
    for e in errors {
        let Some(file) = e.get("file").and_then(Value::as_str) else { continue };
        if let Some(rest) = file.strip_prefix(&real).filter(|r| r.starts_with(['/', '\\'])) {
            e["file"] = json!(format!("{root}{rest}"));
        }
    }
}

impl ProblemStore {
    pub fn runs(&self, cx: &App) -> Vec<ProblemRun> {
        let mut out: Vec<ProblemRun> = self
            .model
            .runs()
            .into_iter()
            .map(|r| ProblemRun { label: t_args(cx, "files.problems.src.run", &[("name", share::shown(cx, &r.label))]).to_string(), ..r })
            .collect();
        out.extend(self.checks.with_errors().map(|c| ProblemRun {
            label: t_args(cx, "files.problems.src.check", &[("name", share::shown(cx, &c.pick.name))]).to_string(),
            at: c.at,
            errors: c.errors.clone(),
        }));
        if !self.terminal.is_empty() {
            out.push(ProblemRun { label: t(cx, "files.problems.src.terminal").to_string(), at: 0.0, errors: self.terminal.clone() });
        }
        dedupe(out)
    }

    pub fn check(&self, root: &str) -> Option<&CheckState> {
        self.checks.get(root)
    }

    pub fn run_check(&mut self, root: &str, pick: CheckPick, cx: &mut Context<Self>) {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        let args = vec![json!({"dir": root, "check": {"source": pick.source, "name": pick.name}})];
        let Some(token) = self.checks.start(root, pick, at) else { return };
        let (hub, dir) = (channels::hub(cx), root.to_owned());
        let task = cx.background_spawn(async move {
            let mut reply = hub.call("ccm:check-run", &args).ok();
            if let Some(v) = reply.as_mut() {
                rebase(v, &dir);
            }
            reply
        });
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let reply = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.checks.finish(&root, token, reply.as_ref()) {
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub fn cancel_check(&mut self, root: &str, cx: &mut Context<Self>) {
        if !self.checks.cancel(root) {
            return;
        }
        request(cx, "ccm:check-cancel", vec![json!(root)], |_: &mut ProblemStore, _, _| {});
        cx.notify();
    }

    pub fn dismiss_check(&mut self, root: &str, cx: &mut Context<Self>) {
        if self.checks.dismiss(root) {
            cx.notify();
        }
    }

    pub fn set_terminal(&mut self, found: Vec<Problem>, cx: &mut Context<Self>) {
        if self.terminal != found {
            self.terminal = found;
            self.tell(cx);
        }
    }

    pub fn clear_under(&mut self, root: &str, cx: &mut Context<Self>) {
        let keep = |file: &str| !within_root(file, root);
        let runs = self.model.clear_problems(keep);
        let checks = self.checks.clear_errors(keep);
        if runs || checks {
            cx.notify();
        }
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
