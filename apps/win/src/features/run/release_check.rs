use crate::ui::i18n::base_args;
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{bool_of, list_of, num_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::time::Duration;

pub const CHECK_TIMEOUT: Duration = Duration::from_secs(30);

const STATUSES: [&str; 4] = ["ok", "warn", "fail", "unknown"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finding {
    pub rule: String,
    pub section: String,
    pub status: String,
    pub detail: String,
    pub params: Vec<(String, String)>,
    pub place: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CheckedApp {
    pub name: String,
    pub dir: String,
    pub findings: Vec<Finding>,
}

fn param(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn finding(f: &Value) -> Finding {
    let status = str_of(f, "status").filter(|s| STATUSES.contains(s)).unwrap_or("unknown");
    Finding {
        rule: str_of(f, "rule").unwrap_or("").to_owned(),
        section: str_of(f, "section").unwrap_or("").to_owned(),
        status: status.to_owned(),
        detail: str_of(f, "detail").unwrap_or("").to_owned(),
        params: f["params"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), param(v))).collect()).unwrap_or_default(),
        place: str_of(f, "file").map(|file| match num_of(f, "line") {
            Some(line) => format!("{file}:{line}"),
            None => file.to_owned(),
        }),
    }
}

pub fn parse_checked(v: &Value) -> Vec<CheckedApp> {
    list_of(v, "apps")
        .iter()
        .map(|a| CheckedApp {
            name: str_of(a, "name").unwrap_or("app").to_owned(),
            dir: str_of(a, "dir").unwrap_or("").to_owned(),
            findings: list_of(a, "findings").iter().map(finding).collect(),
        })
        .collect()
}

fn look(status: &str) -> Status {
    match status {
        "ok" => Status::Done,
        "warn" => Status::Waiting,
        "fail" => Status::Error,
        _ => Status::Unknown,
    }
}

pub struct ReleaseCheckSheet {
    pub root: String,
    pub apps: Vec<CheckedApp>,
    pub error: Option<String>,
}

impl ReleaseCheckSheet {
    pub fn new(root: String) -> ReleaseCheckSheet {
        ReleaseCheckSheet { root, apps: Vec::new(), error: None }
    }

    pub fn count(&self, status: &str) -> usize {
        self.apps.iter().flat_map(|a| &a.findings).filter(|f| f.status == status).count()
    }
}

fn text(cx: &App, key: &str) -> SharedString {
    base_args(cx, key, &[])
}

fn detail_of(f: &Finding, cx: &App) -> String {
    let args: Vec<(&str, String)> = f.params.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
    base_args(cx, &format!("releaseCheck.rule.{}.{}", f.rule, f.detail), &args).to_string()
}

impl SheetModel for ReleaseCheckSheet {
    fn id(&self) -> &'static str {
        "releasecheck"
    }
    fn icon(&self) -> Icon {
        Icon::Checklist
    }
    fn title(&self, cx: &App) -> SharedString {
        text(cx, "releaseCheck.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn timeout(&self) -> Option<Duration> {
        Some(CHECK_TIMEOUT)
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:release-check", vec![json!(self.root)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if bool_of(v, "ok") {
            self.error = None;
            self.apps = parse_checked(v);
        } else {
            self.error = Some(str_of(v, "error").unwrap_or("read-failed").to_owned());
            self.apps.clear();
        }
        false
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        if self.apps.is_empty() {
            return Vec::new();
        }
        STATUSES.iter().map(|s| (text(cx, &format!("releaseCheck.status.{s}")), SharedString::from(self.count(s).to_string()))).collect()
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(text(cx, "releaseCheck.note"))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        for (i, a) in self.apps.iter().enumerate() {
            for (j, f) in a.findings.iter().enumerate() {
                let section = text(cx, &format!("releaseCheck.section.{}", f.section));
                rows.push(SheetRow {
                    id: format!("finding:{i}:{j}"),
                    title: text(cx, &format!("releaseCheck.rule.{}.title", f.rule)).to_string(),
                    detail: Some(detail_of(f, cx)),
                    meta: f.place.clone(),
                    status: Some((look(&f.status), text(cx, &format!("releaseCheck.status.{}", f.status)))),
                    group: Some(format!("{} ({}): {section}", a.name, a.dir)),
                    wrap: true,
                    ..Default::default()
                });
            }
        }
        rows
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("rerun", text(cx, "releaseCheck.rerun"), ButtonKind::Primary).icon(Icon::Refresh)]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        if act == "rerun" { Step::Reload } else { Step::Nothing }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        let body = match &self.error {
            Some(code) => text(cx, &format!("releaseCheck.error.{code}")),
            None => text(cx, "releaseCheck.note"),
        };
        (text(cx, "releaseCheck.title"), body)
    }
}
