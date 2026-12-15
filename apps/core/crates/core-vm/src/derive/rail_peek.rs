use serde::{Deserialize, Serialize};

use super::rail::RailState;
use super::rail_live::AttnKind;
use crate::entities::parse_ms;
use crate::js::{collapse_space, js_space, js_trim};
use crate::text::{mask_secrets, mask_text};

pub const PEEK_DELAY_MS: u64 = 400;
pub const PEEK_GRACE_MS: u64 = 120;
pub const PEEK_QUESTION_MAX: usize = 120;
pub const PEEK_W: f64 = 288.0;
pub const PEEK_GAP: f64 = 6.0;
pub const PEEK_MARGIN: f64 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeekCloseReason {
    Leave,
    Dismiss,
    Scroll,
    Tab,
    Key,
    Gone,
    Resize,
    Press,
    Blur,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeekVia {
    Hover,
    Key,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeekEvent {
    Show { key: String, via: PeekVia },
    Hide(PeekCloseReason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TimerKind {
    Show,
    Hide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PeekTimer {
    kind: TimerKind,
    due_ms: u64,
}

#[derive(Clone, Debug)]
pub struct PeekCtl {
    delay: u64,
    grace: u64,
    timer: Option<PeekTimer>,
    open: Option<String>,
    via: Option<PeekVia>,
    pending: Option<String>,
}

impl Default for PeekCtl {
    fn default() -> Self {
        PeekCtl::new(PEEK_DELAY_MS, PEEK_GRACE_MS)
    }
}

impl PeekCtl {
    pub fn new(delay: u64, grace: u64) -> PeekCtl {
        PeekCtl { delay, grace, timer: None, open: None, via: None, pending: None }
    }

    fn hide(&mut self, reason: PeekCloseReason, out: &mut Vec<PeekEvent>) {
        self.timer = None;
        self.pending = None;
        if self.open.take().is_none() {
            return;
        }
        self.via = None;
        out.push(PeekEvent::Hide(reason));
    }

    fn show(&mut self, key: &str, via: PeekVia, out: &mut Vec<PeekEvent>) {
        self.open = Some(key.to_string());
        self.via = Some(via);
        self.pending = None;
        out.push(PeekEvent::Show { key: key.to_string(), via });
    }

    pub fn enter(&mut self, key: &str, now_ms: u64) -> Vec<PeekEvent> {
        let mut out = Vec::new();
        self.timer = None;
        if self.open.as_deref() == Some(key) {
            return out;
        }
        if self.open.is_some() {
            self.show(key, PeekVia::Hover, &mut out);
            return out;
        }
        self.pending = Some(key.to_string());
        self.timer = Some(PeekTimer { kind: TimerKind::Show, due_ms: now_ms + self.delay });
        out
    }

    pub fn leave(&mut self, now_ms: u64) {
        self.timer = None;
        if self.open.is_none() {
            self.pending = None;
            return;
        }
        self.timer = Some(PeekTimer { kind: TimerKind::Hide, due_ms: now_ms + self.grace });
    }

    pub fn over_card(&mut self) {
        if self.open.is_some() {
            self.timer = None;
        }
    }

    pub fn toggle(&mut self, key: &str) -> Vec<PeekEvent> {
        let mut out = Vec::new();
        if self.open.as_deref() == Some(key) {
            self.hide(PeekCloseReason::Key, &mut out);
            return out;
        }
        self.timer = None;
        self.show(key, PeekVia::Key, &mut out);
        out
    }

    pub fn close(&mut self, reason: PeekCloseReason) -> Vec<PeekEvent> {
        let mut out = Vec::new();
        self.hide(reason, &mut out);
        out
    }

    pub fn press(&mut self) -> Vec<PeekEvent> {
        self.close(PeekCloseReason::Press)
    }

    pub fn dispose(&mut self) {
        self.timer = None;
        self.pending = None;
        self.open = None;
        self.via = None;
    }

    pub fn tick(&mut self, now_ms: u64) -> Vec<PeekEvent> {
        let mut out = Vec::new();
        let Some(t) = self.timer.filter(|t| t.due_ms <= now_ms) else { return out };
        self.timer = None;
        match t.kind {
            TimerKind::Show => {
                if let Some(next) = self.pending.take() {
                    self.show(&next, PeekVia::Hover, &mut out);
                }
            }
            TimerKind::Hide => self.hide(PeekCloseReason::Leave, &mut out),
        }
        out
    }

    pub fn next_due(&self) -> Option<u64> {
        self.timer.map(|t| t.due_ms)
    }

    pub fn timer_count(&self) -> usize {
        usize::from(self.timer.is_some())
    }

    pub fn open_key(&self) -> Option<&str> {
        self.open.as_deref()
    }

    pub fn pending_key(&self) -> Option<&str> {
        self.pending.as_deref()
    }

    pub fn open_via(&self) -> Option<PeekVia> {
        self.via
    }
}

pub fn is_peek_key(key: &str, alt: bool, ctrl: bool, meta: bool, shift: bool) -> bool {
    key == "i" && !alt && !ctrl && !meta && !shift
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeekRect {
    pub top: f64,
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeekSize {
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeekSide {
    Right,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeekPlace {
    pub top: f64,
    pub left: f64,
    pub side: PeekSide,
}

pub fn place_peek(rect: PeekRect, size: PeekSize, vp: PeekSize) -> PeekPlace {
    let mut left = rect.right + PEEK_GAP;
    let mut side = PeekSide::Right;
    if left + size.w > vp.w - PEEK_MARGIN && rect.left - PEEK_GAP - size.w >= PEEK_MARGIN {
        left = rect.left - PEEK_GAP - size.w;
        side = PeekSide::Left;
    }
    let max_top = PEEK_MARGIN.max(vp.h - size.h - PEEK_MARGIN);
    PeekPlace { top: rect.top.max(PEEK_MARGIN).min(max_top), left, side }
}

pub fn short_cwd(cwd: Option<&str>) -> Option<String> {
    let flat = cwd.unwrap_or("").replace('\\', "/");
    let parts: Vec<&str> = flat.split('/').filter(|p| !p.is_empty()).collect();
    match parts.len() {
        0 => None,
        1 | 2 => Some(parts.join("/")),
        n => Some(format!("…/{}", parts[n - 2..].join("/"))),
    }
}

pub fn mask_question(text: Option<&str>, platform: &str) -> String {
    let Some(text) = text.filter(|t| !t.is_empty()) else { return String::new() };
    let flat = mask_secrets(&mask_text(js_trim(&collapse_space(text))), "", platform);
    let chars: Vec<char> = flat.chars().collect();
    if chars.len() <= PEEK_QUESTION_MAX {
        return flat;
    }
    let head: String = chars[..PEEK_QUESTION_MAX - 1].iter().collect();
    format!("{}…", head.trim_end_matches(js_space))
}

pub fn open_span_start<'a>(spans: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Option<f64> {
    let mut best: Option<f64> = None;
    for (start, end) in spans {
        if end.is_some_and(|e| !e.is_empty()) {
            continue;
        }
        let at = parse_ms(start);
        if at.is_finite() && best.is_none_or(|b| at > b) {
            best = Some(at);
        }
    }
    best
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowStatus {
    Working,
    Waiting,
    Idle,
    Error,
}

pub fn row_status_of(state: RailState) -> RowStatus {
    match state {
        RailState::Failed => RowStatus::Error,
        RailState::Asked => RowStatus::Waiting,
        RailState::Working | RailState::Subagents | RailState::Starting => RowStatus::Working,
        _ => RowStatus::Idle,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeekRowInput {
    pub title: String,
    pub kind: String,
    pub agent: bool,
    pub show_status: bool,
    pub state: RailState,
    pub attn: Option<AttnKind>,
    pub since: f64,
    pub tool: Option<String>,
    pub wait_text: Option<String>,
    pub cwd: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeekSources {
    pub open_span_start: Option<f64>,
    pub question: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeekContent {
    pub title: String,
    pub kind: String,
    pub agent: bool,
    pub show_status: bool,
    pub status: RowStatus,
    pub permission: bool,
    pub tool: Option<String>,
    pub tool_since: Option<f64>,
    pub question: Option<String>,
    pub since: Option<f64>,
    pub cwd: Option<String>,
    pub empty: bool,
}

pub fn peek_content(row: &PeekRowInput, src: &PeekSources, platform: &str) -> PeekContent {
    let since = (row.since > 0.0).then_some(row.since);
    let tool = row.tool.clone().filter(|t| row.agent && !t.is_empty());
    let asked = row.agent && row.state == RailState::Asked;
    let question = if asked {
        Some(mask_question(src.question.as_deref(), platform))
            .filter(|q| !q.is_empty())
            .or_else(|| Some(mask_question(row.wait_text.as_deref(), platform)).filter(|q| !q.is_empty()))
    } else {
        None
    };
    PeekContent {
        title: row.title.clone(),
        kind: row.kind.clone(),
        agent: row.agent,
        show_status: row.show_status,
        status: row_status_of(row.state),
        permission: row.attn == Some(AttnKind::Permission),
        tool_since: if tool.is_some() { src.open_span_start } else { None },
        empty: row.agent && tool.is_none() && question.is_none() && since.is_none(),
        tool,
        question,
        since,
        cwd: if row.agent { None } else { short_cwd(row.cwd.as_deref()) },
    }
}
