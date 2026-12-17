use serde::{ser::SerializeMap, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use super::clean::is_preset;
use crate::entities::dir_key;
use crate::js::{cut_utf16, js_trim};

pub const TEMPLATES_KEY: &str = "ccm.launchTemplates";
pub const DEFAULTS_KEY: &str = "ccm.projectDefaults";
pub const TEMPLATE_MAX: usize = 12;
pub const PROMPT_MAX: usize = 2000;
pub const NAME_MAX: usize = 30;
pub const DEFAULTS_MAX: usize = 50;

const CLAUDE_PERMS: [&str; 5] = ["plan", "acceptEdits", "auto", "manual", "dontAsk"];
const CODEX_PERMS: [&str; 2] = ["read-only", "workspace-write"];
const CLAUDE_EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchTemplate {
    pub id: String,
    pub name: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct LaunchOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDefault {
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectDefaults(pub Vec<(String, ProjectDefault)>);

impl Serialize for ProjectDefaults {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in &self.0 {
            m.serialize_entry(k, v)?;
        }
        m.end()
    }
}

impl<'de> Deserialize<'de> for ProjectDefaults {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let map = Map::<String, Value>::deserialize(d)?;
        Ok(ProjectDefaults(map.into_iter().filter_map(|(k, v)| serde_json::from_value(v).ok().map(|d| (k, d))).collect()))
    }
}

impl ProjectDefaults {
    fn get(&self, key: &str) -> Option<&ProjectDefault> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub agent: String,
    pub template: Option<LaunchTemplate>,
}

pub fn permissions(agent: &str) -> &'static [&'static str] {
    if agent == "claude" { &CLAUDE_PERMS } else { &CODEX_PERMS }
}

pub fn efforts(agent: &str) -> &'static [&'static str] {
    if agent == "claude" { &CLAUDE_EFFORTS } else { &[] }
}

pub fn is_template_agent(v: &str) -> bool {
    v == "claude" || v == "codex"
}

pub fn is_model_id(v: &str) -> bool {
    let b = v.as_bytes();
    !b.is_empty() && b.len() <= 64 && b[0].is_ascii_alphanumeric() && b.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b':' | b'-'))
}

pub fn clean_template(raw: &Value) -> Option<LaunchTemplate> {
    let r = raw.as_object()?;
    let agent = r.get("agent").and_then(Value::as_str).filter(|a| is_template_agent(a))?;
    let id = r.get("id").and_then(Value::as_str).filter(|i| !i.is_empty())?;
    let name = cut_utf16(js_trim(r.get("name")?.as_str()?), NAME_MAX);
    if name.is_empty() {
        return None;
    }
    let s = |k: &str| r.get(k).and_then(Value::as_str);
    Some(LaunchTemplate {
        id: id.to_string(),
        name: name.to_string(),
        agent: agent.to_string(),
        model: s("model").filter(|m| is_model_id(m)).map(String::from),
        permission_mode: s("permissionMode").filter(|p| permissions(agent).contains(p)).map(String::from),
        effort: s("effort").filter(|e| efforts(agent).contains(e)).map(String::from),
        prompt: s("prompt").filter(|p| !js_trim(p).is_empty()).map(|p| cut_utf16(p, PROMPT_MAX).to_string()),
    })
}

pub fn clean_templates(raw: &Value) -> Vec<LaunchTemplate> {
    let mut out: Vec<LaunchTemplate> = Vec::new();
    for item in raw.as_array().map(Vec::as_slice).unwrap_or_default() {
        let Some(t) = clean_template(item) else { continue };
        if out.iter().any(|x| x.id == t.id) {
            continue;
        }
        out.push(t);
        if out.len() >= TEMPLATE_MAX {
            break;
        }
    }
    out
}

pub fn clean_defaults(raw: &Value) -> ProjectDefaults {
    let mut out = Vec::new();
    for (dir, v) in raw.as_object().into_iter().flatten() {
        let Some(agent) = v.get("agent").and_then(Value::as_str).filter(|a| is_preset(a)) else { continue };
        let template = v.get("template").and_then(Value::as_str).filter(|t| !t.is_empty()).map(String::from);
        out.push((dir.clone(), ProjectDefault { agent: agent.to_string(), template }));
    }
    ProjectDefaults(out)
}

pub fn launch_options_of(t: Option<&LaunchTemplate>) -> Option<LaunchOptions> {
    let t = t?;
    let o = LaunchOptions { model: t.model.clone(), permission: t.permission_mode.clone(), effort: t.effort.clone() };
    (o != LaunchOptions::default()).then_some(o)
}

pub fn template_args_preview(t: &LaunchTemplate) -> String {
    let codex = t.agent == "codex";
    let mut parts: Vec<String> = vec![t.agent.clone()];
    if let Some(m) = &t.model {
        parts.push(if codex { format!("-m {m}") } else { format!("--model {m}") });
    }
    if let Some(p) = &t.permission_mode {
        parts.push(if codex { format!("-s {p}") } else { format!("--permission-mode {p}") });
    }
    if let Some(e) = &t.effort {
        parts.push(format!("--effort {e}"));
    }
    parts.join(" ")
}

pub fn choose_for(dir: Option<&str>, defaults: &ProjectDefaults, templates: &[LaunchTemplate], fallback: &str, enabled: &dyn Fn(&str) -> bool) -> Choice {
    let d = dir.filter(|d| !d.is_empty()).and_then(|d| defaults.get(&dir_key(d)));
    match d {
        Some(d) if enabled(&d.agent) => {
            let template = d.template.as_deref().and_then(|id| templates.iter().find(|t| t.id == id && t.agent == d.agent)).cloned();
            Choice { agent: d.agent.clone(), template }
        }
        _ => Choice { agent: fallback.to_string(), template: None },
    }
}

pub fn remember_choice(defaults: &ProjectDefaults, dir: &str, choice: &Choice) -> ProjectDefaults {
    let key = dir_key(dir);
    let mut kept: Vec<(String, ProjectDefault)> = defaults.0.iter().filter(|(k, _)| *k != key).cloned().collect();
    if kept.len() >= DEFAULTS_MAX {
        kept.drain(..kept.len() - (DEFAULTS_MAX - 1));
    }
    kept.push((key, ProjectDefault { agent: choice.agent.clone(), template: choice.template.as_ref().map(|t| t.id.clone()) }));
    ProjectDefaults(kept)
}
