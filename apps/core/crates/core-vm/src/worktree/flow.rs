use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const BUSY_RETRIES: usize = 6;
pub const BUSY_WAIT_MS: u32 = 400;

pub fn join_setup(commands: &[String], windows: bool) -> String {
    let list: Vec<&str> = commands.iter().map(|c| crate::js::js_trim(c)).filter(|c| !c.is_empty()).collect();
    if list.is_empty() {
        return String::new();
    }
    if !windows {
        return list.join(" && ");
    }
    list.iter().rev().fold(String::new(), |rest, cmd| if rest.is_empty() { (*cmd).to_string() } else { format!("{cmd}; if ($?) {{ {rest} }}") })
}

pub fn dir_key(dir: &str) -> String {
    dir.trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase()
}

pub fn is_inside(child: &str, parent: &str) -> bool {
    let (c, p) = (dir_key(child), dir_key(parent));
    !p.is_empty() && (c == p || c.starts_with(&format!("{p}\\")))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PaneLike {
    pub key: String,
    pub cwd: Option<String>,
    pub live_cwd: Option<String>,
    pub path: Option<String>,
    pub root: Option<String>,
}

pub fn panes_inside(panes: &[PaneLike], dir: &str) -> Vec<String> {
    panes
        .iter()
        .filter(|p| [&p.cwd, &p.live_cwd, &p.path, &p.root].iter().any(|x| x.as_deref().is_some_and(|s| !s.is_empty() && is_inside(s, dir))))
        .map(|p| p.key.clone())
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub enum WtCleanup {
    Ok { path: String, cleanup: Option<Vec<String>> },
    Err { error: String, detail: Option<String> },
}

impl WtCleanup {
    pub fn from_value(v: &Value) -> WtCleanup {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        if v.get("ok") == Some(&Value::Bool(true)) {
            let cleanup = v.get("cleanup").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect());
            WtCleanup::Ok { path: s("path").unwrap_or_default(), cleanup }
        } else {
            WtCleanup::Err { error: s("error").unwrap_or_default(), detail: s("detail") }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemoveReply {
    pub t: String,
    pub code: Option<String>,
    pub detail: Option<String>,
    pub branch: Option<String>,
    pub branch_detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CleanupOutcome {
    Done {
        ok: bool,
        path: String,
        branch: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    Failed {
        ok: bool,
        error: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
        step: &'static str,
    },
}

pub trait CleanupDeps {
    fn check(&mut self, root: &str, branch: &str) -> WtCleanup;
    fn run(&mut self, root: &str, branch: &str) -> WtCleanup;
    fn panes(&mut self) -> Vec<PaneLike>;
    fn close_panes(&mut self, keys: &[String]);
    fn remove(&mut self, root: &str, path: &str) -> Option<RemoveReply>;
    fn wait(&mut self, ms: u32);
}

fn failed(error: &str, detail: Option<String>, step: &'static str) -> CleanupOutcome {
    CleanupOutcome::Failed { ok: false, error: error.to_string(), detail, step }
}

fn remove_code(code: &str) -> &'static str {
    match code {
        "dirty" => "dirty",
        "main" => "main",
        "busy" => "busy",
        "unknown" => "unknown",
        "notRepo" => "not-repo",
        "noGit" | "git" => "git",
        _ => "failed",
    }
}

pub fn cleanup_worktree(root: &str, branch: &str, deps: &mut dyn CleanupDeps) -> CleanupOutcome {
    let (path, cleanup) = match deps.check(root, branch) {
        WtCleanup::Err { error, detail } => return failed(&error, detail, "check"),
        WtCleanup::Ok { path, cleanup } => (path, cleanup),
    };
    if cleanup.as_ref().is_some_and(|c| !c.is_empty()) {
        if let WtCleanup::Err { error, detail } = deps.run(root, branch) {
            return failed(&error, detail, "cleanup");
        }
    }
    let panes = deps.panes();
    let keys = panes_inside(&panes, &path);
    if !keys.is_empty() {
        deps.close_panes(&keys);
    }
    let mut reply: Option<RemoveReply> = None;
    for _ in 0..=BUSY_RETRIES {
        reply = deps.remove(root, &path);
        let busy = reply.as_ref().is_some_and(|r| r.t == "wt.error" && r.code.as_deref() == Some("busy"));
        if !busy {
            break;
        }
        deps.wait(BUSY_WAIT_MS);
    }
    if let Some(r) = reply.as_ref().filter(|r| r.t == "wt.removed") {
        return CleanupOutcome::Done { ok: true, path, branch: r.branch.clone().unwrap_or_else(|| "none".into()), detail: r.branch_detail.clone() };
    }
    let code = match reply.as_ref() {
        Some(r) if r.t == "wt.error" => remove_code(r.code.as_deref().unwrap_or("")),
        _ => "failed",
    };
    failed(code, reply.and_then(|r| r.detail), "remove")
}
