use super::model::NewSession;
use crate::vm::launch::LaunchAgent;
use crate::vm::launch_prefs::{MruEntry, recent_paths};
use core_vm::workspace::templates::{LaunchTemplate, NAME_MAX, ProjectDefaults, TEMPLATE_MAX, choose_for, clean_template, efforts, is_model_id, launch_options_of, permissions, remember_choice};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const SOON_SECS: i64 = 30 * 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountChoice { pub id: String, pub label: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Soon {
    pub provider: &'static str,
    pub minutes: i64,
    pub at: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    pub templates: Vec<LaunchTemplate>,
    pub defaults: ProjectDefaults,
    pub mru: Vec<MruEntry>,
    pub accounts: BTreeMap<String, Vec<AccountChoice>>,
    pub picks: BTreeMap<String, String>,
    pub full_at: [Option<i64>; 2],
    pub now: i64,
    pub resumes: Vec<super::resume::SessionTerm>,
    pub live_sessions: std::collections::BTreeSet<String>,
    pub repos: std::collections::BTreeSet<String>,
}

pub fn parse_accounts(v: &Value) -> (BTreeMap<String, Vec<AccountChoice>>, BTreeMap<String, String>) {
    let mut accounts = BTreeMap::new();
    let mut picks = BTreeMap::new();
    for provider in ["claude", "codex"] {
        let Some(g) = v.get(provider) else { continue };
        let list: Vec<AccountChoice> = g
            .get("list")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|r| r.get("loggedIn").and_then(Value::as_bool).unwrap_or(false))
            .filter_map(|r| {
                let id = r.get("id").and_then(Value::as_str).filter(|i| !i.is_empty())?;
                let label = r.get("email").and_then(Value::as_str).filter(|e| !e.is_empty()).unwrap_or(id);
                Some(AccountChoice { id: id.to_owned(), label: label.to_owned() })
            })
            .collect();
        accounts.insert(provider.to_owned(), list);
        if let Some(p) = g.get("pick").and_then(Value::as_str) {
            picks.insert(provider.to_owned(), p.to_owned());
        }
    }
    (accounts, picks)
}

impl NewSession {
    pub fn with_extras(mut self, extras: Extras) -> NewSession {
        self.extras = extras;
        self.apply_default();
        self.refresh_resumes();
        self
    }

    pub fn set_accounts(&mut self, accounts: BTreeMap<String, Vec<AccountChoice>>, picks: BTreeMap<String, String>) {
        self.extras.accounts = accounts;
        self.extras.picks = picks;
        if self.account.as_ref().is_some_and(|a| !self.accounts_here().iter().any(|c| &c.id == a)) {
            self.account = None;
        }
    }

    pub fn apply_default(&mut self) {
        let local = self.machine().is_some_and(|m| m.info.is_local());
        let path = self.project.clone().filter(|_| local);
        let choice = choose_for(path.as_deref(), &self.extras.defaults, &self.extras.templates, self.agent.id(), &|a| LaunchAgent::parse(a).is_some());
        if let Some(a) = LaunchAgent::parse(&choice.agent).filter(|a| *a != self.agent) {
            self.set_agent(a);
        }
        self.template = choice.template.map(|t| t.id);
    }

    fn local(&self) -> bool {
        self.machine().is_some_and(|m| m.info.is_local())
    }

    pub fn templates_here(&self) -> Vec<&LaunchTemplate> {
        if !self.local() {
            return Vec::new();
        }
        self.extras.templates.iter().filter(|t| t.agent == self.agent.id()).collect()
    }

    pub fn selected_template(&self) -> Option<&LaunchTemplate> {
        let id = self.template.as_deref().filter(|_| self.local())?;
        self.extras.templates.iter().find(|t| t.id == id && t.agent == self.agent.id())
    }

    pub fn set_template(&mut self, id: Option<&str>) {
        self.template = id.filter(|i| self.extras.templates.iter().any(|t| t.id == *i && t.agent == self.agent.id())).map(str::to_owned);
    }

    pub fn toggle_template(&mut self, id: &str) {
        let next = if self.template.as_deref() == Some(id) { None } else { Some(id) };
        self.set_template(next);
    }

    pub(super) fn drop_mismatched(&mut self) {
        if self.selected_template().is_none() {
            self.template = None;
        }
        self.account = None;
    }

    pub fn replace_templates(&mut self, list: Vec<LaunchTemplate>) {
        self.extras.templates = list;
        if self.selected_template().is_none() {
            self.template = None;
        }
    }

