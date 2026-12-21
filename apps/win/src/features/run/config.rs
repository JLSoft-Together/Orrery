use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::Reply;
use crate::vm::run_dto::{RunConfig, parse_run_configs};
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const MASK: &str = "********";

type FieldDef = (&'static str, &'static str);

const FLUTTER: &[FieldDef] = &[
    ("name", "run.cfg.f.name"),
    ("entrypoint", "run.cfg.f.entrypoint"),
    ("device", "run.cfg.f.device"),
    ("mode", "run.cfg.f.mode"),
    ("flavor", "run.cfg.f.flavor"),
    ("args", "run.cfg.f.args"),
    ("attachArgs", "run.cfg.f.attachArgs"),
];
const ANDROID: &[FieldDef] = &[("name", "run.cfg.f.name"), ("module", "run.cfg.f.module"), ("variant", "run.cfg.f.variant"), ("device", "run.cfg.f.device"), ("args", "run.cfg.f.args")];
const CUSTOM: &[FieldDef] = &[("name", "run.cfg.f.name"), ("command", "run.cfg.f.command")];

pub fn fields(kind: &str) -> &'static [FieldDef] {
    match kind {
        "flutter" => FLUTTER,
        "android" => ANDROID,
        _ => CUSTOM,
    }
}

pub fn field_value(c: &RunConfig, key: &str) -> String {
    let v = match key {
        "name" => &c.name,
        "entrypoint" => &c.entrypoint,
        "device" => &c.device,
        "mode" => &c.mode,
        "flavor" => &c.flavor,
        "args" => &c.args,
        "attachArgs" => &c.attach_args,
        "module" => &c.module,
        "variant" => &c.variant,
        "command" => &c.command,
        _ => return String::new(),
    };
    v.clone()
}

pub fn set_field(c: &mut RunConfig, key: &str, value: &str) -> bool {
    let v = value.trim().to_owned();
    let slot = match key {
        "name" if v.is_empty() => return false,
        "mode" if !matches!(v.as_str(), "debug" | "profile" | "release") => return false,
        "command" if v.is_empty() => return false,
        "name" => &mut c.name,
        "entrypoint" => &mut c.entrypoint,
        "device" => &mut c.device,
        "mode" => &mut c.mode,
        "flavor" => &mut c.flavor,
        "args" => &mut c.args,
        "attachArgs" => &mut c.attach_args,
        "module" => &mut c.module,
        "variant" => &mut c.variant,
        "command" => &mut c.command,
        _ => return false,
    };
    *slot = v;
    true
}

pub fn parse_pair(text: &str) -> Option<(String, String)> {
    let (k, v) = text.split_once('=')?;
    let k = k.trim();
    let valid = !k.is_empty() && !k.starts_with(|c: char| c.is_ascii_digit()) && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    valid.then(|| (k.to_owned(), v.to_owned()))
}

pub fn config_json(c: &RunConfig) -> Value {
    let mut v = json!({ "id": c.id, "name": c.name, "type": c.config_type, "cwd": c.cwd, "shared": c.shared, "env": c.env, "beforeLaunch": c.before_launch });
    let extra = match c.config_type.as_str() {
        "flutter" => json!({ "entrypoint": c.entrypoint, "device": c.device, "mode": c.mode, "flavor": c.flavor, "args": c.args, "attachArgs": c.attach_args }),
        "android" => json!({ "module": c.module, "variant": c.variant, "device": c.device, "args": c.args }),
        _ => json!({ "command": c.command }),
    };
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        o.extend(e.clone());
    }
    v
}

