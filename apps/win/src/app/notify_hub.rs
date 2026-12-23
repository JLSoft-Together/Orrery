use crate::ui::i18n::{t, t_args};
use crate::vm::machines::{QuestionKind, Questions, SessionRef};
use crate::vm::model::VmModel;
use crate::vm::notify::{BODY_MAX, Decision, Notification, Notifier, NotifyEvent, NotifyInput, NotifyKind, NotifyPolicy, NotifyTracker, clip, is_permission};
use crate::vm::prefs_store;
use crate::vm::tree::{project_name, session_status, session_title};
use gpui::App;
use std::sync::Arc;
use std::time::Instant;

pub struct NotifyHub {
    tracker: NotifyTracker,
    policy: NotifyPolicy,
    notifier: Arc<dyn Notifier>,
    seq: u64,
    external: std::collections::HashSet<String>,
}

pub fn with_adopt(mut n: Notification, adopt_label: &str) -> Notification {
    if n.security || n.session.machine != crate::vm::machines::LOCAL_ID {
        return n;
    }
    let open = if n.open_label.trim().is_empty() { "Open".to_owned() } else { n.open_label.clone() };
    n.actions = vec![(open, crate::os::session_url(&n.session.machine, &n.session.id)), (adopt_label.to_owned(), crate::os::adopt_url(&n.session.machine, &n.session.id))];
    n
}

fn asks_permission(q: &Questions, id: &str, waiting_for: Option<&str>) -> bool {
    is_permission(waiting_for) || q.get(id).is_some_and(|q| q.kind == QuestionKind::Permission)
}

pub fn inputs(vm: &VmModel) -> Vec<NotifyInput> {
    let machines = std::iter::once((&vm.local, &vm.state, &vm.questions)).chain(vm.peers.iter().map(|p| (&p.info, &p.state, &p.questions)));
    machines
        .flat_map(|(m, s, q)| {
            let local = m.id == vm.local.id;
            s.terminals.iter().filter(move |t| !(local && vm.is_snoozed(&t.id))).map(move |t| NotifyInput {
                session: SessionRef::new(&m.id, &t.id),
                project: t.cwd.as_deref().map(project_name).unwrap_or_default(),
                title: session_title(t),
                status: session_status(t),
                waiting_for: t.waiting_for.clone(),
                changed_files: t.diff.as_ref().map_or(0, |d| d.files),
                permission: asks_permission(q, &t.id, t.waiting_for.as_deref()),
            })
        })
        .collect()
}

pub fn render(e: &NotifyEvent, coalesced: usize, seq: u64, cx: &App) -> Notification {
    let (id, thread) = Notification::ids(e, seq);
    let head = t(cx, e.kind.key()).to_string();
    let mut body = match &e.detail {
        Some(d) if !d.is_empty() => format!("{head}: {}", crate::vm::share::name(cx, d)),
        _ => head,
    };
    if coalesced > 0 {
        body.push('\n');
        body.push_str(&t_args(cx, "notify.more", &[("count", coalesced.to_string())]));
    }
    let project = if e.project.is_empty() { "~".to_owned() } else { crate::vm::share::name(cx, &e.project) };
    Notification {
        id,
        thread,
        title: clip(&format!("{project}: {}", crate::vm::share::name(cx, &e.title)), 120),
        body: clip(&body, BODY_MAX),
        session: e.session.clone(),
        security: e.kind == NotifyKind::Security,
        open_label: t(cx, "notify.open").to_string(),
        actions: Vec::new(),
        reply: None,
    }
}

impl NotifyHub {
    pub fn set_external(&mut self, ids: std::collections::HashSet<String>) {
        self.external = ids;
    }

    pub fn new(notifier: Arc<dyn Notifier>) -> NotifyHub {
        NotifyHub { tracker: NotifyTracker::default(), policy: NotifyPolicy::default(), notifier, seq: 0, external: Default::default() }
    }

    pub fn observe(&mut self, vm: &VmModel, app_active: bool, cx: &App) -> Vec<Notification> {
        let events = self.tracker.events(&inputs(vm));
        let prefs = prefs_store::try_get(cx);
        let enabled = prefs.is_none_or(|p| p.notifications);
        if events.is_empty() || !enabled || app_active {
            return Vec::new();
        }
        let events: Vec<NotifyEvent> = events.into_iter().filter(|e| prefs.is_none_or(|p| e.kind.allowed(p))).collect();
        let now = Instant::now();
        let out: Vec<Notification> = events
            .into_iter()
            .filter_map(|e| match self.policy.decide(e, now) {
                Decision::Deliver { event, coalesced } => {
                    self.seq += 1;
                    let n = render(&event, coalesced, self.seq, cx);
                    Some(if self.external.contains(&n.session.id) { with_adopt(n, &t(cx, "adopt.open")) } else { n })
                }
                Decision::Hold => None,
            })
            .collect();
        for n in &out {
            self.notifier.post(n);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(machine: &str, security: bool) -> Notification {
        Notification { id: "n".into(), thread: "p".into(), title: "app".into(), body: "waiting".into(), session: SessionRef::new(machine, "t1"), security, open_label: "Open".into(), actions: Vec::new(), reply: None }
    }

    #[test]
    fn an_external_waiting_toast_offers_open_and_open_in_orrery() {
        let n = with_adopt(note("local", false), "Open in Orrery");
        assert_eq!(n.actions, vec![("Open".to_owned(), "orrery://session/local/t1".to_owned()), ("Open in Orrery".to_owned(), "orrery://adopt/local/t1".to_owned())]);
        assert!(crate::os::toast_xml(&n).contains("arguments=\"orrery://adopt/local/t1\""));
        assert!(with_adopt(note("peer", false), "x").actions.is_empty());
        assert!(with_adopt(note("local", true), "x").actions.is_empty());
    }
}
