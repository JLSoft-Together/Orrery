use std::collections::BTreeSet;

use super::persist::LastWorkspace;
use super::store::LastProject;

pub const RESTORE_MODE_KEY: &str = "ccm.workspace.restoreMode";
pub const LOGIN_HINT_KEY: &str = "ccm.workspace.loginHintOff";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RestoreMode {
    #[default]
    Ask,
    Auto,
    Off,
}

impl RestoreMode {
    pub const ALL: [RestoreMode; 3] = [RestoreMode::Ask, RestoreMode::Auto, RestoreMode::Off];

    pub fn parse(v: &str) -> Option<RestoreMode> {
        match v {
            "ask" => Some(RestoreMode::Ask),
            "auto" => Some(RestoreMode::Auto),
            "off" => Some(RestoreMode::Off),
            _ => None,
        }
    }

    pub fn read(stored: Option<&str>) -> RestoreMode {
        stored.and_then(RestoreMode::parse).unwrap_or_default()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            RestoreMode::Ask => "ask",
            RestoreMode::Auto => "auto",
            RestoreMode::Off => "off",
        }
    }
}

pub fn read_flag(stored: Option<&str>) -> bool {
    stored == Some("1")
}

pub fn flag_text(on: bool) -> &'static str {
    if on {
        "1"
    } else {
        "0"
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunInfo {
    pub first: bool,
    pub unclean: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartupPlan {
    pub auto_restore: bool,
    pub capture_interrupted: bool,
    pub unclean_flag: bool,
}

pub fn startup_plan(run: RunInfo, mode: RestoreMode, has_last: bool, no_panes: bool) -> Option<StartupPlan> {
    if !run.first {
        return None;
    }
    let auto = mode == RestoreMode::Auto && has_last && no_panes;
    Some(StartupPlan { auto_restore: auto, capture_interrupted: run.unclean && !auto, unclean_flag: !auto && run.unclean })
}

pub fn show_picker(mode: RestoreMode, has_last: bool) -> bool {
    has_last && mode != RestoreMode::Off
}

pub fn unique_dirs(dirs: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for d in dirs {
        if !out.contains(d) {
            out.push(d.clone());
        }
    }
    out
}

pub fn gone_dirs(dirs: &[String], exists: Option<&[Option<bool>]>) -> BTreeSet<String> {
    let list = unique_dirs(dirs);
    let Some(exists) = exists.filter(|_| !list.is_empty()) else { return BTreeSet::new() };
    list.into_iter().enumerate().filter(|(i, _)| exists.get(*i) == Some(&Some(false))).map(|(_, d)| d).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastSummary {
    pub tabs: usize,
    pub panes: usize,
    pub agents: usize,
}

pub fn last_summary(snap: &LastWorkspace) -> LastSummary {
    LastSummary { tabs: snap.tabs.len(), panes: snap.panes.len(), agents: snap.panes.iter().filter(|p| p.resume.as_deref().is_some_and(|r| !r.is_empty())).count() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickAction {
    Run(usize),
    LayoutOnly,
}

#[derive(Clone, Debug)]
pub struct RestorePicker {
    projects: Vec<LastProject>,
    picked: BTreeSet<String>,
}

impl RestorePicker {
    pub fn new(projects: Vec<LastProject>, unclean: bool) -> RestorePicker {
        let mut p = RestorePicker { projects, picked: BTreeSet::new() };
        p.set_unclean(unclean);
        p
    }

    pub fn set_unclean(&mut self, on: bool) {
        if on {
            self.picked = self.projects.iter().map(|p| p.key.clone()).collect();
        }
    }

    pub fn pickable(&self) -> bool {
        self.projects.len() > 1
    }

    pub fn is_picked(&self, key: &str) -> bool {
        self.picked.contains(key)
    }

    pub fn all_picked(&self) -> bool {
        self.projects.iter().all(|p| self.picked.contains(&p.key))
    }

    pub fn toggle(&mut self, key: &str) {
        if !self.picked.remove(key) {
            self.picked.insert(key.to_string());
        }
    }

    pub fn toggle_all(&mut self) {
        if self.all_picked() {
            self.picked.clear();
        } else {
            self.picked = self.projects.iter().map(|p| p.key.clone()).collect();
        }
    }

    pub fn run_count(&self) -> usize {
        self.projects.iter().filter(|p| self.picked.contains(&p.key)).map(|p| p.sessions).sum()
    }

    pub fn action(&self) -> PickAction {
        match self.run_count() {
            0 => PickAction::LayoutOnly,
            n => PickAction::Run(n),
        }
    }

    pub fn result(&self) -> Option<BTreeSet<String>> {
        self.pickable().then(|| self.picked.clone())
    }
}

pub fn project_name(p: &LastProject) -> Option<String> {
    let cwd = p.cwd.as_deref().filter(|c| !c.is_empty())?;
    Some(cwd.split(['/', '\\']).rfind(|s| !s.is_empty()).unwrap_or(cwd).to_string())
}

pub fn login_hint_visible(hint_off: bool, supported: bool, enabled: Option<bool>) -> bool {
    !hint_off && supported && enabled == Some(false)
}
