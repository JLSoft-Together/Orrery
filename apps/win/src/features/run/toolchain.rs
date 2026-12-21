use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{Reply, bool_of, list_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub flutter_sdk: Option<String>,
    pub android_sdk: Option<String>,
    pub jdk: Option<String>,
    pub projects: Vec<(String, String)>,
    pub layout_auto: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    pub name: String,
    pub status: String,
    pub summary: String,
    pub messages: Vec<(String, String)>,
}

pub fn parse_settings(v: &Value) -> Settings {
    Settings {
        flutter_sdk: str_of(v, "flutterSdk").map(str::to_owned),
        android_sdk: str_of(v, "androidSdk").map(str::to_owned),
        jdk: str_of(v, "jdk").map(str::to_owned),
        projects: v.get("flutterSdkProjects").and_then(Value::as_object).map(|m| m.iter().filter_map(|(k, s)| Some((k.clone(), s.as_str()?.to_owned()))).collect()).unwrap_or_default(),
        layout_auto: bool_of(v, "layoutAutoCompile"),
    }
}

pub fn parse_checks(v: &Value) -> Vec<Check> {
    list_of(v, "checks")
        .iter()
        .map(|c| Check {
            name: str_of(c, "name").unwrap_or("").to_owned(),
            status: str_of(c, "status").unwrap_or("warning").to_owned(),
            summary: str_of(c, "summary").unwrap_or("").to_owned(),
            messages: list_of(c, "messages").iter().map(|m| (str_of(m, "status").unwrap_or("ok").to_owned(), str_of(m, "text").unwrap_or("").to_owned())).collect(),
        })
        .collect()
}

pub fn check_status(s: &str) -> Status {
    match s {
        "ok" => Status::Done,
        "error" => Status::Error,
        _ => Status::Waiting,
    }
}

fn check_key(s: &str) -> &'static str {
    match s {
        "ok" => "run.tc.ok",
        "error" => "run.tc.error",
        _ => "run.tc.warning",
    }
}

pub fn is_abs(p: &str) -> bool {
    p.starts_with('/') || p.starts_with("\\\\") || p.as_bytes().get(1) == Some(&b':')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Settings,
    Report,
}

pub struct ToolchainSheet {
    pub root: String,
    pub kind: &'static str,
    pub settings: Settings,
    pub checks: Vec<Check>,
    pub error: Option<String>,
    stage: Stage,
}

impl ToolchainSheet {
    pub fn new(root: String, kind: &str) -> ToolchainSheet {
        ToolchainSheet { root, kind: if kind == "android" { "android" } else { "flutter" }, settings: Settings::default(), checks: Vec::new(), error: None, stage: Stage::Settings }
    }
}

