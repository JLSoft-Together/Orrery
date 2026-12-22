use super::problem_cursor::{ScanCursor, cursor_abs};
use super::session::TermSession;
use super::view::TerminalView;
use crate::vm::problem_merge::within_root;
use crate::vm::problem_store;
use core_vm::editor::problems::Problem;
use gpui::{App, AppContext, Context, Entity, EntityId, Global, Task};
use parking_lot::Mutex;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;
use std::sync::{Arc, Weak};
use std::time::Duration;
use term_core::TermModel;
use term_core::problems::{SCAN_MAX_PROBLEMS, parse_terminal_problems};

pub const TERM_DELAY: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Pane {
    cwd: String,
    model: Weak<Mutex<TermModel>>,
    cursor: ScanCursor,
    submits: u64,
    commands: u64,
    epoch: u64,
    found: VecDeque<Problem>,
}

impl Pane {
    fn expire(&mut self, floor: i64) -> bool {
        self.cursor.expire(floor);
        self.epoch += 1;
        let had = !self.found.is_empty();
        self.found.clear();
        had
    }

    fn add(&mut self, fresh: Vec<Problem>) -> bool {
        let mut changed = false;
        for p in fresh {
            if !self.found.contains(&p) {
                self.found.push_back(p);
                changed = true;
            }
        }
        while self.found.len() > SCAN_MAX_PROBLEMS {
            self.found.pop_front();
        }
        changed
    }
}

struct Job {
    id: EntityId,
    epoch: u64,
    model: Arc<Mutex<TermModel>>,
    cursor: ScanCursor,
    cwd: String,
}

#[derive(Default)]
pub struct TermScan {
    panes: BTreeMap<EntityId, Pane>,
    roots: BTreeMap<EntityId, String>,
    dirty: BTreeSet<EntityId>,
    busy: bool,
    timer: Option<Task<()>>,
    scans: u64,
}

struct Shared(Entity<TermScan>);

impl Global for Shared {}

fn shared(cx: &mut App) -> Entity<TermScan> {
    if let Some(s) = cx.try_global::<Shared>() {
        return s.0.clone();
    }
    let scan = cx.new(|_| TermScan::default());
    cx.set_global(Shared(scan.clone()));
    scan
}

fn existing(cx: &App) -> Option<Entity<TermScan>> {
    cx.try_global::<Shared>().map(|s| s.0.clone())
}

pub fn watch(view: &Entity<TerminalView>, cwd: Option<String>, cx: &mut App) {
    let Some(cwd) = cwd else { return };
    let (scan, id) = (shared(cx), view.entity_id());
    let session = view.read(cx).session.clone();
    let weak = scan.downgrade();
    cx.observe_release(view, move |_, cx| {
        let _ = weak.update(cx, |s, cx| s.close(id, cx));
    })
    .detach();
    scan.update(cx, |s, cx| {
        s.panes.insert(id, Pane { cwd, ..Pane::default() });
        if let Some(session) = session {
            s.output(id, &session, cx);
        }
    });
}

pub(super) fn output(id: EntityId, session: &Option<Rc<TermSession>>, cx: &mut App) {
    if let (Some(scan), Some(session)) = (existing(cx), session) {
        scan.update(cx, |s, cx| s.output(id, session, cx));
    }
}

pub fn root_opened(owner: EntityId, root: &str, cx: &mut App) {
    let root = root.to_owned();
    shared(cx).update(cx, |s, cx| {
        s.roots.insert(owner, root.clone());
        let under: Vec<EntityId> = s.panes.iter().filter(|(_, p)| within_root(&p.cwd, &root)).map(|(id, _)| *id).collect();
        if !under.is_empty() {
            s.dirty.extend(under);
            s.arm(cx);
        }
    });
}

pub fn root_closed(owner: EntityId, cx: &mut App) {
    if let Some(scan) = existing(cx) {
        scan.update(cx, |s, _| {
            s.roots.remove(&owner);
        });
    }
}

pub fn dismiss(root: &str, cx: &mut App) {
    let Some(scan) = existing(cx) else { return };
    scan.update(cx, |s, cx| s.dismiss(root, cx));
}

