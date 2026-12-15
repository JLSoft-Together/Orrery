use crate::ui::i18n::{t, t_args};
use crate::vm::machines::SessionRef;
use crate::vm::model::VmModel;
use crate::vm::notify::{BODY_MAX, Decision, Notification, Notifier, NotifyEvent, NotifyInput, NotifyPolicy, NotifyTracker, clip};
use crate::vm::prefs_store;
use crate::vm::tree::{project_name, session_status, session_title};
use gpui::App;
use std::sync::Arc;
use std::time::Instant;

pub struct NotifyHub {
    tracker: NotifyTracker,
    policy: NotifyPolicy,
    notifier: Arc<dyn Notifier>,
}

pub fn inputs(vm: &VmModel) -> Vec<NotifyInput> {
    let machines = std::iter::once((&vm.local, &vm.state)).chain(vm.peers.iter().map(|p| (&p.info, &p.state)));
    machines
        .flat_map(|(m, s)| {
            s.terminals.iter().map(move |t| NotifyInput {
                session: SessionRef::new(&m.id, &t.id),
                project: t.cwd.as_deref().map(project_name).unwrap_or_default(),
                title: session_title(t),
                status: session_status(t),
                waiting_for: t.waiting_for.clone(),
                changed_files: t.diff.as_ref().map_or(0, |d| d.files),
            })
        })
        .collect()
}

pub fn render(e: &NotifyEvent, coalesced: usize, cx: &App) -> Notification {
    let (id, thread) = Notification::ids(e);
    let head = t(cx, e.kind.key()).to_string();
    let mut body = match &e.detail {
        Some(d) if !d.is_empty() => format!("{head}: {d}"),
        _ => head,
    };
    if coalesced > 0 {
        body.push('\n');
        body.push_str(&t_args(cx, "notify.more", &[("count", coalesced.to_string())]));
    }
    let project = if e.project.is_empty() { "~" } else { e.project.as_str() };
    Notification { id, thread, title: clip(&format!("{project}: {}", e.title), 120), body: clip(&body, BODY_MAX), session: e.session.clone() }
}

impl NotifyHub {
    pub fn new(notifier: Arc<dyn Notifier>) -> NotifyHub {
        NotifyHub { tracker: NotifyTracker::default(), policy: NotifyPolicy::default(), notifier }
    }

    pub fn observe(&mut self, vm: &VmModel, app_active: bool, cx: &App) -> Vec<Notification> {
        let events = self.tracker.events(&inputs(vm));
        let enabled = prefs_store::try_get(cx).is_none_or(|p| p.notifications);
        if events.is_empty() || !enabled || app_active {
            return Vec::new();
        }
        let now = Instant::now();
        let out: Vec<Notification> = events
            .into_iter()
            .filter_map(|e| match self.policy.decide(e, now) {
                Decision::Deliver { event, coalesced } => Some(render(&event, coalesced, cx)),
                Decision::Hold => None,
            })
            .collect();
        for n in &out {
            self.notifier.post(n);
        }
        out
    }
}
