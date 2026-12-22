use crate::ui::i18n::{base_args, t};
use crate::ui::kit::SheetRow;
use crate::vm::channels::{list_of, num_of, str_of};
use crate::vm::run_build::{FILE_ROWS, bytes, change, version, words};
use gpui::{App, SharedString};
use serde_json::Value;

fn text(cx: &App, key: &str) -> SharedString {
    base_args(cx, key, &[])
}

fn line(id: impl Into<String>, title: SharedString, detail: String) -> SheetRow {
    SheetRow { id: id.into(), title: title.to_string(), detail: Some(detail), wrap: true, ..Default::default() }
}

fn number(cx: &App, id: &str, label: &str, before: &Value, after: &Value, show: fn(f64) -> String) -> Option<SheetRow> {
    Some(line(id, text(cx, label), change(before.as_f64()?, after.as_f64()?, show)))
}

fn count(n: f64) -> String {
    format!("{n:.0}")
}

fn manifest_rows(cx: &App, old: &Value, new: &Value) -> Vec<SheetRow> {
    if !old.is_object() || !new.is_object() {
        return Vec::new();
    }
    let (a, b) = (&old["manifest"], &new["manifest"]);
    if !a.is_object() || !b.is_object() {
        return vec![line("manifest", text(cx, "apkSize.manifest.title"), text(cx, "apkSize.manifest.missing").to_string())];
    }
    let mut rows = Vec::new();
    for (id, label) in [("pkg", "apkSize.manifest.pkg"), ("minSdk", "buildCompare.metric.minSdk"), ("targetSdk", "buildCompare.metric.targetSdk")] {
        if let (Some(x), Some(y)) = (str_of(a, id), str_of(b, id)) {
            rows.push(line(id, text(cx, label), format!("{x} > {y}")));
        }
    }
    if let (Some(x), Some(y)) = (a["debuggable"].as_bool(), b["debuggable"].as_bool()) {
        let yes = |on: bool| text(cx, if on { "buildCompare.yes" } else { "buildCompare.no" });
        rows.push(line("debuggable", text(cx, "buildCompare.metric.debuggable"), format!("{} > {}", yes(x), yes(y))));
    }
    let (pa, pb) = (words(&a["permissions"]), words(&b["permissions"]));
    let added: Vec<String> = pb.iter().filter(|p| !pa.contains(p)).cloned().collect();
    let removed: Vec<String> = pa.iter().filter(|p| !pb.contains(p)).cloned().collect();
    let none = || text(cx, "buildCompare.noneListed").to_string();
    for (id, label, list) in [("permAdded", "buildCompare.permAdded", added), ("permRemoved", "buildCompare.permRemoved", removed)] {
        rows.push(line(id, text(cx, label), if list.is_empty() { none() } else { list.join(", ") }));
    }
    rows
}

fn size_change(v: &Value) -> String {
    let size = |side: &str| num_of(&v[side], "compressed");
    match (size("before"), size("after")) {
        (Some(a), Some(b)) => change(a, b, bytes),
        (Some(a), None) => format!("-{}", bytes(a)),
        (None, Some(b)) => format!("+{}", bytes(b)),
        (None, None) => String::new(),
    }
}

pub fn compare_rows(diff: &Value, old: &Value, new: &Value, cx: &App) -> Vec<SheetRow> {
    if !diff.is_object() {
        return Vec::new();
    }
    let (a, b) = (&diff["before"], &diff["after"]);
    let mut rows = Vec::new();
    if !version(a).is_empty() || !version(b).is_empty() {
        rows.push(line("version", text(cx, "apkSize.manifest.version"), format!("{} > {}", version(a), version(b))));
    }
    rows.extend(number(cx, "fileSize", "apkSize.fileSize", &a["fileSize"], &b["fileSize"], bytes));
    rows.extend(number(cx, "compressed", "apkSize.compressed", &a["compressed"], &b["compressed"], bytes));
    rows.extend(number(cx, "size", "apkSize.uncompressed", &a["size"], &b["size"], bytes));
    rows.extend(number(cx, "dex", "buildCompare.metric.dexMethods", &old["dexMethods"], &new["dexMethods"], count));
    rows.extend(manifest_rows(cx, old, new));
    for g in list_of(diff, "groups") {
        if g["before"] == g["after"] {
            continue;
        }
        let kind = str_of(g, "kind").unwrap_or("other");
        let label = base_args(cx, &format!("apkSize.group.{kind}"), &[("sub", str_of(g, "sub").unwrap_or("").to_owned())]);
        rows.push(line(format!("group:{}", str_of(g, "id").unwrap_or("")), label, size_change(g)));
    }
    for (list, total, label) in [("added", "addedCount", "apkSize.compare.added"), ("removed", "removedCount", "apkSize.compare.removed"), ("changed", "changedCount", "apkSize.compare.changed")] {
        let n = num_of(diff, total).unwrap_or(0.0);
        if n > 0.0 {
            let names: Vec<String> = list_of(diff, list).iter().take(FILE_ROWS).map(|f| format!("{} {}", str_of(f, "name").unwrap_or(""), size_change(f))).collect();
            rows.push(line(list, base_args(cx, label, &[("n", count(n))]), names.join(", ")));
        }
    }
    if num_of(diff, "addedCount").unwrap_or(0.0) + num_of(diff, "removedCount").unwrap_or(0.0) + num_of(diff, "changedCount").unwrap_or(0.0) == 0.0 {
        rows.push(line("nofiles", t(cx, "run.apkc.files"), text(cx, "apkSize.compare.noFiles").to_string()));
    }
    rows
}
