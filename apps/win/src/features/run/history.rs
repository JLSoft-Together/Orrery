use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::str_of;
use crate::vm::run_dto::{RunHistoryEntry, parse_run_history_list};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

pub fn entry_status(e: &RunHistoryEntry) -> Status {
    if e.interrupted {
        Status::Waiting
    } else if e.exit_code.is_some_and(|c| c != 0) {
        Status::Error
    } else if e.end.is_none() {
        Status::Working
    } else {
        Status::Done
    }
}

pub fn fmt_bytes(b: f64) -> String {
    if b >= 1_048_576.0 {
        format!("{:.1} MB", b / 1_048_576.0)
    } else {
        format!("{:.0} KB", (b / 1024.0).ceil())
    }
}

pub fn fmt_time(ms: f64, tz: &jiff::tz::TimeZone) -> String {
    jiff::Timestamp::from_millisecond(ms as i64).map(|t| t.to_zoned(tz.clone()).strftime("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}

pub fn sorted(mut v: Vec<RunHistoryEntry>) -> Vec<RunHistoryEntry> {
    v.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.start.total_cmp(&a.start)));
    v
}

pub struct HistorySheet {
    pub root: String,
    pub entries: Vec<RunHistoryEntry>,
}

impl HistorySheet {
    pub fn new(root: String) -> HistorySheet {
        HistorySheet { root, entries: Vec::new() }
    }

    fn entry(&self, row: Option<&str>) -> Option<&RunHistoryEntry> {
        let id = row?.strip_prefix("h:")?;
        self.entries.iter().find(|e| e.id == id)
    }
}

impl SheetModel for HistorySheet {
    fn id(&self) -> &'static str {
        "runhistory"
    }
    fn icon(&self) -> Icon {
        Icon::History
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.hist.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:run-history-list", vec![json!(self.root)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.entries = sorted(parse_run_history_list(v));
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.hist.hint"))
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        vec![
            (t(cx, "run.hist.total"), SharedString::from(self.entries.len().to_string())),
            (t(cx, "run.hist.pinned"), SharedString::from(self.entries.iter().filter(|e| e.pinned).count().to_string())),
            (t(cx, "run.hist.failed"), SharedString::from(self.entries.iter().filter(|e| entry_status(e) == Status::Error).count().to_string())),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let tz = jiff::tz::TimeZone::system();
        self.entries
            .iter()
            .map(|e| {
                let st = entry_status(e);
                let label = match st {
                    Status::Error => t_args(cx, "run.hist.exit", &[("code", e.exit_code.unwrap_or(-1).to_string())]),
                    Status::Waiting => t(cx, "run.hist.interrupted"),
                    Status::Working => t(cx, "run.hist.live"),
                    _ => t(cx, "run.hist.ok"),
                };
                let title = match &e.device {
                    Some(d) if !d.is_empty() => format!("{} / {d}", e.config),
                    _ => e.config.clone(),
                };
                let meta = t_args(cx, "run.hist.meta", &[("lines", format!("{:.0}", e.lines)), ("size", fmt_bytes(e.bytes))]).to_string();
                SheetRow {
                    id: format!("h:{}", e.id),
                    title,
                    detail: Some(format!("{} {}", e.target, fmt_time(e.start, &tz)).trim().to_owned()),
                    meta: Some(if e.truncated { format!("{meta} {}", t(cx, "run.hist.truncated")) } else { meta }),
                    status: Some((st, label)),
                    badge: e.pinned.then(|| t(cx, "run.hist.pin")),
                    actions: vec![
                        SheetAct::new("pin", t(cx, if e.pinned { "run.hist.unpin" } else { "run.hist.pinAct" }), ButtonKind::Secondary).icon(Icon::Pin),
                        SheetAct::new("delete", t(cx, "run.hist.delete"), ButtonKind::Danger).icon(Icon::Trash),
                    ],
                    ..Default::default()
                }
            })
            .collect()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("reload", t(cx, "run.hist.reload"), ButtonKind::Ghost).icon(Icon::Refresh)]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        match act {
            "reload" => Step::Reload,
            "pin" => self.entry(row).map_or(Step::Nothing, |e| Step::Call { channel: "ccm:run-history-pin", args: vec![json!(self.root), json!(e.id), json!(!e.pinned)] }),
            "delete" => self.entry(row).map_or(Step::Nothing, |e| {
                confirm(
                    t(cx, "run.hist.deleteTitle"),
                    t_args(cx, "run.hist.deleteBody", &[("name", e.config.clone())]),
                    t(cx, "run.hist.delete"),
                    t(cx, "set.cancel"),
                    Step::Call { channel: "ccm:run-history-delete", args: vec![json!(self.root), json!(e.id)] },
                )
            }),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &crate::vm::channels::Reply, cx: &App) -> Step {
        match reply {
            Ok(Value::Bool(false)) => Step::Note(t(cx, "run.hist.refused")),
            Ok(v) => match str_of(v, "error") {
                Some(e) => Step::Note(SharedString::from(e.to_owned())),
                None => Step::Reload,
            },
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.hist.emptyTitle"), t(cx, "run.hist.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(id: &str, start: f64, exit: Option<i32>, pinned: bool) -> RunHistoryEntry {
        RunHistoryEntry { id: id.into(), config: format!("c{id}"), start, end: Some(start + 1.0), exit_code: exit, pinned, ..Default::default() }
    }

    #[test]
    fn pinned_first_then_newest_and_status_per_exit() {
        let v = sorted(vec![e("a", 10.0, Some(0), false), e("b", 5.0, Some(1), true), e("c", 20.0, None, false)]);
        assert_eq!(v.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["b", "c", "a"]);
        assert_eq!((entry_status(&v[0]), entry_status(&v[1])), (Status::Error, Status::Done));
        let live = RunHistoryEntry { end: None, ..e("d", 1.0, None, false) };
        let cut = RunHistoryEntry { interrupted: true, ..e("e", 1.0, Some(0), false) };
        assert_eq!((entry_status(&live), entry_status(&cut)), (Status::Working, Status::Waiting));
    }

    #[test]
    fn formats_size_and_time() {
        assert_eq!((fmt_bytes(2_097_152.0).as_str(), fmt_bytes(100.0).as_str()), ("2.0 MB", "1 KB"));
        assert_eq!(fmt_time(0.0, &jiff::tz::TimeZone::UTC), "1970-01-01 00:00");
    }
}
