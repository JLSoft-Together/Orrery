use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::shortcuts::{key_combo, Bindings};

pub const TIP_USES: usize = 3;
pub const TIP_WINDOW_MS: f64 = 600_000.0;
pub const TIP_GAP_MS: f64 = 180_000.0;
pub const TIP_MAX_SHOWN: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TipAction {
    NewTab,
    Split,
    ClosePane,
    Tab,
    Attention,
    Focus,
}

pub const ACTIONS: [TipAction; 6] = [TipAction::NewTab, TipAction::Split, TipAction::ClosePane, TipAction::Tab, TipAction::Attention, TipAction::Focus];

impl TipAction {
    fn name(self) -> &'static str {
        match self {
            TipAction::NewTab => "newTab",
            TipAction::Split => "split",
            TipAction::ClosePane => "closePane",
            TipAction::Tab => "tab",
            TipAction::Attention => "attention",
            TipAction::Focus => "focus",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TipShown {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_tab: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_pane: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attention: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<f64>,
}

impl TipShown {
    pub fn get(&self, a: TipAction) -> Option<f64> {
        match a {
            TipAction::NewTab => self.new_tab,
            TipAction::Split => self.split,
            TipAction::ClosePane => self.close_pane,
            TipAction::Tab => self.tab,
            TipAction::Attention => self.attention,
            TipAction::Focus => self.focus,
        }
    }

    pub fn set(&mut self, a: TipAction, n: f64) {
        let slot = match a {
            TipAction::NewTab => &mut self.new_tab,
            TipAction::Split => &mut self.split,
            TipAction::ClosePane => &mut self.close_pane,
            TipAction::Tab => &mut self.tab,
            TipAction::Attention => &mut self.attention,
            TipAction::Focus => &mut self.focus,
        };
        *slot = Some(n);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TipState {
    pub off: bool,
    pub learned: Vec<TipAction>,
    pub shown: TipShown,
}

pub fn should_tip(state: &TipState, action: TipAction, uses: &[f64], now: f64, last_tip_at: f64) -> bool {
    if state.off || state.learned.contains(&action) || state.shown.get(action).unwrap_or(0.0) >= TIP_MAX_SHOWN {
        return false;
    }
    if now - last_tip_at < TIP_GAP_MS {
        return false;
    }
    uses.iter().filter(|at| now - **at <= TIP_WINDOW_MS).count() >= TIP_USES
}

pub fn parse_tip_state(raw: Option<&str>) -> TipState {
    let Ok(Value::Object(v)) = serde_json::from_str::<Value>(raw.unwrap_or("null")) else { return TipState::default() };
    let mut shown = TipShown::default();
    if let Some(Value::Object(map)) = v.get("shown") {
        for a in ACTIONS {
            if let Some(n) = map.get(a.name()).and_then(Value::as_f64).filter(|n| *n > 0.0) {
                shown.set(a, n.min(TIP_MAX_SHOWN));
            }
        }
    }
    let learned = match v.get("learned") {
        Some(Value::Array(list)) => ACTIONS.into_iter().filter(|a| list.iter().any(|x| x.as_str() == Some(a.name()))).collect(),
        _ => Vec::new(),
    };
    TipState { off: v.get("off") == Some(&Value::Bool(true)), learned, shown }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TipKeys {
    pub keys: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle: Option<String>,
}

pub fn tip_keys(action: TipAction, mac: bool, bindings: &Bindings) -> TipKeys {
    let k = |id: &str| {
        let keys = bindings.workspace_shortcuts(mac).into_iter().find(|s| s.id == id).map(|s| s.keys).unwrap_or_default();
        key_combo(&keys, mac)
    };
    let one = |id: &str| TipKeys { keys: k(id), cycle: None };
    match action {
        TipAction::NewTab => one("wsNew"),
        TipAction::Split => one(if mac { "wsSplitRight" } else { "wsSplit" }),
        TipAction::ClosePane => one("wsClose"),
        TipAction::Tab => TipKeys { keys: if mac { "⌘1…9" } else { "Ctrl+Alt+1…9" }.to_string(), cycle: Some(k("wsMru")) },
        TipAction::Attention => one("wsAttention"),
        TipAction::Focus => one("wsFocus"),
    }
}

#[derive(Debug, Clone)]
pub struct TipsStore {
    pub state: TipState,
    pub current: Option<TipAction>,
    uses: BTreeMap<TipAction, Vec<f64>>,
    last_tip_at: f64,
}

impl TipsStore {
    pub fn new(state: TipState) -> Self {
        TipsStore { state, current: None, uses: BTreeMap::new(), last_tip_at: f64::NEG_INFINITY }
    }

    pub fn mouse(&mut self, action: TipAction, now: f64) {
        let mut list: Vec<f64> = self.uses.get(&action).map(|l| l.iter().copied().filter(|at| now - at <= TIP_WINDOW_MS).collect()).unwrap_or_default();
        list.push(now);
        self.uses.insert(action, list.clone());
        if !should_tip(&self.state, action, &list, now, self.last_tip_at) {
            return;
        }
        self.current = Some(action);
        self.last_tip_at = now;
        self.uses.insert(action, Vec::new());
        let n = self.state.shown.get(action).unwrap_or(0.0) + 1.0;
        self.state.shown.set(action, n);
    }

    pub fn key(&mut self, action: TipAction) {
        if !self.state.learned.contains(&action) {
            self.state.learned.push(action);
        }
        if self.current == Some(action) {
            self.current = None;
        }
    }

    pub fn dismiss(&mut self) {
        self.current = None;
    }

    pub fn set_off(&mut self, off: bool) {
        self.state.off = off;
        if off {
            self.current = None;
        }
    }
}
