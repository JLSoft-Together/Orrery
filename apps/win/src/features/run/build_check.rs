use super::build_rows::{compare_rows, history_rows, result_rows};
use crate::ui::i18n::{base_args, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{Reply, bool_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::time::Duration;

pub const BUILD_TIMEOUT: Duration = Duration::from_secs(120);

pub struct BuildCheckSheet {
    pub root: String,
    pub tab: &'static str,
    pub path: Option<String>,
    pub cached: bool,
    pub checked: Value,
    pub history: Vec<Value>,
    pub machine: String,
    pub pair: Option<(String, String)>,
    pub compared: Value,
    pub error: Option<String>,
}

fn text(cx: &App, key: &str) -> SharedString {
    base_args(cx, key, &[])
}

impl BuildCheckSheet {
    pub fn new(root: String, path: Option<String>) -> BuildCheckSheet {
        BuildCheckSheet { root, tab: "result", path, cached: true, checked: Value::Null, history: Vec::new(), machine: String::new(), pair: None, compared: Value::Null, error: None }
    }

    fn entry_id(&self) -> Option<&str> {
        str_of(&self.checked["entry"], "id")
    }

    pub fn can_skip(&self) -> bool {
        bool_of(&self.checked, "blocked") && !bool_of(&self.checked, "skipped") && self.entry_id().is_some()
    }
}

impl SheetModel for BuildCheckSheet {
    fn id(&self) -> &'static str {
        "buildcheck"
    }
    fn icon(&self) -> Icon {
        Icon::Checklist
    }
    fn title(&self, cx: &App) -> SharedString {
        text(cx, "buildCheck.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn timeout(&self) -> Option<Duration> {
        Some(BUILD_TIMEOUT)
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        let mut tabs = vec![("result", text(cx, "buildCheck.tabResult")), ("history", t(cx, "run.bc.history"))];
        if self.pair.is_some() {
            tabs.push(("compare", text(cx, "buildCheck.tabHistory")));
        }
        tabs
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
        self.error = None;
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        match self.tab {
            "history" => Some(("ccm:build-history", vec![json!({ "root": self.root })])),
            "compare" => self.pair.as_ref().map(|(a, b)| ("ccm:build-compare", vec![json!({ "root": self.root, "a": a, "b": b })])),
            _ => self.path.as_ref().map(|p| ("ccm:build-check", vec![json!({ "root": self.root, "path": p, "cached": self.cached })])),
        }
    }
    fn parse(&mut self, v: &Value) -> bool {
        if v.is_null() {
            return false;
        }
        if !bool_of(v, "ok") {
            self.error = Some(str_of(v, "error").unwrap_or("read-failed").to_owned());
            match self.tab {
                "history" => self.history.clear(),
                "compare" => self.compared = Value::Null,
                _ => self.checked = Value::Null,
            }
            return false;
        }
        self.error = None;
        if let Some(list) = v["entries"].as_array() {
            self.history.clone_from(list);
            self.machine = str_of(v, "machine").unwrap_or("").to_owned();
        } else if v["rows"].is_array() {
            self.compared = v.clone();
        } else if v["entry"].is_object() {
            self.checked = v.clone();
        }
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        match self.tab {
            "history" if !self.machine.is_empty() => Some(base_args(cx, "buildCompare.machine", &[("machine", self.machine.clone())])),
            "compare" if bool_of(&self.compared, "filesPartial") => Some(text(cx, "buildCompare.partial")),
            "result" => self.path.clone().map(SharedString::from),
            _ => None,
        }
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        match self.tab {
            "history" => history_rows(&self.history, cx),
            "compare" => compare_rows(&self.compared, cx),
            _ => result_rows(&self.checked, self.can_skip(), cx),
        }
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        match self.tab {
            "history" => vec![
                SheetAct::new("reload", t(cx, "run.hist.reload"), ButtonKind::Ghost).icon(Icon::Refresh),
                SheetAct::new("compare", text(cx, "buildCheck.tabHistory"), ButtonKind::Primary).enabled(sel.len() == 2),
            ],
            "compare" => vec![SheetAct::new("reload", t(cx, "run.hist.reload"), ButtonKind::Ghost).icon(Icon::Refresh)],
            _ => vec![
                SheetAct::new("recheck", text(cx, "buildCheck.recheck"), ButtonKind::Ghost).icon(Icon::Refresh).enabled(self.path.is_some()),
                SheetAct::new("pick", text(cx, "buildCheck.pick"), ButtonKind::Primary).icon(Icon::FolderOpen),
            ],
        }
    }
    fn act(&mut self, act: &str, _: Option<&str>, sel: &[String], _: &str, cx: &App) -> Step {
        match act {
            "pick" => Step::Call { channel: "ccm:build-pick", args: vec![json!(self.root)] },
            "recheck" => {
                self.cached = false;
                self.checked = Value::Null;
                self.error = None;
                Step::Reload
            }
            "reload" => {
                self.error = None;
                Step::Reload
            }
            "compare" => match sel {
                [a, b] => {
                    self.pair = Some((a.clone(), b.clone()));
                    self.compared = Value::Null;
                    self.tab = "compare";
                    self.error = None;
                    Step::Reload
                }
                _ => Step::Nothing,
            },
            "skip" if self.can_skip() => {
                let name = str_of(&self.checked["entry"], "name").unwrap_or("").to_owned();
                confirm(
                    text(cx, "buildCheck.skip"),
                    t_args(cx, "run.bc.skipBody", &[("name", name)]),
                    text(cx, "buildCheck.skip"),
                    t(cx, "set.cancel"),
                    Step::Call { channel: "ccm:build-skip", args: vec![json!({ "root": self.root, "id": self.entry_id() })] },
                )
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        match act {
            "pick" => match v.as_str() {
                Some(path) => {
                    self.path = Some(path.to_owned());
                    self.cached = true;
                    self.checked = Value::Null;
                    self.error = None;
                    Step::Reload
                }
                None => Step::Nothing,
            },
            "skip" if bool_of(v, "ok") => {
                self.checked["skipped"] = Value::Bool(true);
                self.checked["blocked"] = Value::Bool(false);
                Step::Note(text(cx, "buildCheck.skipped"))
            }
            _ => Step::Note(text(cx, &format!("buildCheck.error.{}", str_of(v, "error").unwrap_or("read-failed")))),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        let body = match &self.error {
            Some(code) => text(cx, &format!("buildCheck.error.{code}")),
            None if self.tab == "history" => text(cx, "buildCompare.empty"),
            None => t(cx, "run.bc.empty"),
        };
        (text(cx, "buildCheck.title"), body)
    }
}
