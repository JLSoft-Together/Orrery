use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::format_size;
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

pub const FREQS: [&str; 3] = ["off", "daily", "weekly"];

pub fn next_freq(cur: &str) -> &'static str {
    let i = FREQS.iter().position(|f| *f == cur).unwrap_or(0);
    FREQS[(i + 1) % FREQS.len()]
}

pub fn when(ms: f64) -> String {
    jiff::Timestamp::from_millisecond(ms as i64).map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}

pub fn delta_text(d: f64) -> String {
    let s = format_size(Some(d.abs()));
    if d >= 0.0 { format!("+{s}") } else { format!("-{s}") }
}

#[derive(Default)]
pub struct SnapSheet {
    pub snaps: Vec<Value>,
    pub compare: Option<Value>,
    pub schedule: Value,
    pub tab: &'static str,
    loaded_schedule: bool,
}

impl SnapSheet {
    pub fn new() -> SnapSheet {
        SnapSheet { tab: "snaps", ..Default::default() }
    }
}

impl SheetModel for SnapSheet {
    fn id(&self) -> &'static str {
        "snap"
    }
    fn icon(&self) -> Icon {
        Icon::History
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "disk.snap.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        if self.tab != "snaps" {
            return None;
        }
        Some(if self.loaded_schedule { ("ccm:diskmap-snap-list", Vec::new()) } else { ("ccm:diskmap-schedule-get", Vec::new()) })
    }
    fn parse(&mut self, v: &Value) -> bool {
        if self.tab != "snaps" {
            return false;
        }
        if !self.loaded_schedule {
            self.schedule = v.clone();
            self.loaded_schedule = true;
            return true;
        }
        self.snaps = v.as_array().cloned().unwrap_or_default();
        self.snaps.sort_by(|a, b| num_of(b, "at").unwrap_or(0.0).total_cmp(&num_of(a, "at").unwrap_or(0.0)));
        self.loaded_schedule = false;
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        let mut v = vec![("snaps", t(cx, "disk.snap.list"))];
        if self.compare.is_some() {
            v.push(("compare", t(cx, "disk.snap.compare")));
        }
        v
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:diskmap-snap-new", "ccm:diskmap-schedule"]
    }
    fn event(&mut self, ev: &ChannelEvent, _: &App) -> Step {
        if ev.name == "ccm:diskmap-schedule" {
            self.schedule = ev.payload.clone();
            return Step::Nothing;
        }
        Step::Reload
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let freq = str_of(&self.schedule, "freq").unwrap_or("off");
        let last = self.schedule.get("last").and_then(|l| num_of(l, "at")).map(when).unwrap_or_else(|| "-".into());
        vec![
            (t(cx, "disk.snap.schedule"), t(cx, &format!("disk.snap.freq.{freq}"))),
            (t(cx, "disk.snap.last"), SharedString::from(last)),
            (t(cx, "disk.snap.count"), SharedString::from(self.snaps.len().to_string())),
        ]
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "disk.snap.hint"))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        if self.tab == "compare" {
            let Some(c) = &self.compare else { return Vec::new() };
            return list_of(c, "top")
                .iter()
                .chain(list_of(c, "rows"))
                .filter_map(|r| {
                    let state = str_of(r, "state").unwrap_or("same");
                    let st = match state {
                        "new" => Some((Status::Working, t(cx, "disk.snap.new"))),
                        "gone" => Some((Status::Done, t(cx, "disk.snap.gone"))),
                        "changed" => Some((Status::Waiting, t(cx, "disk.snap.changed"))),
                        _ => None,
                    };
                    Some(SheetRow {
                        id: str_of(r, "path")?.to_owned(),
                        title: str_of(r, "path").unwrap_or("").to_owned(),
                        meta: Some(delta_text(num_of(r, "delta").unwrap_or(0.0))),
                        status: st,
                        ..Default::default()
                    })
                })
                .fold(Vec::<SheetRow>::new(), |mut acc, r| {
                    if !acc.iter().any(|x| x.id == r.id) {
                        acc.push(r);
                    }
                    acc
                });
        }
        self.snaps
            .iter()
            .filter_map(|s| {
                Some(SheetRow {
                    id: str_of(s, "id")?.to_owned(),
                    title: when(num_of(s, "at").unwrap_or(0.0)),
                    detail: Some(list_of(s, "roots").iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")),
                    meta: Some(format_size(num_of(s, "bytes"))),
                    actions: vec![SheetAct::new("compare", t(cx, "disk.snap.compareNow"), ButtonKind::Secondary)],
                    ..Default::default()
                })
            })
            .collect()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        let freq = str_of(&self.schedule, "freq").unwrap_or("off");
        vec![
            SheetAct::new("freq", t_args(cx, "disk.snap.setFreq", &[("freq", t(cx, &format!("disk.snap.freq.{}", next_freq(freq))).to_string())]), ButtonKind::Secondary)
                .icon(Icon::Clock),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        match (act, row) {
            ("compare", Some(id)) => Step::Call { channel: "ccm:diskmap-snap-compare", args: vec![json!({ "id": id, "path": null })] },
            ("freq", _) => Step::Call { channel: "ccm:diskmap-schedule-set", args: vec![json!({ "freq": next_freq(str_of(&self.schedule, "freq").unwrap_or("off")) })] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        if act == "freq" {
            self.schedule = v.clone();
            return Step::Note(t(cx, "disk.snap.saved"));
        }
        if v.is_null() {
            return Step::Note(t(cx, "disk.snap.noCompare"));
        }
        self.compare = Some(v.clone());
        self.tab = "compare";
        let covered = bool_of(v, "covered");
        Step::Seq(vec![Step::Note(t(cx, if covered { "disk.snap.compared" } else { "disk.snap.partial" })), Step::Reload])
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "disk.snap.emptyTitle"), t(cx, "disk.snap.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_cycles_and_deltas_sign() {
        assert_eq!((next_freq("off"), next_freq("daily"), next_freq("weekly"), next_freq("x")), ("daily", "weekly", "off", "daily"));
        assert!(delta_text(-2048.0).starts_with('-'));
        assert!(delta_text(10.0).starts_with('+'));
        let mut s = SnapSheet::new();
        assert_eq!(s.load().map(|l| l.0), Some("ccm:diskmap-schedule-get"));
        assert!(s.parse(&json!({ "freq": "daily", "telegram": false, "last": null, "running": false, "paused": false })));
        assert_eq!(s.load().map(|l| l.0), Some("ccm:diskmap-snap-list"));
        assert!(!s.parse(&json!([{ "id": "a", "at": 1, "bytes": 5, "roots": ["/"] }, { "id": "b", "at": 9, "bytes": 6, "roots": ["/"] }])));
        assert_eq!(str_of(&s.snaps[0], "id"), Some("b"));
    }
}
