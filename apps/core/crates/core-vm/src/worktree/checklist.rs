use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const SCRIPT_OPTIONS_MAX: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckState {
    Idle,
    Running,
    Pass,
    Fail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckView {
    None,
    Idle,
    Running,
    Pass,
    Fail,
    Stale,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct ChecklistItem {
    pub id: String,
    pub text: String,
    pub done: bool,
    pub by: String,
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct ChecklistCheck {
    pub script: String,
    pub state: CheckState,
    pub at: f64,
    pub head: String,
}

impl Default for ChecklistCheck {
    fn default() -> Self {
        ChecklistCheck { script: String::new(), state: CheckState::Idle, at: 0.0, head: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MergeWarning {
    pub open: usize,
    pub texts: Vec<String>,
    pub failed: bool,
}

pub fn open_items(items: &[ChecklistItem]) -> Vec<ChecklistItem> {
    items.iter().filter(|i| !i.done).cloned().collect()
}

pub fn check_view(check: &ChecklistCheck, head: &str, live: bool) -> CheckView {
    if check.script.is_empty() {
        return CheckView::None;
    }
    match check.state {
        CheckState::Running => {
            if live { CheckView::Running } else { CheckView::Idle }
        }
        CheckState::Idle => CheckView::Idle,
        state => {
            if !head.is_empty() && !check.head.is_empty() && head != check.head {
                CheckView::Stale
            } else if state == CheckState::Pass {
                CheckView::Pass
            } else {
                CheckView::Fail
            }
        }
    }
}

pub fn merge_warning(items: &[ChecklistItem], view: CheckView) -> Option<MergeWarning> {
    let open = open_items(items);
    let failed = view == CheckView::Fail;
    if open.is_empty() && !failed {
        return None;
    }
    Some(MergeWarning { open: open.len(), texts: open.iter().take(3).map(|i| i.text.clone()).collect(), failed })
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct ScriptItem {
    pub name: String,
    pub run: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ScriptGroup {
    pub items: Vec<ScriptItem>,
}

pub fn script_options(groups: &[ScriptGroup]) -> Vec<ScriptItem> {
    groups.iter().flat_map(|g| g.items.iter()).take(SCRIPT_OPTIONS_MAX).cloned().collect()
}

pub fn default_script(options: &[ScriptItem]) -> String {
    options.iter().find(|o| o.name == "qa").map(|o| o.run.clone()).unwrap_or_default()
}

pub trait CheckRunDeps {
    fn head(&mut self) -> String;
    fn report(&mut self, state: CheckState, head: &str);
    fn launch(&mut self, script: &str) -> Result<String, String>;
    fn wait(&mut self, pane_key: &str) -> Option<i32>;
}

#[derive(Debug, Default)]
pub struct Checks {
    live: BTreeSet<String>,
    listeners: BTreeMap<String, Vec<u64>>,
    next_id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckRun {
    pub state: CheckState,
    pub notified: Vec<u64>,
}

impl Checks {
    pub fn new() -> Checks {
        Checks::default()
    }

    pub fn on_check_done(&mut self, dir: &str) -> u64 {
        self.next_id += 1;
        self.listeners.entry(dir.to_string()).or_default().push(self.next_id);
        self.next_id
    }

    pub fn off_check_done(&mut self, dir: &str, id: u64) {
        if let Some(l) = self.listeners.get_mut(dir) {
            l.retain(|x| *x != id);
        }
    }

    pub fn is_live(&self, dir: &str) -> bool {
        self.live.contains(dir)
    }

    pub fn try_begin(&mut self, dir: &str, script: &str) -> bool {
        if self.live.contains(dir) || crate::js::js_trim(script).is_empty() {
            return false;
        }
        self.live.insert(dir.to_string());
        true
    }

    pub fn finish(&mut self, dir: &str) -> Vec<u64> {
        self.live.remove(dir);
        self.listeners.get(dir).cloned().unwrap_or_default()
    }

    pub fn run_check(&mut self, dir: &str, script: &str, deps: &mut dyn CheckRunDeps) -> CheckRun {
        if !self.try_begin(dir, script) {
            return CheckRun { state: CheckState::Idle, notified: Vec::new() };
        }
        let state = Self::drive(script, deps);
        CheckRun { state, notified: self.finish(dir) }
    }

    fn drive(script: &str, deps: &mut dyn CheckRunDeps) -> CheckState {
        let head = deps.head();
        if head.is_empty() {
            return CheckState::Idle;
        }
        deps.report(CheckState::Running, &head);
        let res = deps.launch(script).ok().and_then(|pane| deps.wait(&pane));
        let state = match res {
            None => CheckState::Idle,
            Some(0) => CheckState::Pass,
            Some(_) => CheckState::Fail,
        };
        deps.report(state, &head);
        state
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PhoneRunError {
    Running,
    Script,
    Integration,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum PhoneRunResult {
    Started { ok: bool, started: bool },
    Refused { ok: bool, error: PhoneRunError },
}

fn refused(error: PhoneRunError) -> PhoneRunResult {
    PhoneRunResult::Refused { ok: false, error }
}

pub fn phone_start_decision(live: bool, integration: bool, script: Option<&str>) -> PhoneRunResult {
    if live {
        return refused(PhoneRunError::Running);
    }
    if !integration {
        return refused(PhoneRunError::Integration);
    }
    match script {
        None => refused(PhoneRunError::Unavailable),
        Some(s) if crate::js::js_trim(s).is_empty() => refused(PhoneRunError::Script),
        Some(_) => PhoneRunResult::Started { ok: true, started: true },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellStep {
    Pending,
    Done(Option<i32>),
}

#[derive(Debug, Clone, Default)]
pub struct ShellPane {
    pub state: String,
    pub last_code: Option<i32>,
}

pub fn shell_step(pane: Option<&ShellPane>) -> ShellStep {
    let Some(p) = pane else { return ShellStep::Done(None) };
    if let Some(code) = p.last_code {
        return ShellStep::Done(Some(code));
    }
    if matches!(p.state.as_str(), "exited" | "gone" | "error") { ShellStep::Done(None) } else { ShellStep::Pending }
}
