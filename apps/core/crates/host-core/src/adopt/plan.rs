use serde_json::{json, Value};

pub const WAIT_MAX_MS: i64 = 30 * 60_000;
pub const EXIT_MAX_MS: i64 = 10_000;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub terminal_id: String,
    pub session_id: Option<String>,
    pub preset: Option<&'static str>,
    pub status: String,
    pub since: Option<String>,
    pub pid: Option<u32>,
    pub cwd: Option<String>,
    pub title: String,
    pub ended: bool,
    pub in_pane: bool,
    pub fresh: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Idle,
    Busy,
    Asking,
    Gone,
}

impl Plan {
    pub fn as_str(self) -> &'static str {
        match self {
            Plan::Idle => "idle",
            Plan::Busy => "busy",
            Plan::Asking => "asking",
            Plan::Gone => "gone",
        }
    }
}

pub fn preset_of(provider: Option<&str>) -> Option<&'static str> {
    match provider {
        Some("claude") => Some("claude"),
        Some("codex") => Some("codex"),
        _ => None,
    }
}

pub fn terminal_preset(t: &core_store::model::TerminalSession) -> Option<&'static str> {
    let has = |s: &Option<String>| s.as_deref().is_some_and(|v| !v.is_empty());
    preset_of(t.provider.map(|p| p.as_str())).or_else(|| {
        if has(&t.codex_session_id) {
            Some("codex")
        } else if has(&t.claude_session_id) {
            Some("claude")
        } else {
            None
        }
    })
}

