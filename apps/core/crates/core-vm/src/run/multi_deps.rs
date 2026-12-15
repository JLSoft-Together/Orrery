use super::multi::{BuildInfo, BuildResult, CaptureResult, Step};
use super::ui::EnvIssue;

#[derive(Debug, Clone, Default)]
pub struct BuildOutcome {
    pub ok: bool,
    pub failure: Option<EnvIssue>,
}

#[derive(Debug, Clone, Default)]
pub struct ManifestActivity {
    pub activity: String,
    pub launcher: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub pkg: String,
    pub activity: String,
}

pub fn to_step(ok: bool, error: Option<&str>) -> Step {
    if ok {
        Ok(())
    } else {
        Err(error.unwrap_or("other").to_string())
    }
}

pub fn issue_text(i: Option<&EnvIssue>) -> String {
    match i {
        Some(i) => match i.detail.as_deref() {
            Some(d) if i.code == "install" && !d.is_empty() => format!("install-{d}"),
            _ => i.code.clone(),
        },
        None => "build".to_string(),
    }
}

pub fn launcher_activity(activities: &[ManifestActivity]) -> Option<String> {
    activities.iter().find(|a| a.launcher).map(|a| a.activity.clone())
}

pub fn assemble_info(apk: Result<(String, String), String>, manifest: Option<&[ManifestActivity]>) -> Result<BuildInfo, String> {
    let (apk, app_id) = apk?;
    Ok(BuildInfo { apk, app_id, activity: manifest.and_then(launcher_activity) })
}

pub fn resolve_build(outcome: &BuildOutcome, found: impl FnOnce() -> Result<BuildInfo, String>) -> BuildResult {
    let install_only = !outcome.ok && outcome.failure.as_ref().is_some_and(|f| f.code == "install" && f.detail.as_deref() != Some("apk-missing"));
    if !outcome.ok && !install_only {
        return BuildResult::Fail { error: issue_text(outcome.failure.as_ref()), built: None };
    }
    match found() {
        Err(error) => BuildResult::Fail { error, built: None },
        Ok(info) if outcome.ok => BuildResult::Ok(info),
        Ok(info) => BuildResult::Fail { error: issue_text(outcome.failure.as_ref()), built: Some(info) },
    }
}

pub fn open_spec(build: &BuildInfo) -> Result<LaunchSpec, String> {
    match build.activity.as_deref() {
        Some(a) if !a.is_empty() => Ok(LaunchSpec { pkg: build.app_id.clone(), activity: a.to_string() }),
        _ => Err("no-launcher".to_string()),
    }
}

pub fn capture_result(shot: Result<(String, u32, u32), String>) -> CaptureResult {
    match shot {
        Ok((png, width, height)) => CaptureResult::Ok { png, width, height },
        Err(e) => CaptureResult::Fail(e),
    }
}
