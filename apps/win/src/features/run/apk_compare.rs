use super::apk_rows::compare_rows;
use super::build_check::BUILD_TIMEOUT;
use crate::ui::i18n::{base_args, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Default)]
pub struct ApkCompareSheet {
    pub older: Option<String>,
    pub newer: Option<String>,
    pub diff: Value,
    pub older_report: Value,
    pub newer_report: Value,
    pub error: Option<String>,
}

impl ApkCompareSheet {
    pub fn new(newer: Option<String>) -> ApkCompareSheet {
        ApkCompareSheet { newer, ..Default::default() }
    }

    fn clear(&mut self) {
        self.diff = Value::Null;
        self.older_report = Value::Null;
        self.newer_report = Value::Null;
        self.error = None;
    }

    fn ready(&self) -> bool {
        self.older.is_some() && self.newer.is_some()
    }
}

impl SheetModel for ApkCompareSheet {
    fn id(&self) -> &'static str {
        "apkcompare"
    }
    fn icon(&self) -> Icon {
        Icon::Phone
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.apkc.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn timeout(&self) -> Option<Duration> {
        Some(BUILD_TIMEOUT)
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        let (old, new) = (self.older.as_ref()?, self.newer.as_ref()?);
        let (path, other) = if self.diff.is_null() { (new, old) } else { (old, new) };
        Some(("ccm:apk-compare", vec![json!({ "path": path, "other": other })]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if v.is_null() {
            return false;
        }
        if !bool_of(v, "ok") {
            self.clear();
            self.error = Some(str_of(v, "error").unwrap_or("read-failed").to_owned());
            return false;
        }
        if self.diff.is_null() {
            self.diff = v["diff"].clone();
            self.older_report = v["other"].clone();
            return !self.diff.is_null();
        }
        self.newer_report = v["other"].clone();
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.apkc.hint"))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows: Vec<SheetRow> = [("older", &self.older, "buildCompare.older"), ("newer", &self.newer, "buildCompare.newer")]
            .into_iter()
            .filter_map(|(id, path, label)| Some(SheetRow { id: id.into(), title: base_args(cx, label, &[]).to_string(), detail: Some(path.clone()?), wrap: true, ..Default::default() }))
            .collect();
        if let Some(code) = &self.error {
            rows.push(SheetRow {
                id: "error".into(),
                title: base_args(cx, &format!("apkSize.error.{code}"), &[]).to_string(),
                status: Some((crate::vm::status::Status::Error, t(cx, "run.apkc.failed"))),
                wrap: true,
                ..Default::default()
            });
        }
        rows.extend(compare_rows(&self.diff, &self.older_report, &self.newer_report, cx));
        rows
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("retry", t(cx, "run.apkc.retry"), ButtonKind::Ghost).icon(Icon::Refresh).enabled(self.ready()),
            SheetAct::new("swap", t(cx, "run.apkc.swap"), ButtonKind::Ghost).enabled(self.ready()),
            SheetAct::new("older", t(cx, "run.apkc.pickOld"), ButtonKind::Secondary).icon(Icon::FolderOpen),
            SheetAct::new("newer", t(cx, "run.apkc.pickNew"), ButtonKind::Primary).icon(Icon::FolderOpen),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        match act {
            "older" | "newer" => Step::Call { channel: "ccm:apk-pick", args: vec![Value::Null] },
            "swap" if self.ready() => {
                std::mem::swap(&mut self.older, &mut self.newer);
                self.clear();
                Step::Reload
            }
            "retry" if self.ready() => {
                self.clear();
                Step::Reload
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) => match v.as_str() {
                Some(path) => {
                    let slot = if act == "older" { &mut self.older } else { &mut self.newer };
                    *slot = Some(path.to_owned());
                    self.clear();
                    Step::Reload
                }
                None => Step::Nothing,
            },
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.apkc.title"), t(cx, "run.apkc.empty"))
    }
}
