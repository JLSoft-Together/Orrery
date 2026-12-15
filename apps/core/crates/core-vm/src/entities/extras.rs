use core_store::diagnostics::Diagnostics;
use core_store::event::NotifyTestResult;
use core_store::extra::{BackgroundJob, Dict, JobState, NotifySettings, PlanLimits, ResponseStats, ToastState};
use core_store::MonitorSnapshot;

#[derive(Debug, Clone, Default)]
pub struct Extras {
    pub jobs: Vec<BackgroundJob>,
    pub limits: Option<PlanLimits>,
    pub codex_limits: Option<PlanLimits>,
    pub response: Option<ResponseStats>,
    pub model_names: Dict<String>,
    pub status_line_command: Option<String>,
    pub diagnostics: Option<Box<Diagnostics>>,
    pub day_started_at: Option<String>,
    pub notify: Option<NotifySettings>,
    pub toast_test: Option<NotifyTestResult>,
}

impl Extras {
    pub fn hydrate(&mut self, snapshot: &MonitorSnapshot) {
        self.jobs = snapshot.jobs.clone().unwrap_or_default();
        self.limits = snapshot.limits.clone();
        self.codex_limits = snapshot.codex_limits.clone();
        self.response = snapshot.response.clone();
        self.model_names = snapshot.model_names.clone().unwrap_or_default();
        self.status_line_command = snapshot.status_line_command.clone();
        self.day_started_at = snapshot.day_started_at.clone();
        self.notify = snapshot.notify.clone();
    }

    pub fn toast(&self) -> Option<ToastState> {
        self.notify.as_ref().map(|n| n.toast)
    }

    pub fn toast_covers(&self, kind: &str) -> bool {
        self.notify.as_ref().is_some_and(|n| n.toast == ToastState::On && n.kinds.get(kind).copied().unwrap_or(false))
    }

    pub fn blocked_jobs(&self) -> Vec<&BackgroundJob> {
        let mut out: Vec<&BackgroundJob> = self.jobs.iter().filter(|j| j.state == JobState::Blocked).collect();
        out.sort_by(|a, b| a.state_since.as_deref().unwrap_or("").encode_utf16().cmp(b.state_since.as_deref().unwrap_or("").encode_utf16()));
        out
    }

    pub fn active_jobs(&self) -> Vec<&BackgroundJob> {
        self.jobs.iter().filter(|j| j.state != JobState::Done).collect()
    }
}
