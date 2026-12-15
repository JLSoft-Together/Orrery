use super::machines::SessionRef;
use super::status::Status;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const PER_PROJECT: usize = 3;
pub const WINDOW: Duration = Duration::from_secs(60);
pub const BODY_MAX: usize = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyKind {
    Waiting,
    Error,
    Done,
}

impl NotifyKind {
    pub fn key(self) -> &'static str {
        match self {
            NotifyKind::Waiting => "notify.kind.waiting",
            NotifyKind::Error => "notify.kind.error",
            NotifyKind::Done => "notify.kind.done",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotifyInput {
    pub session: SessionRef,
    pub project: String,
    pub title: String,
    pub status: Status,
    pub waiting_for: Option<String>,
    pub changed_files: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotifyEvent {
    pub session: SessionRef,
    pub project: String,
    pub title: String,
    pub kind: NotifyKind,
    pub detail: Option<String>,
}

#[derive(Debug, Default)]
pub struct NotifyTracker {
    last: HashMap<SessionRef, Status>,
    primed: bool,
}

fn kind_of(before: Option<Status>, now: Status, changed_files: u32) -> Option<NotifyKind> {
    match now {
        Status::Waiting => Some(NotifyKind::Waiting),
        Status::Error => Some(NotifyKind::Error),
        Status::Done | Status::Idle if before == Some(Status::Working) && changed_files > 0 => Some(NotifyKind::Done),
        _ => None,
    }
}

impl NotifyTracker {
    pub fn events(&mut self, inputs: &[NotifyInput]) -> Vec<NotifyEvent> {
        let mut out = Vec::new();
        let mut next = HashMap::with_capacity(inputs.len());
        for i in inputs {
            next.insert(i.session.clone(), i.status);
            let before = self.last.get(&i.session).copied();
            if !self.primed || before == Some(i.status) {
                continue;
            }
            if let Some(kind) = kind_of(before, i.status, i.changed_files) {
                let detail = (kind == NotifyKind::Waiting).then(|| i.waiting_for.clone()).flatten();
                out.push(NotifyEvent { session: i.session.clone(), project: i.project.clone(), title: i.title.clone(), kind, detail });
            }
        }
        self.last = next;
        self.primed = true;
        out
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    Deliver { event: NotifyEvent, coalesced: usize },
    Hold,
}

#[derive(Debug)]
pub struct NotifyPolicy {
    pub per_project: usize,
    pub window: Duration,
    sent: HashMap<String, Vec<Instant>>,
    held: HashMap<String, usize>,
}

impl Default for NotifyPolicy {
    fn default() -> Self {
        NotifyPolicy { per_project: PER_PROJECT, window: WINDOW, sent: HashMap::new(), held: HashMap::new() }
    }
}

impl NotifyPolicy {
    pub fn decide(&mut self, event: NotifyEvent, now: Instant) -> Decision {
        let window = self.window;
        let recent = self.sent.entry(event.project.clone()).or_default();
        recent.retain(|t| now.duration_since(*t) < window);
        if recent.len() >= self.per_project {
            *self.held.entry(event.project).or_default() += 1;
            return Decision::Hold;
        }
        recent.push(now);
        let coalesced = self.held.remove(&event.project).unwrap_or(0);
        Decision::Deliver { event, coalesced }
    }

    pub fn held(&self, project: &str) -> usize {
        self.held.get(project).copied().unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub id: String,
    pub thread: String,
    pub title: String,
    pub body: String,
    pub session: SessionRef,
}

impl Notification {
    pub fn ids(e: &NotifyEvent) -> (String, String) {
        (format!("session:{}/{}", e.session.machine, e.session.id), format!("project:{}", e.project))
    }
}

pub fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_owned();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

pub trait Notifier: Send + Sync {
    fn post(&self, n: &Notification);
}

#[derive(Default)]
pub struct RecordingNotifier {
    posted: Mutex<Vec<Notification>>,
}

impl RecordingNotifier {
    pub fn posted(&self) -> Vec<Notification> {
        self.posted.lock().clone()
    }
}

impl Notifier for RecordingNotifier {
    fn post(&self, n: &Notification) {
        self.posted.lock().push(n.clone());
    }
}

pub struct LogNotifier;

impl Notifier for LogNotifier {
    fn post(&self, n: &Notification) {
        eprintln!("orrery-win: notify (dev stub) [{}] {}: {}", n.thread, n.title, n.body.replace('\n', " / "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(id: &str, project: &str, status: Status) -> NotifyInput {
        NotifyInput { session: SessionRef::new("local", id), project: project.into(), title: id.into(), status, waiting_for: Some("Bash".into()), changed_files: 2 }
    }

    #[test]
    fn tracker_fires_on_transitions_after_priming() {
        let mut t = NotifyTracker::default();
        assert!(t.events(&[input("a", "p", Status::Waiting)]).is_empty());
        assert!(t.events(&[input("a", "p", Status::Waiting)]).is_empty());
        assert!(t.events(&[input("a", "p", Status::Working)]).is_empty());
        let e = t.events(&[input("a", "p", Status::Done)]);
        assert_eq!(e.iter().map(|e| e.kind).collect::<Vec<_>>(), [NotifyKind::Done]);
        let e = t.events(&[input("a", "p", Status::Waiting), input("b", "p", Status::Error)]);
        assert_eq!(e.len(), 2);
        assert_eq!((e[0].kind, e[0].detail.as_deref()), (NotifyKind::Waiting, Some("Bash")));
        assert_eq!((e[1].kind, e[1].detail.as_deref()), (NotifyKind::Error, None));
        let e = t.events(&[input("a", "p", Status::Waiting), input("b", "p", Status::Working)]);
        assert!(e.is_empty());
        assert_eq!(t.events(&[input("b", "p", Status::Error)])[0].kind, NotifyKind::Error);
    }

    #[test]
    fn policy_limits_per_project_and_coalesces() {
        let mut p = NotifyPolicy::default();
        let t0 = Instant::now();
        let ev = |id: &str, proj: &str| NotifyEvent { session: SessionRef::new("local", id), project: proj.into(), title: id.into(), kind: NotifyKind::Waiting, detail: None };
        for i in 0..PER_PROJECT {
            assert!(matches!(p.decide(ev(&i.to_string(), "p"), t0), Decision::Deliver { coalesced: 0, .. }));
        }
        assert_eq!(p.decide(ev("x", "p"), t0), Decision::Hold);
        assert_eq!(p.decide(ev("y", "p"), t0 + Duration::from_secs(1)), Decision::Hold);
        assert!(matches!(p.decide(ev("z", "q"), t0), Decision::Deliver { coalesced: 0, .. }));
        assert_eq!(p.held("p"), 2);
        assert!(matches!(p.decide(ev("w", "p"), t0 + WINDOW), Decision::Deliver { coalesced: 2, .. }));
        assert_eq!(p.held("p"), 0);
        let (id, thread) = Notification::ids(&ev("w", "p"));
        assert_eq!((id.as_str(), thread.as_str()), ("session:local/w", "project:p"));
        assert_eq!(clip("abcdef", 4), "abc…");
    }
}
