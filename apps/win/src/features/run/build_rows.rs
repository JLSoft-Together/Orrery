use super::history::fmt_time;
use crate::ui::i18n::base_args;
use crate::ui::kit::{ButtonKind, SheetAct, SheetRow};
use crate::vm::channels::{list_of, num_of, str_of};
use crate::vm::run_build::{FILE_ROWS, bytes, change, check_status, identity, param, status_of_rank, trend, words};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::Value;

fn text(cx: &App, key: &str) -> SharedString {
    base_args(cx, key, &[])
}

fn status(cx: &App, id: &str) -> (Status, SharedString) {
    let (id, look) = check_status(id);
    (look, text(cx, &format!("buildCheck.status.{id}")))
}

pub fn result_rows(checked: &Value, can_skip: bool, cx: &App) -> Vec<SheetRow> {
    let entry = &checked["entry"];
    if !entry.is_object() {
        return Vec::new();
    }
    let mut rows = vec![SheetRow {
        id: "file".into(),
        title: str_of(entry, "name").unwrap_or("").to_owned(),
        detail: Some(identity(entry)),
        status: Some(status(cx, str_of(entry, "status").unwrap_or(""))),
        badge: checked["skipped"].as_bool().filter(|s| *s).map(|_| text(cx, "buildCheck.skipped")),
        actions: if can_skip { vec![SheetAct::new("skip", text(cx, "buildCheck.skip"), ButtonKind::Danger)] } else { Vec::new() },
        wrap: true,
        ..Default::default()
    }];
    for (i, c) in list_of(entry, "checks").iter().enumerate() {
        let id = str_of(c, "id").unwrap_or("");
        let args: Vec<(&str, String)> = c["params"].as_object().map(|m| m.iter().map(|(k, v)| (k.as_str(), param(v))).collect()).unwrap_or_default();
        rows.push(SheetRow {
            id: format!("check:{i}"),
            title: text(cx, &format!("buildCheck.check.{id}")).to_string(),
            detail: Some(base_args(cx, &format!("buildCheck.reason.{id}.{}", str_of(c, "reason").unwrap_or("")), &args).to_string()),
            meta: str_of(c, "source").map(|s| text(cx, &format!("buildCheck.source.{s}")).to_string()),
            status: Some(status(cx, str_of(c, "status").unwrap_or(""))),
            wrap: true,
            ..Default::default()
        });
    }
    rows
}

pub fn history_rows(history: &[Value], cx: &App) -> Vec<SheetRow> {
    let tz = jiff::tz::TimeZone::system();
    history
        .iter()
        .filter_map(|e| {
            Some(SheetRow {
                id: str_of(e, "id")?.to_owned(),
                title: str_of(e, "name").unwrap_or("").to_owned(),
                detail: Some(identity(e)),
                meta: num_of(e, "at").map(|at| fmt_time(at, &tz)),
                status: Some(status(cx, str_of(e, "status").unwrap_or(""))),
                badge: e["skipped"].as_bool().filter(|s| *s).map(|_| text(cx, "buildCheck.skipped")),
                selectable: true,
                ..Default::default()
            })
        })
        .collect()
}

fn value(cx: &App, unit: &str, v: &Value) -> Option<String> {
    match (unit, v) {
        (_, Value::Null) => None,
        ("text", Value::String(s)) => Some(s.chars().take(12).collect()),
        ("bytes", v) => v.as_f64().map(bytes),
        ("flag", v) => v.as_f64().map(|n| text(cx, if n > 0.0 { "buildCompare.yes" } else { "buildCompare.no" }).to_string()),
        ("status", v) => v.as_f64().map(|n| text(cx, &format!("buildCheck.status.{}", status_of_rank(n))).to_string()),
        (_, v) => v.as_f64().map(|n| format!("{n:.0}")),
    }
}

fn metric(cx: &App, row: &Value) -> SheetRow {
    let id = str_of(row, "id").unwrap_or("");
    let unit = str_of(row, "unit").unwrap_or("");
    let none = || text(cx, "buildCompare.none").to_string();
    let detail = match (row["before"].as_f64(), row["after"].as_f64()) {
        (Some(b), Some(a)) if unit == "bytes" => change(b, a, bytes),
        _ => format!("{} > {}", value(cx, unit, &row["before"]).unwrap_or_else(none), value(cx, unit, &row["after"]).unwrap_or_else(none)),
    };
    let (kind, look) = trend(str_of(row, "trend").unwrap_or(""));
    let title = if id == "cert" { text(cx, "buildCompare.metric.cert") } else { text(cx, &format!("buildCompare.metric.{id}")) };
    SheetRow { id: format!("metric:{id}"), title: title.to_string(), detail: Some(detail), status: Some((look, text(cx, &format!("buildCompare.trend.{kind}")))), ..Default::default() }
}

fn line(id: String, title: String, detail: String) -> SheetRow {
    SheetRow { id, title, detail: Some(detail), wrap: true, ..Default::default() }
}

pub fn compare_rows(compared: &Value, cx: &App) -> Vec<SheetRow> {
    if !compared["rows"].is_array() {
        return Vec::new();
    }
    let mut rows: Vec<SheetRow> = ["before", "after"]
        .iter()
        .map(|side| {
            let e = &compared[*side];
            let title = text(cx, if *side == "before" { "buildCompare.older" } else { "buildCompare.newer" });
            line(format!("side:{side}"), title.to_string(), format!("{} | {}", str_of(e, "name").unwrap_or(""), identity(e)))
        })
        .collect();
    rows.extend(list_of(compared, "rows").iter().map(|r| metric(cx, r)));
    let manifest = &compared["manifest"];
    for (key, label) in [("permissionsAdded", "buildCompare.permAdded"), ("permissionsRemoved", "buildCompare.permRemoved"), ("testAdsBefore", "buildCompare.adsBefore"), ("testAdsAfter", "buildCompare.adsAfter")] {
        let found = words(&manifest[key]);
        if !found.is_empty() {
            rows.push(line(key.to_owned(), text(cx, label).to_string(), found.join(", ")));
        }
    }
    for (list, count, label) in [("added", "addedCount", "buildCompare.newFiles"), ("removed", "removedCount", "buildCompare.goneFiles")] {
        let n = num_of(compared, count).unwrap_or(0.0);
        if n > 0.0 {
            let names: Vec<String> = list_of(compared, list).iter().take(FILE_ROWS).map(|f| format!("{} {}", str_of(f, "name").unwrap_or(""), num_of(f, "compressed").map(bytes).unwrap_or_default())).collect();
            rows.push(line(list.to_owned(), base_args(cx, label, &[("n", format!("{n:.0}"))]).to_string(), names.join(", ")));
        }
    }
    rows
}
