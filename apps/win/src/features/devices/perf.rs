use super::tools::fail_note;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, list_of, num_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};

pub struct PerfSheet {
    pub serial: String,
    pub name: String,
    pub samples: Vec<Value>,
}

pub fn sample_row(s: &Value, cx: &App) -> SheetRow {
    let f = &s["frames"];
    let mut parts = Vec::new();
    if let Some(p) = num_of(f, "jankyPct") {
        parts.push(t_args(cx, "devices.perf.jank", &[("pct", format!("{p:.1}"))]).to_string());
    }
    if let Some(m) = num_of(&s["memory"], "totalPss") {
        parts.push(t_args(cx, "devices.perf.pss", &[("mb", format!("{:.0}", m / 1024.0))]).to_string());
    }
    if let Some(ms) = num_of(&s["coldStart"], "totalMs") {
        parts.push(t_args(cx, "devices.perf.cold", &[("ms", format!("{ms:.0}"))]).to_string());
    }
    SheetRow {
        id: str_of(s, "id").unwrap_or("").to_owned(),
        title: parts.join(", "),
        detail: Some(format!("{} {}", str_of(s, "kind").unwrap_or(""), str_of(s, "device").unwrap_or(""))),
        ..Default::default()
    }
}

impl SheetModel for PerfSheet {
    fn id(&self) -> &'static str {
        "perf"
    }
    fn icon(&self) -> Icon {
        Icon::Chart
    }
    fn title(&self, cx: &App) -> SharedString {
        t_args(cx, "devices.perf.title", &[("name", self.name.clone())])
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        None
    }
    fn parse(&mut self, _: &Value) -> bool {
        false
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "devices.perf.pkg"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "devices.perf.hint"))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.samples.iter().rev().map(|s| sample_row(s, cx)).collect()
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let ok = !field.trim().is_empty();
        vec![
            SheetAct::new("history", t(cx, "devices.perf.history"), ButtonKind::Ghost).enabled(ok),
            SheetAct::new("reset", t(cx, "devices.perf.reset"), ButtonKind::Ghost).enabled(ok),
            SheetAct::new("cold", t(cx, "devices.perf.coldStart"), ButtonKind::Secondary).enabled(ok),
            SheetAct::new("measure", t(cx, "devices.perf.measure"), ButtonKind::Primary).icon(Icon::Chart).enabled(ok),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], field: &str, _: &App) -> Step {
        let pkg = field.trim().to_owned();
        if pkg.is_empty() {
            return Step::Nothing;
        }
        match act {
            "measure" | "enter" => Step::Call { channel: "ccm:perf-measure", args: vec![json!(self.serial), json!(pkg), json!(self.name)] },
            "cold" => Step::Call { channel: "ccm:perf-cold", args: vec![json!(self.serial), json!(pkg), json!(self.name)] },
            "reset" => Step::Call { channel: "ccm:perf-reset", args: vec![json!(self.serial), json!(pkg)] },
            "history" => Step::Call { channel: "ccm:perf-history", args: vec![json!(pkg)] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        if let Some(s) = fail_note(reply, cx) {
            return s;
        }
        let v = reply.as_ref().cloned().unwrap_or_default();
        if act == "reset" {
            return Step::Note(t(cx, "devices.perf.resetDone"));
        }
        self.samples = list_of(&v, "samples").to_vec();
        Step::Note(t_args(cx, "devices.perf.count", &[("count", self.samples.len().to_string())]))
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "devices.perf.emptyTitle"), t(cx, "devices.perf.emptyBody"))
    }
}