pub fn scans(cx: &App) -> u64 {
    existing(cx).map_or(0, |s| s.read(cx).scans)
}

impl TermScan {
    fn output(&mut self, id: EntityId, session: &TermSession, cx: &mut Context<Self>) {
        let Some(pane) = self.panes.get_mut(&id) else { return };
        if pane.model.strong_count() == 0 {
            pane.model = session.model_handle();
        }
        let (submits, submitted_at) = session.submitted();
        let commands = {
            let marks = session.marks();
            let m = marks.lock();
            m.finished + u64::from(m.running.is_some())
        };
        let mut cleared = false;
        if submits != pane.submits {
            pane.submits = submits;
            cleared |= pane.expire(submitted_at);
        }
        if commands > pane.commands {
            pane.commands = commands;
            let end = pane.cursor.end();
            cleared |= pane.expire(end);
        }
        let wanted = self.roots.values().any(|r| within_root(&pane.cwd, r));
        if wanted {
            self.dirty.insert(id);
            self.arm(cx);
        }
        if cleared {
            self.publish(cx);
        }
    }

    fn close(&mut self, id: EntityId, cx: &mut Context<Self>) {
        self.dirty.remove(&id);
        if self.panes.remove(&id).is_some_and(|p| !p.found.is_empty()) {
            self.publish(cx);
        }
    }

    fn dismiss(&mut self, root: &str, cx: &mut Context<Self>) {
        let mut cleared = false;
        for pane in self.panes.values_mut() {
            if !within_root(&pane.cwd, root) && !pane.found.iter().any(|p| within_root(&p.file, root)) {
                continue;
            }
            let end = pane.model.upgrade().map_or_else(|| pane.cursor.end(), |m| cursor_abs(&m.lock()));
            cleared |= pane.expire(end);
        }
        if cleared {
            self.publish(cx);
        }
    }

    fn publish(&self, cx: &mut App) {
        let Some(store) = problem_store::store(cx) else { return };
        let all: Vec<Problem> = self.panes.values().flat_map(|p| p.found.iter().cloned()).collect();
        store.update(cx, |s, cx| s.set_terminal(all, cx));
    }

    fn arm(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TERM_DELAY).await;
            let _ = this.update(cx, |v, cx| v.scan(cx));
        }));
    }

    fn scan(&mut self, cx: &mut Context<Self>) {
        let jobs: Vec<Job> = std::mem::take(&mut self.dirty)
            .into_iter()
            .filter_map(|id| {
                let p = self.panes.get(&id)?;
                Some(Job { id, epoch: p.epoch, model: p.model.upgrade()?, cursor: p.cursor, cwd: p.cwd.clone() })
            })
            .collect();
        self.scans += jobs.len() as u64;
        let task = cx.background_spawn(async move {
            jobs.into_iter()
                .map(|Job { id, epoch, model, mut cursor, cwd }| {
                    let lines = cursor.read(&model.lock());
                    let mut scan = parse_terminal_problems(&lines, Some(&cwd));
                    if scan.truncated {
                        scan = parse_terminal_problems(&lines[lines.len().saturating_sub(SCAN_MAX_PROBLEMS)..], Some(&cwd));
                    }
                    let found: Vec<Problem> = scan
                        .errors
                        .into_iter()
                        .map(|p| Problem { file: p.file, line: p.line as f64, col: p.col as f64, message: p.message, severity: p.severity.as_str().to_owned() })
                        .collect();
                    (id, epoch, cursor, found)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let done = task.await;
            let _ = this.update(cx, |v, cx| {
                v.busy = false;
                let mut changed = false;
                for (id, epoch, cursor, found) in done {
                    let Some(pane) = v.panes.get_mut(&id) else { continue };
                    if pane.epoch != epoch {
                        v.dirty.insert(id);
                        continue;
                    }
                    pane.cursor = cursor;
                    changed |= pane.add(found);
                }
                if changed {
                    v.publish(cx);
                }
                if !v.dirty.is_empty() {
                    v.arm(cx);
                }
            });
        })
        .detach();
    }
}