impl Drop for ConfigSheet {
    fn drop(&mut self) {
        self.revealed.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Field(&'static str),
    Env,
}

pub struct ConfigSheet {
    pub root: String,
    pub configs: Vec<RunConfig>,
    pub sel: usize,
    pub dirty: bool,
    editing: Option<Edit>,
    revealed: BTreeSet<String>,
    want: Option<String>,
}

impl ConfigSheet {
    pub fn new(root: String, select: Option<String>) -> ConfigSheet {
        ConfigSheet { root, configs: Vec::new(), sel: 0, dirty: false, editing: None, revealed: BTreeSet::new(), want: select }
    }

    pub fn current(&self) -> Option<&RunConfig> {
        self.configs.get(self.sel)
    }

    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    fn discard_step(&self, then: Step, cx: &App) -> Step {
        confirm(t(cx, "run.cfg.discardTitle"), t(cx, "run.cfg.discardBody"), t(cx, "run.cfg.discard"), t(cx, "set.cancel"), then)
    }

    fn masked(&self, key: &str, value: &str) -> String {
        if value.is_empty() || self.revealed.contains(key) { value.to_owned() } else { MASK.to_owned() }
    }

    fn apply(&mut self, field: &str, cx: &App) -> Step {
        let sel = self.sel;
        let Some(edit) = self.editing else { return Step::Nothing };
        let Some(cfg) = self.configs.get_mut(sel) else { return Step::Nothing };
        let ok = match edit {
            Edit::Field(key) => set_field(cfg, key, field),
            Edit::Env => parse_pair(field).map(|(k, v)| cfg.env.insert(k, v)).is_some(),
        };
        if !ok {
            return Step::Note(t(cx, "run.cfg.invalid"));
        }
        self.dirty = true;
        self.editing = None;
        Step::Seq(vec![Step::Field(String::new()), Step::Note(t(cx, "run.cfg.applied"))])
    }
}

impl SheetModel for ConfigSheet {
    fn id(&self) -> &'static str {
        "runconfig"
    }
    fn icon(&self) -> Icon {
        Icon::Gear
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.cfg.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:run-configs", vec![json!(self.root)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.configs = parse_run_configs(v);
        if let Some(w) = self.want.take()
            && let Some(i) = self.configs.iter().position(|c| c.id == w)
        {
            self.sel = i;
        }
        self.sel = self.sel.min(self.configs.len().saturating_sub(1));
        self.dirty = false;
        self.editing = None;
        false
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.cfg.field"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, if self.dirty { "run.cfg.dirty" } else { "run.cfg.hint" }))
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let Some(c) = self.current() else { return Vec::new() };
        vec![
            (t(cx, "run.cfg.type"), SharedString::from(c.config_type.clone())),
            (t(cx, "run.cfg.shared"), t(cx, if c.shared { "run.cfg.yes" } else { "run.cfg.no" })),
            (t(cx, "run.cfg.envCount"), SharedString::from(c.env.len().to_string())),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        for (i, c) in self.configs.iter().enumerate() {
            let group = Some(format!("{} ({})", c.name, c.config_type));
            if i != self.sel {
                rows.push(SheetRow {
                    id: format!("cfg:{i}"),
                    title: c.name.clone(),
                    detail: Some(c.config_type.clone()),
                    group,
                    actions: vec![SheetAct::new("pick", t(cx, "run.cfg.pick"), ButtonKind::Ghost)],
                    ..Default::default()
                });
                continue;
            }
            for (key, label) in fields(&c.config_type) {
                let value = field_value(c, key);
                rows.push(SheetRow {
                    id: format!("f:{key}"),
                    title: t(cx, label).to_string(),
                    detail: Some(if value.is_empty() { "-".to_owned() } else { value }),
                    group: group.clone(),
                    actions: vec![SheetAct::new("edit", t(cx, "run.cfg.edit"), ButtonKind::Ghost).icon(Icon::Edit)],
                    ..Default::default()
                });
            }
            for (k, v) in &c.env {
                let shown = self.revealed.contains(k);
                let toggle = if shown { SheetAct::new("hide", t(cx, "run.cfg.hide"), ButtonKind::Ghost) } else { SheetAct::new("reveal", t(cx, "run.cfg.reveal"), ButtonKind::Ghost) };
                rows.push(SheetRow {
                    id: format!("env:{k}"),
                    title: k.clone(),
                    detail: Some(self.masked(k, v)),
                    group: Some(t(cx, "run.cfg.env").to_string()),
                    actions: vec![
                        toggle,
                        SheetAct::new("edit", t(cx, "run.cfg.setEnv"), ButtonKind::Ghost).icon(Icon::Edit),
                        SheetAct::new("envDel", t(cx, "run.cfg.removeEnv"), ButtonKind::Ghost).icon(Icon::Trash),
                    ],
                    ..Default::default()
                });
            }
        }
        rows
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let has = self.current().is_some();
        vec![
            SheetAct::new("reload", t(cx, "run.cfg.reload"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("delete", t(cx, "run.cfg.delete"), ButtonKind::Danger).icon(Icon::Trash).enabled(has),
            SheetAct::new("addEnv", t(cx, "run.cfg.addEnv"), ButtonKind::Secondary).enabled(has && parse_pair(field).is_some()),
            SheetAct::new("apply", t(cx, "run.cfg.apply"), ButtonKind::Secondary).enabled(self.editing.is_some_and(|e| e != Edit::Env) && !field.trim().is_empty()),
            SheetAct::new("save", t(cx, "run.cfg.save"), ButtonKind::Primary).icon(Icon::Check).enabled(self.dirty),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], field: &str, cx: &App) -> Step {
        if act != "pick" {
            self.want = None;
        }
        let env_key = row.and_then(|r| r.strip_prefix("env:")).map(str::to_owned);
        let field_key = row.and_then(|r| r.strip_prefix("f:"));
        match act {
            "reload" if self.dirty => self.discard_step(Step::Reload, cx),
            "reload" => Step::Reload,
            "pick" => {
                let i: usize = row.and_then(|r| r.strip_prefix("cfg:")).and_then(|i| i.parse().ok()).unwrap_or(0);
                if self.dirty && i != self.sel {
                    self.want = self.configs.get(i).map(|c| c.id.clone());
                    return self.discard_step(Step::Call { channel: "ccm:run-configs", args: vec![json!(self.root)] }, cx);
                }
                self.sel = i;
                self.editing = None;
                self.revealed.clear();
                Step::Nothing
            }
            "edit" => {
                if let Some(k) = env_key {
                    self.editing = Some(Edit::Env);
                    return Step::Field(format!("{k}="));
                }
                let Some(cfg) = self.current() else { return Step::Nothing };
                let Some(key) = fields(&cfg.config_type).iter().map(|f| f.0).find(|k| Some(*k) == field_key) else { return Step::Nothing };
                let current = field_value(cfg, key);
                self.editing = Some(Edit::Field(key));
                Step::Field(current)
            }
            "reveal" => {
                self.revealed.clear();
                self.revealed.extend(env_key);
                Step::Nothing
            }
            "hide" => {
                if let Some(k) = env_key {
                    self.revealed.remove(&k);
                }
                Step::Nothing
            }
            "envDel" => {
                let (sel, key) = (self.sel, env_key.unwrap_or_default());
                if let Some(c) = self.configs.get_mut(sel) {
                    self.dirty |= c.env.remove(&key).is_some();
                }
                Step::Nothing
            }
            "addEnv" => {
                self.editing = Some(Edit::Env);
                self.apply(field, cx)
            }
            "apply" => self.apply(field, cx),
            "save" => match self.current() {
                Some(c) => Step::Call { channel: "ccm:run-config-save", args: vec![json!(self.root), config_json(c)] },
                None => Step::Nothing,
            },
            "delete" => match self.current() {
                Some(c) => confirm(
                    t_args(cx, "run.cfg.deleteTitle", &[("name", c.name.clone())]),
                    t(cx, "run.cfg.deleteBody"),
                    t(cx, "run.cfg.delete"),
                    t(cx, "set.cancel"),
                    Step::Call { channel: "ccm:run-config-delete", args: vec![json!(self.root), json!(c.id)] },
                ),
                None => Step::Nothing,
            },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        match act {
            "pick" if v.is_array() => {
                self.parse(v);
                Step::Nothing
            }
            "save" if v.is_object() => {
                if let Some(c) = parse_run_configs(&json!([v])).into_iter().next()
                    && let Some(slot) = self.configs.get_mut(self.sel)
                {
                    *slot = c;
                }
                self.dirty = false;
                Step::Note(t(cx, "run.cfg.saved"))
            }
            "save" => Step::Note(t(cx, "run.cfg.saveFailed")),
            "delete" if *v == Value::Bool(true) => Step::Reload,
            "delete" => Step::Note(t(cx, "run.cfg.deleteFailed")),
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.cfg.emptyTitle"), t(cx, "run.cfg.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flutter() -> RunConfig {
        parse_run_configs(&json!([{ "id": "c1", "name": "main", "type": "flutter", "cwd": "/p", "mode": "debug", "env": { "API_KEY": "s3cret" } }])).remove(0)
    }

    #[test]
    fn fields_follow_the_config_type_and_validate() {
        assert_eq!(fields("android").len(), 5);
        assert_eq!(fields("custom").iter().map(|f| f.0).collect::<Vec<_>>(), ["name", "command"]);
        let mut c = flutter();
        assert!(set_field(&mut c, "flavor", " prod "));
        assert_eq!(field_value(&c, "flavor"), "prod");
        assert!(!set_field(&mut c, "mode", "fast") && !set_field(&mut c, "name", "  ") && !set_field(&mut c, "nope", "x"));
        assert_eq!((c.mode.as_str(), c.name.as_str()), ("debug", "main"));
    }

    #[test]
    fn env_pairs_need_a_valid_key() {
        assert_eq!(parse_pair("A_B=1=2"), Some(("A_B".into(), "1=2".into())));
        assert_eq!(parse_pair("K="), Some(("K".into(), String::new())));
        assert!(parse_pair("1A=x").is_none() && parse_pair("=x").is_none() && parse_pair("a b=x").is_none() && parse_pair("novalue").is_none());
    }

    #[test]
    fn save_payload_is_typed_and_keeps_env() {
        let j = config_json(&flutter());
        assert_eq!((j["type"].as_str(), j["env"]["API_KEY"].as_str(), j["mode"].as_str()), (Some("flutter"), Some("s3cret"), Some("debug")));
        assert!(j.get("command").is_none() && j.get("module").is_none());
        let a = parse_run_configs(&json!([{ "id": "a", "type": "android", "module": ":app" }])).remove(0);
        assert_eq!(config_json(&a)["module"], ":app");
    }
}