    pub fn accounts_here(&self) -> &[AccountChoice] {
        self.extras.accounts.get(self.agent.id()).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn show_accounts(&self) -> bool {
        self.machine().is_some_and(|m| m.info.is_local()) && self.accounts_here().len() > 1
    }

    pub fn account_now(&self) -> Option<&str> {
        self.account.as_deref().or_else(|| self.extras.picks.get(self.agent.id()).map(String::as_str)).filter(|a| self.accounts_here().iter().any(|c| c.id == *a))
    }

    pub fn set_account(&mut self, id: &str) {
        if self.accounts_here().iter().any(|c| c.id == id) {
            self.account = Some(id.to_owned());
        }
    }

    pub fn account_change(&self) -> Option<String> {
        let want = self.account.as_deref()?;
        let current = self.extras.picks.get(self.agent.id()).map(String::as_str);
        (self.show_accounts() && current != Some(want)).then(|| want.to_owned())
    }

    pub fn soon(&self) -> Option<Soon> {
        let (ix, provider) = match self.agent {
            LaunchAgent::Claude => (0, "claude"),
            LaunchAgent::Codex => (1, "codex"),
            LaunchAgent::Shell => return None,
        };
        let at = self.extras.full_at[ix].filter(|t| *t > self.extras.now && *t - self.extras.now <= SOON_SECS)?;
        Some(Soon { provider, minutes: ((at - self.extras.now + 30) / 60).max(1), at })
    }

    pub fn recent(&self) -> Vec<&super::model::LaunchProject> {
        let known: Vec<&str> = self.projects().iter().map(|p| p.path.as_str()).collect();
        recent_paths(&self.extras.mru, &self.machine_id, &known).iter().filter_map(|p| self.projects().iter().find(|x| &x.path == p)).collect()
    }

    pub fn remembered(&self, defaults: &ProjectDefaults) -> Option<ProjectDefaults> {
        let path = self.project.as_deref().filter(|_| self.remember && self.machine().is_some_and(|m| m.info.is_local()))?;
        let choice = core_vm::workspace::templates::Choice { agent: self.agent.id().to_owned(), template: self.selected_template().cloned() };
        Some(remember_choice(defaults, path, &choice))
    }

    pub fn launch_extras(&self) -> (core_vm::workspace::templates::LaunchOptions, Option<String>) {
        let t = self.selected_template();
        (launch_options_of(t).unwrap_or_default(), t.and_then(|t| t.prompt.clone()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateDraft {
    pub id: Option<String>,
    pub name: String,
    pub agent: LaunchAgent,
    pub model: String,
    pub permission: Option<String>,
    pub effort: Option<String>,
    pub prompt: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftError {
    Name,
    Model,
    Full,
}

impl DraftError {
    pub fn key(self) -> &'static str {
        match self {
            DraftError::Name => "tpl.err.name",
            DraftError::Model => "tpl.err.model",
            DraftError::Full => "tpl.err.full",
        }
    }
}

fn cycle(list: &[&'static str], cur: Option<&str>) -> Option<String> {
    match cur.and_then(|c| list.iter().position(|x| *x == c)) {
        None => list.first().map(|s| (*s).to_owned()),
        Some(i) if i + 1 < list.len() => Some(list[i + 1].to_owned()),
        Some(_) => None,
    }
}

impl TemplateDraft {
    pub fn blank(agent: LaunchAgent) -> TemplateDraft {
        TemplateDraft { id: None, name: String::new(), agent, model: String::new(), permission: None, effort: None, prompt: String::new() }
    }

    pub fn from_template(t: &LaunchTemplate) -> TemplateDraft {
        TemplateDraft {
            id: Some(t.id.clone()),
            name: t.name.clone(),
            agent: LaunchAgent::parse(&t.agent).unwrap_or(LaunchAgent::Claude),
            model: t.model.clone().unwrap_or_default(),
            permission: t.permission_mode.clone(),
            effort: t.effort.clone(),
            prompt: t.prompt.clone().unwrap_or_default(),
        }
    }

    pub fn permission_options(&self) -> &'static [&'static str] {
        permissions(self.agent.id())
    }

    pub fn effort_options(&self) -> &'static [&'static str] {
        efforts(self.agent.id())
    }

    pub fn cycle_permission(&mut self) {
        self.permission = cycle(self.permission_options(), self.permission.as_deref());
    }

    pub fn cycle_effort(&mut self) {
        self.effort = cycle(self.effort_options(), self.effort.as_deref());
    }

    pub fn toggle_agent(&mut self) {
        self.agent = if self.agent == LaunchAgent::Claude { LaunchAgent::Codex } else { LaunchAgent::Claude };
        self.permission = self.permission.take().filter(|p| permissions(self.agent.id()).contains(&p.as_str()));
        self.effort = self.effort.take().filter(|e| efforts(self.agent.id()).contains(&e.as_str()));
    }

    pub fn build(&self, id: &str) -> Result<LaunchTemplate, DraftError> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(DraftError::Name);
        }
        let model = self.model.trim();
        if !model.is_empty() && !(is_model_id(model) && crate::vm::launch::is_safe(model)) {
            return Err(DraftError::Model);
        }
        let raw = json!({
            "id": id,
            "name": name.chars().take(NAME_MAX).collect::<String>(),
            "agent": self.agent.id(),
            "model": model,
            "permissionMode": self.permission,
            "effort": self.effort,
            "prompt": crate::vm::launch_prefs::clean_text(&self.prompt),
        });
        clean_template(&raw).ok_or(DraftError::Name)
    }
}

pub fn next_id(list: &[LaunchTemplate], now_ms: i64) -> String {
    let mut n = now_ms.max(0);
    loop {
        let id = format!("tpl-{n}");
        if !list.iter().any(|t| t.id == id) {
            return id;
        }
        n += 1;
    }
}

pub fn save_template(list: &[LaunchTemplate], draft: &TemplateDraft, now_ms: i64) -> Result<(Vec<LaunchTemplate>, String), DraftError> {
    let id = draft.id.clone().filter(|i| list.iter().any(|t| &t.id == i)).unwrap_or_else(|| next_id(list, now_ms));
    let built = draft.build(&id)?;
    let mut out = list.to_vec();
    match out.iter().position(|t| t.id == id) {
        Some(i) => out[i] = built,
        None if out.len() >= TEMPLATE_MAX => return Err(DraftError::Full),
        None => out.push(built),
    }
    Ok((out, id))
}

pub fn remove_template(list: &[LaunchTemplate], id: &str) -> Vec<LaunchTemplate> {
    list.iter().filter(|t| t.id != id).cloned().collect()
}

#[cfg(test)]
mod tests;
