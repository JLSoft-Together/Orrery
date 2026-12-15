use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DeepSeekStatus {
    pub installed: bool,
    pub needs_download: bool,
    pub version: Option<String>,
    pub logged_in: Option<bool>,
    pub telemetry: Option<bool>,
    pub install_route: Option<String>,
    pub origin: Option<String>,
    pub sync: SyncState,
    pub synced_at: Option<i64>,
    pub busy: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SyncState {
    #[default]
    Never,
    Current,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DeepSeekBlocker {
    Install,
    Download,
    Login,
}

pub fn deepseek_blocker(s: Option<&DeepSeekStatus>) -> Option<DeepSeekBlocker> {
    let s = s?;
    if s.needs_download {
        return Some(DeepSeekBlocker::Download);
    }
    if !s.installed {
        return Some(DeepSeekBlocker::Install);
    }
    (s.logged_in == Some(false)).then_some(DeepSeekBlocker::Login)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SetupStepId {
    Install,
    Login,
    Sync,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SetupStepState {
    Done,
    Next,
    Todo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SetupStep {
    pub id: SetupStepId,
    pub state: SetupStepState,
}

pub fn setup_steps(s: Option<&DeepSeekStatus>) -> Vec<SetupStep> {
    let installed = s.is_some_and(|s| s.installed);
    let done = [installed, installed && s.is_some_and(|s| s.logged_in == Some(true)), s.is_some_and(|s| s.sync == SyncState::Current)];
    let mut next_given = false;
    [SetupStepId::Install, SetupStepId::Login, SetupStepId::Sync]
        .into_iter()
        .zip(done)
        .map(|(id, is_done)| {
            if is_done {
                return SetupStep { id, state: SetupStepState::Done };
            }
            let state = if next_given { SetupStepState::Todo } else { SetupStepState::Next };
            next_given = true;
            SetupStep { id, state }
        })
        .collect()
}

pub fn auto_sync_after_login(s: Option<&DeepSeekStatus>) -> bool {
    s.is_some_and(|s| s.installed && s.logged_in == Some(true) && s.sync == SyncState::Never)
}

pub fn launch_blocker(preset: &str, s: Option<&DeepSeekStatus>) -> Option<DeepSeekBlocker> {
    if preset != "deepseek" {
        return None;
    }
    deepseek_blocker(s)
}
