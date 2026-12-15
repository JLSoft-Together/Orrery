use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::entities::parse_ms;
use crate::js_re::Re;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CiState {
    Pending,
    Success,
    Failure,
    Neutral,
    None,
}

impl CiState {
    pub fn parse(s: &str) -> CiState {
        match s {
            "pending" => CiState::Pending,
            "success" => CiState::Success,
            "failure" => CiState::Failure,
            "neutral" => CiState::Neutral,
            _ => CiState::None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            CiState::Pending => "pending",
            CiState::Success => "success",
            CiState::Failure => "failure",
            CiState::Neutral => "neutral",
            CiState::None => "none",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CiIcon {
    Spin,
    Check,
    X,
    Minus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CiTone {
    Wait,
    Ok,
    Bad,
    Idle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiLook {
    pub icon: CiIcon,
    pub tone: CiTone,
    pub text: String,
    pub cls: String,
}

pub fn ci_look(state: &str) -> CiLook {
    let st = CiState::parse(state);
    let (icon, tone, cls) = match st {
        CiState::Pending => (CiIcon::Spin, CiTone::Wait, "text-warning"),
        CiState::Success => (CiIcon::Check, CiTone::Ok, "text-success"),
        CiState::Failure => (CiIcon::X, CiTone::Bad, "text-st-error"),
        CiState::Neutral => (CiIcon::Minus, CiTone::Idle, "text-ink-muted"),
        CiState::None => (CiIcon::Minus, CiTone::Idle, "text-ink-faint"),
    };
    CiLook { icon, tone, text: format!("v111pr.ciState.{}", st.word()), cls: cls.into() }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunLook {
    #[serde(flatten)]
    pub look: CiLook,
    pub run_text: String,
}

pub fn run_look(state: &str) -> RunLook {
    RunLook { look: ci_look(state), run_text: format!("v111pr.runState.{state}") }
}

pub fn elapsed_ms(started_at: Option<&str>, completed_at: Option<&str>, now_ms: f64) -> Option<f64> {
    let s = started_at.filter(|s| !s.is_empty())?;
    let from = parse_ms(s);
    if !from.is_finite() {
        return None;
    }
    let to = match completed_at.filter(|s| !s.is_empty()) {
        Some(c) => parse_ms(c),
        None => now_ms,
    };
    if !to.is_finite() {
        return None;
    }
    Some((to - from).max(0.0))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElapsedParts {
    pub key: char,
    pub n: i64,
    pub h: i64,
    pub m: i64,
    pub s: i64,
}

pub fn elapsed_parts(ms: f64) -> ElapsedParts {
    let total = (ms / 1000.0).floor() as i64;
    let h = total.div_euclid(3600);
    let m = total.rem_euclid(3600).div_euclid(60);
    let s = total.rem_euclid(60);
    ElapsedParts { key: if h > 0 { 'h' } else if m > 0 { 'm' } else { 's' }, n: total, h, m, s }
}

pub fn permission_label(raw: Option<&str>) -> String {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else {
        return String::new();
    };
    let re = Re::new(r"^([\w-]+)\s*=\s*(\w+)$", "");
    raw.split(',')
        .map(|part| {
            let p = crate::js::js_trim(part);
            match re.exec(p) {
                Some(c) => format!("{} ({})", c[1].clone().unwrap_or_default(), c[2].clone().unwrap_or_default()),
                None => p.to_string(),
            }
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GhPr {
    pub number: i64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    pub state: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub head: String,
    #[serde(default)]
    pub head_sha: String,
    #[serde(default)]
    pub base: String,
    #[serde(default)]
    pub mergeable: Option<bool>,
    #[serde(default)]
    pub mergeable_state: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhFail {
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NeedsPush {
    Branch,
    Ahead,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PanelState {
    Hidden,
    Scope {
        permission: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    NoPr {
        can_create: bool,
        needs_push: Option<NeedsPush>,
    },
    Pr {
        pr: GhPr,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrLookup {
    Loading,
    None,
    Found(GhPr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelInput {
    pub fail: Option<GhFail>,
    pub pr: PrLookup,
    pub branch: Option<String>,
    pub base: Option<String>,
    pub upstream: Option<String>,
    pub ahead: i64,
}

fn filled(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|x| !x.is_empty())
}

pub fn panel_state(i: &PanelInput) -> PanelState {
    if let Some(f) = &i.fail {
        return if f.error == "gh.scope" { PanelState::Scope { permission: f.permission.clone() } } else { PanelState::Hidden };
    }
    let Some(branch) = filled(&i.branch) else {
        return PanelState::Hidden;
    };
    match &i.pr {
        PrLookup::Found(pr) => return PanelState::Pr { pr: pr.clone() },
        PrLookup::Loading => return PanelState::Hidden,
        PrLookup::None => {}
    }
    if filled(&i.base) == Some(branch) {
        return PanelState::Hidden;
    }
    let needs_push = if filled(&i.upstream).is_none() {
        Some(NeedsPush::Branch)
    } else if i.ahead > 0 {
        Some(NeedsPush::Ahead)
    } else {
        None
    };
    PanelState::NoPr { can_create: true, needs_push }
}

pub fn can_merge(pr: &GhPr) -> bool {
    pr.state == "open" && !pr.draft && pr.mergeable != Some(false)
}

pub const MERGE_METHODS: [&str; 3] = ["merge", "squash", "rebase"];
pub const METHOD_KEY: &str = "ccm.gh.mergeMethod";
pub const METHODS_MAX: usize = 100;

pub fn is_merge_method(v: &Value) -> bool {
    v.as_str().is_some_and(|s| MERGE_METHODS.contains(&s))
}

fn read_map(stored: Option<&str>) -> Map<String, Value> {
    match stored.filter(|s| !s.is_empty()).map(serde_json::from_str::<Value>) {
        Some(Ok(Value::Object(m))) => m,
        _ => Map::new(),
    }
}

pub fn read_method(stored: Option<&str>, root: &str) -> String {
    match read_map(stored).get(root) {
        Some(v) if is_merge_method(v) => v.as_str().unwrap_or("merge").to_string(),
        _ => "merge".to_string(),
    }
}

pub fn write_method(stored: Option<&str>, root: &str, method: &str) -> String {
    let mut next = read_map(stored);
    next.insert(root.to_string(), Value::String(method.to_string()));
    let extra = next.len().saturating_sub(METHODS_MAX);
    let keys: Vec<String> = next.keys().take(extra).cloned().collect();
    for k in keys {
        next.shift_remove(&k);
    }
    Value::Object(next).to_string()
}

pub const KNOWN_ERROR_CODES: [&str; 21] = [
    "denied",
    "invalid",
    "cancelled",
    "network",
    "timeout",
    "no-remote",
    "no-keychain",
    "gh.notGithub",
    "gh.noAccount",
    "gh.noAccess",
    "gh.auth",
    "gh.scope",
    "gh.rateLimit",
    "gh.notFound",
    "gh.notMergeable",
    "gh.conflict",
    "gh.invalid",
    "gh.watchMax",
    "gh.http",
    "gh.logGone",
    "gh.forkHead",
];

pub fn error_key(code: Option<&str>) -> String {
    match code {
        Some(c) if KNOWN_ERROR_CODES.contains(&c) => format!("v111pr.error.{c}"),
        _ => "v111pr.error.unknown".into(),
    }
}

pub const CHIP_HOLD_MS: i64 = 10 * 60_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiEntry {
    pub state: String,
    pub at: i64,
    #[serde(default)]
    pub branch: String,
}

pub fn chip_state(entry: Option<&CiEntry>, now_ms: i64) -> Option<CiState> {
    let e = entry?;
    match e.state.as_str() {
        "pending" => Some(CiState::Pending),
        "failure" => Some(CiState::Failure),
        "success" if now_ms - e.at < CHIP_HOLD_MS => Some(CiState::Success),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastKind {
    Ok,
    Bad,
    Idle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastParts {
    pub title: String,
    pub body: String,
    pub kind: ToastKind,
}

pub fn toast_parts(state: &str, failed: usize, timed_out: bool) -> Option<ToastParts> {
    let t = |title: &str, body: &str, kind| Some(ToastParts { title: title.into(), body: body.into(), kind });
    if timed_out {
        return t("v111pr.toast.timeoutTitle", "v111pr.toast.body", ToastKind::Idle);
    }
    match state {
        "success" => t("v111pr.toast.successTitle", "v111pr.toast.body", ToastKind::Ok),
        "failure" => t("v111pr.toast.failureTitle", if failed > 0 { "v111pr.toast.bodyFailed" } else { "v111pr.toast.body" }, ToastKind::Bad),
        "neutral" => t("v111pr.toast.neutralTitle", "v111pr.toast.body", ToastKind::Idle),
        _ => None,
    }
}