impl SheetModel for ToolchainSheet {
    fn id(&self) -> &'static str {
        "runtoolchain"
    }
    fn icon(&self) -> Icon {
        Icon::Tool
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.tc.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("flutter", t(cx, "run.tc.tab.flutter")), ("android", t(cx, "run.tc.tab.android"))]
    }
    fn tab(&self) -> &'static str {
        self.kind
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.kind = tab;
        self.checks.clear();
        self.stage = Stage::Settings;
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.tc.field"))
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(match self.stage {
            Stage::Settings => ("ccm:run-settings", Vec::new()),
            Stage::Report => ("ccm:run-toolchain", vec![json!(self.root), json!(self.kind)]),
        })
    }
    fn parse(&mut self, v: &Value) -> bool {
        match self.stage {
            Stage::Settings => {
                self.settings = parse_settings(v);
                self.stage = Stage::Report;
                true
            }
            Stage::Report => {
                self.stage = Stage::Settings;
                self.error = v.get("error").filter(|e| e.is_object()).map(|e| str_of(e, "code").unwrap_or("failed").to_owned());
                self.checks = parse_checks(v);
                false
            }
        }
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "run.tc.failed", &[("error", e.clone())]),
            None => t(cx, "run.tc.hint"),
        })
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        vec![
            (t(cx, "run.tc.checks"), SharedString::from(self.checks.len().to_string())),
            (t(cx, "run.tc.bad"), SharedString::from(self.checks.iter().filter(|c| c.status == "error").count().to_string())),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let none = || t(cx, "run.tc.auto").to_string();
        let sdk = Some(t(cx, "run.tc.sdk").to_string());
        let mut rows = Vec::new();
        for (id, label, val) in [
            ("sdk:flutter", "run.tc.flutterSdk", &self.settings.flutter_sdk),
            ("sdk:android", "run.tc.androidSdk", &self.settings.android_sdk),
            ("sdk:jdk", "run.tc.jdk", &self.settings.jdk),
        ] {
            rows.push(SheetRow { id: id.into(), title: t(cx, label).to_string(), detail: Some(val.clone().unwrap_or_else(none)), group: sdk.clone(), ..Default::default() });
        }
        for (i, (dir, path)) in self.settings.projects.iter().enumerate() {
            rows.push(SheetRow { id: format!("sdk:project:{i}"), title: dir.clone(), detail: Some(path.clone()), meta: Some(t(cx, "run.tc.override").to_string()), group: sdk.clone(), ..Default::default() });
        }
        let group = Some(t(cx, if self.kind == "android" { "run.tc.tab.android" } else { "run.tc.tab.flutter" }).to_string());
        for (i, c) in self.checks.iter().enumerate() {
            let detail = c.messages.iter().map(|(_, m)| m.as_str()).collect::<Vec<_>>().join(" | ");
            rows.push(SheetRow {
                id: format!("chk:{i}"),
                title: c.name.clone(),
                detail: Some(if detail.is_empty() { c.summary.clone() } else { detail }),
                meta: (!c.summary.is_empty()).then(|| c.summary.clone()),
                status: Some((check_status(&c.status), t(cx, check_key(&c.status)))),
                group: group.clone(),
                ..Default::default()
            });
        }
        rows
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let has_override = !self.settings.projects.is_empty();
        vec![
            SheetAct::new("reload", t(cx, "run.tc.recheck"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("clear", t(cx, "run.tc.clear"), ButtonKind::Secondary).enabled(has_override),
            SheetAct::new("setsdk", t(cx, "run.tc.set"), ButtonKind::Primary).icon(Icon::FolderOpen).enabled(is_abs(field.trim())),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], field: &str, cx: &App) -> Step {
        match act {
            "reload" => {
                self.stage = Stage::Settings;
                Step::Reload
            }
            "setsdk" => {
                let path = field.trim();
                if !is_abs(path) {
                    return Step::Note(t(cx, "run.tc.needAbs"));
                }
                confirm(t(cx, "run.tc.setTitle"), t_args(cx, "run.tc.setBody", &[("path", path.to_owned())]), t(cx, "run.tc.set"), t(cx, "set.cancel"), Step::Call { channel: "ccm:run-project-sdk-set", args: vec![json!(self.root), json!(path)] })
            }
            "clear" => Step::Call { channel: "ccm:run-project-sdk-set", args: vec![json!(self.root), Value::Null] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(Value::Null) => Step::Note(t(cx, "run.tc.refused")),
            Ok(_) => {
                self.stage = Stage::Settings;
                Step::Reload
            }
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.tc.emptyTitle"), t(cx, "run.tc.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_stage_load_reads_settings_then_the_report_for_the_tab() {
        let mut s = ToolchainSheet::new("/p".into(), "android");
        assert_eq!(s.load().unwrap().0, "ccm:run-settings");
        assert!(s.parse(&json!({ "flutterSdk": "/f", "androidSdk": null, "flutterSdkProjects": { "/p": "/fx" }, "layoutAutoCompile": true })));
        assert_eq!((s.settings.flutter_sdk.as_deref(), s.settings.projects.clone(), s.settings.layout_auto), (Some("/f"), vec![("/p".to_owned(), "/fx".to_owned())], true));
        assert_eq!(s.load().unwrap(), ("ccm:run-toolchain", vec![json!("/p"), json!("android")]));
        assert!(!s.parse(&json!({ "kind": "android", "checks": [{ "name": "JDK", "status": "ok", "summary": "17", "messages": [{ "status": "ok", "text": "t" }] }, { "name": "SDK", "status": "error", "summary": "", "messages": [] }], "at": 1 })));
        assert_eq!((s.checks.len(), check_status(&s.checks[1].status), s.load().unwrap().0), (2, Status::Error, "ccm:run-settings"));
    }

    #[test]
    fn unknown_kind_falls_back_and_paths_must_be_absolute() {
        assert_eq!(ToolchainSheet::new("/p".into(), "zzz").kind, "flutter");
        assert!((is_abs("/a"), is_abs("C:\\a"), is_abs("\\\\h\\s"), is_abs("rel/a")) == (true, true, true, false));
        let mut s = ToolchainSheet::new("/p".into(), "flutter");
        s.set_tab("android");
        assert_eq!(s.tab(), "android");
    }
}
