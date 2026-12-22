use super::status::Status;
use core_vm::derive::recap::{BackgroundJob, JobState};

pub const JOBS_SHOWN: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct JobRow {
    pub id: String,
    pub name: String,
    pub state: JobState,
    pub tasks: u64,
    pub queued: u64,
    pub age_secs: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaneJobs {
    pub here: Vec<JobRow>,
    pub other: Vec<JobRow>,
}

impl PaneJobs {
    pub fn active(&self) -> usize {
        self.here.iter().chain(&self.other).filter(|j| j.state != JobState::Done).count()
    }

    pub fn show_chip(&self) -> bool {
        !self.here.is_empty() || self.active() > 0
    }
}

fn row(j: &BackgroundJob, now_ms: i64) -> JobRow {
    let since = j.state_since.as_deref().or(j.updated_at.as_deref());
    JobRow {
        id: j.id.clone(),
        name: j.name.clone().unwrap_or_else(|| j.id.clone()),
        state: j.state,
        tasks: j.tasks.unwrap_or(0),
        queued: j.queued.unwrap_or(0),
        age_secs: since.and_then(|s| s.parse::<jiff::Timestamp>().ok()).map(|t| ((now_ms - t.as_millisecond()) / 1000).max(0)),
    }
}

pub fn pane_jobs(jobs: &[BackgroundJob], session: Option<&str>, now_ms: i64) -> PaneJobs {
    let mut out = PaneJobs::default();
    for j in jobs {
        if session.is_some() && j.session_id.as_deref() == session {
            out.here.push(row(j, now_ms));
        } else if j.state != JobState::Done {
            out.other.push(row(j, now_ms));
        }
    }
    out
}

pub fn job_status(state: JobState) -> Status {
    match state {
        JobState::Working => Status::Working,
        JobState::Blocked => Status::Waiting,
        JobState::Done => Status::Done,
        _ => Status::Unknown,
    }
}

pub fn job_key(state: JobState) -> &'static str {
    match state {
        JobState::Working => "jobs.state.working",
        JobState::Blocked => "jobs.state.blocked",
        JobState::Done => "jobs.state.done",
        _ => "jobs.state.unknown",
    }
}

#[cfg(test)]
#[path = "agent_jobs_tests.rs"]
mod tests;
