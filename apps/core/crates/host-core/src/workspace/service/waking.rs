use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use core_vm::workspace::{Pane, PaneState};
use serde_json::{json, Value};

use super::acts::{Acts, Fail, AGENT_PANES};
use super::text::{fill, text};
use super::WorkspaceService;
use crate::sync::lock;

pub const WAKE_MAX_MS: u64 = 45_000;
pub const STEADY_MS: u64 = 1_000;
pub const DRIVE_EVERY: Duration = Duration::from_millis(500);
const RESULTS_MAX: usize = 32;
const TYPE_STATES: [&str; 2] = ["idle", "working"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct After {
    pub note: Option<String>,
    pub toast: Option<(String, String)>,
}

struct Wait {
    id: String,
    text: String,
    until: u64,
    steady: Option<u64>,
    after: After,
}

#[derive(Default)]
pub struct Results {
    list: Mutex<VecDeque<(String, Option<Value>)>>,
    cv: Condvar,
}

impl Results {
    fn begin(&self, id: &str) {
        let mut l = lock(&self.list);
        l.push_back((id.to_owned(), None));
        while l.len() > RESULTS_MAX {
            l.pop_front();
        }
    }

    fn end(&self, id: &str, out: Value) {
        if let Some(e) = lock(&self.list).iter_mut().find(|e| e.0 == id) {
            e.1 = Some(out);
        }
        self.cv.notify_all();
    }

    pub fn wait(&self, id: &str, max: Duration) -> Option<Value> {
        let until = Instant::now() + max;
        let mut l = lock(&self.list);
        loop {
            match l.iter().find(|e| e.0 == id) {
                None => return None,
                Some((_, Some(v))) => return Some(v.clone()),
                Some(_) => {}
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            l = match self.cv.wait_timeout(l, left) {
                Ok((g, _)) => g,
                Err(e) => e.into_inner().0,
            };
        }
    }
}

#[derive(Default)]
pub struct Waking {
    next: u64,
    waits: BTreeMap<String, Wait>,
    pub results: Arc<Results>,
}

impl Waking {
    pub fn holds(&self, key: &str) -> bool {
        self.waits.contains_key(key)
    }

    pub fn is_empty(&self) -> bool {
        self.waits.is_empty()
    }

    pub fn follow(&mut self, actual: impl Fn(&str) -> String) {
        self.waits = std::mem::take(&mut self.waits).into_iter().map(|(k, w)| (actual(&k), w)).collect();
    }

    fn begin(&mut self, key: &str, body: &str, now: u64, after: After) -> String {
        self.next += 1;
        let id = format!("wake-{}", self.next);
        self.results.begin(&id);
        self.waits.insert(key.to_owned(), Wait { id: id.clone(), text: body.to_owned(), until: now + WAKE_MAX_MS, steady: None, after });
        id
    }

    fn steady(&mut self, key: &str, calm: bool, now: u64) -> bool {
        let Some(w) = self.waits.get_mut(key) else { return false };
        if !calm {
            w.steady = None;
            return false;
        }
        now.saturating_sub(*w.steady.get_or_insert(now)) >= STEADY_MS
    }
}

pub fn can_be_woken(a: &Acts, p: &Pane) -> bool {
    a.can_wake && p.is_term() && AGENT_PANES.contains(&p.preset_now()) && (p.state == PaneState::Parked || a.m.waking.holds(&p.key))
}

pub fn send(a: &mut Acts, key: &str, body: &str, submit: bool, after: After) -> Result<String, Fail> {
    let p = a.pane(key).filter(|p| can_be_woken(a, p)).ok_or(Fail::of("gone"))?;
    if a.m.waking.holds(key) || !Acts::is_idle_for_prompt(p) {
        return Err(Fail::with("busy", vec![key.to_owned()]));
    }
    a.m.mutate(a.io, |m| {
        if let Some(x) = m.pane_mut(key) {
            x.prefill = Some(body.to_owned());
            x.prefill_submit = submit.then_some(true);
            x.prefill_now = submit.then_some(true);
        }
    });
    let now = a.io.now_ms();
    a.drive = true;
    Ok(a.m.waking.begin(key, body, now, after))
}

fn calm(a: &Acts, p: &Pane) -> bool {
    a.ready_to_type(p) && a.io.menu_of(&p.key).is_none() && a.session_of(p).is_some_and(|s| TYPE_STATES.contains(&s.status.as_str()))
}

fn give_up(a: &mut Acts, key: &str, late: bool) {
    let Some(w) = a.m.waking.waits.remove(key) else { return };
    let name = a.pane(key).map_or_else(|| "Agent".to_owned(), |p| a.name_of(p, true));
    if a.pane(key).is_some_and(|p| p.prefill.as_deref() == Some(w.text.as_str())) {
        a.m.mutate(a.io, |m| {
            if let Some(x) = m.pane_mut(key) {
                x.prefill = None;
                x.prefill_submit = None;
                x.prefill_now = None;
            }
        });
    }
    let t = text(&a.io.locale());
    let secs = (WAKE_MAX_MS / 1000).to_string();
    a.io.toast(&fill(if late { t.wake_late } else { t.wake_gone }, &[("name", &name), ("n", &secs)]), "");
    a.m.waking.results.end(&w.id, json!({ "ok": false, "error": if late { "asleep" } else { "gone" } }));
}

fn hand_over(a: &mut Acts, key: &str) {
    let Some(w) = a.m.waking.waits.remove(key) else { return };
    let pane = a.pane(key).cloned();
    let name = pane.as_ref().map(|p| a.name_of(p, true)).unwrap_or_default();
    let terminal = pane.and_then(|p| p.terminal_id).filter(|t| !t.is_empty());
    if !a.deliver(key) {
        let t = text(&a.io.locale());
        a.io.toast(&fill(t.wake_gone, &[("name", &name)]), "");
        a.m.waking.results.end(&w.id, json!({ "ok": false, "error": "unavailable" }));
        return;
    }
    if let (Some(tid), Some(note)) = (&terminal, w.after.note) {
        a.notes.push((tid.clone(), note));
    }
    if let Some((title, detail)) = w.after.toast {
        a.io.toast(&title, &detail);
    }
    let mut out = json!({ "ok": true, "action": "send", "name": name, "queued": false });
    if let Some(t) = terminal {
        out["terminalId"] = json!(t);
    }
    a.m.waking.results.end(&w.id, out);
}

pub fn step(a: &mut Acts) {
    let now = a.io.now_ms();
    let keys: Vec<(String, u64)> = a.m.waking.waits.iter().map(|(k, w)| (k.clone(), w.until)).collect();
    for (key, until) in keys {
        let Some(p) = a.pane(&key).cloned() else {
            give_up(a, &key, false);
            continue;
        };
        if matches!(p.state, PaneState::Exited | PaneState::Gone | PaneState::Error) || !AGENT_PANES.contains(&p.preset_now()) {
            give_up(a, &key, false);
        } else if now >= until {
            give_up(a, &key, true);
        } else {
            let ok = calm(a, &p);
            if a.m.waking.steady(&key, ok, now) {
                hand_over(a, &key);
            }
        }
    }
}

impl WorkspaceService {
    pub fn drive_waking(&self) -> bool {
        let (notes, more) = {
            let mut m = lock(&self.model);
            let mut a = Acts::new(self.io.as_ref(), &mut m);
            step(&mut a);
            let notes = std::mem::take(&mut a.notes);
            let more = !m.waking.is_empty();
            if !more {
                self.driving.store(false, std::sync::atomic::Ordering::SeqCst);
            }
            (notes, more)
        };
        self.add_notes(notes);
        more
    }

    pub(super) fn start_driving(&self) {
        if !self.driving.swap(true, std::sync::atomic::Ordering::SeqCst) && !self.io.drive_waking() {
            self.driving.store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }

    pub fn wake_result(&self, id: &str, max: Duration) -> Option<Value> {
        let results = lock(&self.model).waking.results.clone();
        results.wait(id, max)
    }
}