pub fn plan_of(f: Option<&Facts>) -> Result<Plan, &'static str> {
    let Some(f) = f else { return Err("notFound") };
    if f.in_pane {
        return Err("inPane");
    }
    if f.preset.is_none() {
        return Err("provider");
    }
    if f.session_id.as_deref().is_none_or(str::is_empty) {
        return Err("noSession");
    }
    if f.cwd.as_deref().is_none_or(|c| c.trim().is_empty()) {
        return Err("noCwd");
    }
    if f.ended || f.status == "stale" {
        return Ok(Plan::Gone);
    }
    if f.pid.is_none_or(|p| p == 0) {
        return Err("noPid");
    }
    Ok(match f.status.as_str() {
        "idle" => Plan::Idle,
        "waiting" => Plan::Asking,
        _ => Plan::Busy,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Waiting,
    Asking,
    Stopping,
    Open,
    Failed(&'static str),
    Canceled,
}

impl Stage {
    pub fn as_str(self) -> &'static str {
        match self {
            Stage::Waiting => "waiting",
            Stage::Asking => "asking",
            Stage::Stopping => "stopping",
            Stage::Open => "open",
            Stage::Failed(_) => "failed",
            Stage::Canceled => "canceled",
        }
    }

    pub fn is_final(self) -> bool {
        matches!(self, Stage::Open | Stage::Failed(_) | Stage::Canceled)
    }

    pub fn reason(self) -> Option<&'static str> {
        match self {
            Stage::Failed(r) => Some(r),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Desktop,
    Telegram,
    Phone,
}

impl Origin {
    pub fn as_str(self) -> &'static str {
        match self {
            Origin::Desktop => "desktop",
            Origin::Telegram => "telegram",
            Origin::Phone => "phone",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    pub id: String,
    pub terminal_id: String,
    pub session_id: String,
    pub preset: &'static str,
    pub cwd: String,
    pub title: String,
    pub pid: u32,
    pub start_ms: Option<i64>,
    pub began: i64,
    pub stop_at: Option<i64>,
    pub stage: Stage,
    pub origin: Origin,
    pub fresh: bool,
}

impl Flow {
    pub fn event(&self) -> Value {
        let mut v = json!({
            "kind": "flow",
            "flow": self.id,
            "terminalId": self.terminal_id,
            "sessionId": self.session_id,
            "preset": self.preset,
            "cwd": self.cwd,
            "title": self.title,
            "stage": self.stage.as_str(),
            "origin": self.origin.as_str(),
            "fresh": self.fresh,
        });
        if let Some(r) = self.stage.reason() {
            v["reason"] = json!(r);
        }
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Stay,
    Become(Stage),
    Stop,
}

pub fn step(flow: &Flow, now: i64, facts: Option<&Facts>, alive: bool) -> Next {
    match flow.stage {
        s if s.is_final() => Next::Stay,
        Stage::Stopping => {
            if !alive {
                Next::Become(Stage::Open)
            } else if now - flow.stop_at.unwrap_or(now) > EXIT_MAX_MS {
                Next::Become(Stage::Failed("stuck"))
            } else {
                Next::Stay
            }
        }
        _ => {
            let Some(f) = facts.filter(|f| alive && !f.ended && f.status != "stale") else { return Next::Become(Stage::Open) };
            if f.pid.is_some_and(|p| p != flow.pid) {
                return Next::Become(Stage::Failed("pid"));
            }
            if f.session_id.as_deref().is_some_and(|s| s != flow.session_id) {
                return Next::Become(Stage::Failed("session"));
            }
            if f.in_pane {
                return Next::Become(Stage::Failed("inPane"));
            }
            if now - flow.began > WAIT_MAX_MS {
                return Next::Become(Stage::Failed("timeout"));
            }
            match f.status.as_str() {
                "idle" => Next::Stop,
                "waiting" if flow.stage != Stage::Asking => Next::Become(Stage::Asking),
                "waiting" => Next::Stay,
                _ if flow.stage != Stage::Waiting => Next::Become(Stage::Waiting),
                _ => Next::Stay,
            }
        }
    }
}

pub fn first_stage(plan: Plan) -> Stage {
    match plan {
        Plan::Asking => Stage::Asking,
        Plan::Gone => Stage::Open,
        Plan::Idle | Plan::Busy => Stage::Waiting,
    }
}

pub fn confirm_check(plan: Plan, facts: &Facts, stamp: Option<&str>) -> Result<(), &'static str> {
    match (plan, stamp) {
        (Plan::Idle, Some(s)) if facts.since.as_deref() != Some(s) => Err("newTurn"),
        _ => Ok(()),
    }
}

pub fn plan_reply(plan: Plan, f: &Facts) -> Value {
    json!({
        "ok": true,
        "plan": plan.as_str(),
        "terminalId": f.terminal_id,
        "sessionId": f.session_id,
        "preset": f.preset,
        "cwd": f.cwd,
        "title": f.title,
        "stamp": f.since,
        "fresh": f.fresh,
    })
}

pub fn fail(code: &str) -> Value {
    json!({ "ok": false, "error": code })
}

pub fn in_pane(pid: u32, parents: &[(u32, u32)], panes: &[u32]) -> bool {
    let mut cur = pid;
    for _ in 0..8 {
        if cur == 0 {
            return false;
        }
        if panes.contains(&cur) {
            return true;
        }
        match parents.iter().find(|(p, _)| *p == cur) {
            Some((_, pp)) if *pp != cur => cur = *pp,
            _ => return false,
        }
    }
    false
}

pub fn is_ancestor(pid: u32, of: u32, parents: &[(u32, u32)]) -> bool {
    let mut cur = of;
    for _ in 0..32 {
        if cur == pid {
            return true;
        }
        match parents.iter().find(|(p, _)| *p == cur) {
            Some((_, pp)) if *pp != cur && *pp != 0 => cur = *pp,
            _ => return false,
        }
    }
    false
}

pub fn agent_name_ok(preset: &str, exe: &str) -> bool {
    let lower = exe.to_ascii_lowercase();
    let stem = lower.rsplit(['/', '\\']).next().unwrap_or(&lower);
    let stem = stem.strip_suffix(".exe").unwrap_or(stem);
    match preset {
        "claude" => matches!(stem, "claude" | "node" | "bun"),
        "codex" => matches!(stem, "codex" | "node"),
        _ => false,
    }
}
