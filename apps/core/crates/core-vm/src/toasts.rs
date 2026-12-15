use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

pub const MAX_VISIBLE: usize = 3;
pub const DEFAULT_TIMEOUT_MS: u64 = 6000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToastKind {
    Info,
    Warning,
    Undo,
    Break,
    PhoneFail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DismissReason {
    Timeout,
    Close,
    Esc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastAction {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastInput {
    #[serde(default)]
    pub id: Option<String>,
    pub kind: ToastKind,
    pub text: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub meta: Option<String>,
    #[serde(default)]
    pub art: Option<String>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub actions: Vec<ToastAction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Toast {
    pub id: String,
    pub input: ToastInput,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimerOp {
    Arm { id: String, ms: u64 },
    Clear { id: String },
}

#[derive(Debug, Default)]
pub struct ToastOut {
    pub ops: Vec<TimerOp>,
    pub dismissed: Option<(Toast, DismissReason)>,
}

#[derive(Debug, Default)]
pub struct ToastQueue {
    list: Vec<Toast>,
    held: BTreeSet<String>,
    armed: BTreeSet<String>,
    seq: u64,
}

impl ToastQueue {
    pub fn list(&self) -> &[Toast] {
        &self.list
    }

    pub fn visible(&self) -> &[Toast] {
        &self.list[self.list.len().saturating_sub(MAX_VISIBLE)..]
    }

    fn clear_timer(&mut self, id: &str, ops: &mut Vec<TimerOp>) {
        if self.armed.remove(id) {
            ops.push(TimerOp::Clear { id: id.to_string() });
        }
    }

    fn sync(&mut self, ops: &mut Vec<TimerOp>) {
        let shown: Vec<(String, u64)> = self.visible().iter().map(|t| (t.id.clone(), t.timeout_ms)).collect();
        let stale: Vec<String> = self.armed.iter().filter(|id| !shown.iter().any(|(s, _)| &s == id) || self.held.contains(*id)).cloned().collect();
        for id in stale {
            self.clear_timer(&id, ops);
        }
        for (id, ms) in shown {
            if ms == 0 || self.held.contains(&id) || self.armed.contains(&id) {
                continue;
            }
            self.armed.insert(id.clone());
            ops.push(TimerOp::Arm { id, ms });
        }
    }

    pub fn push(&mut self, input: ToastInput) -> (String, ToastOut) {
        let id = match input.id.clone() {
            Some(id) => id,
            None => {
                self.seq += 1;
                format!("toast-{}", self.seq)
            }
        };
        let toast = Toast { id: id.clone(), timeout_ms: input.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS), input };
        let mut out = ToastOut::default();
        self.clear_timer(&id, &mut out.ops);
        match self.list.iter().position(|t| t.id == id) {
            Some(at) => self.list[at] = toast,
            None => self.list.push(toast),
        }
        self.sync(&mut out.ops);
        (id, out)
    }

    fn take(&mut self, id: &str, ops: &mut Vec<TimerOp>) -> Option<Toast> {
        let at = self.list.iter().position(|t| t.id == id)?;
        self.clear_timer(id, ops);
        self.held.remove(id);
        let toast = self.list.remove(at);
        self.sync(ops);
        Some(toast)
    }

    pub fn dismiss(&mut self, id: &str, reason: DismissReason) -> ToastOut {
        let mut out = ToastOut::default();
        out.dismissed = self.take(id, &mut out.ops).map(|t| (t, reason));
        out
    }

    pub fn fire(&mut self, id: &str) -> ToastOut {
        self.armed.remove(id);
        self.dismiss(id, DismissReason::Timeout)
    }

    pub fn remove(&mut self, id: &str) -> ToastOut {
        let mut out = ToastOut::default();
        self.take(id, &mut out.ops);
        out
    }

    pub fn hold(&mut self, id: &str, on: bool) -> ToastOut {
        let mut out = ToastOut::default();
        if on {
            self.held.insert(id.to_string());
        } else {
            self.held.remove(id);
        }
        self.clear_timer(id, &mut out.ops);
        self.sync(&mut out.ops);
        out
    }

    pub fn dismiss_top(&mut self, reason: DismissReason) -> Option<ToastOut> {
        let top = self.visible().last()?.id.clone();
        Some(self.dismiss(&top, reason))
    }
}
