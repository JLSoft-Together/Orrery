use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

pub const PROCS_MAX: usize = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proc {
    pub pid: u64,
    pub start: String,
    pub name: String,
    pub ram: f64,
    pub cpu: Option<f64>,
    pub tag: Option<String>,
    pub lock: Option<String>,
}

pub fn parse_procs(v: &Value) -> Vec<Proc> {
    list_of(v, "procs")
        .iter()
        .filter_map(|p| {
            Some(Proc {
                pid: num_of(p, "pid")? as u64,
                start: str_of(p, "start").unwrap_or("").to_owned(),
                name: str_of(p, "name").unwrap_or("").to_owned(),
                ram: num_of(p, "ramBytes").unwrap_or(0.0),
                cpu: num_of(p, "cpu"),
                tag: str_of(p, "tag").map(str::to_owned),
                lock: str_of(p, "lock").map(str::to_owned),
            })
        })
        .take(PROCS_MAX)
        .collect()
}

pub fn kill_args(procs: &[Proc], sel: &[String]) -> Value {
    let targets: Vec<Value> = procs.iter().filter(|p| p.lock.is_none() && sel.contains(&p.pid.to_string())).map(|p| json!({ "pid": p.pid, "start": p.start })).collect();
    json!({ "targets": targets })
}

#[derive(Default)]
pub struct ProcSheet {
    pub procs: Vec<Proc>,
    pub total: Option<f64>,
}

impl SheetModel for ProcSheet {
    fn id(&self) -> &'static str {
        "procs"
    }
    fn icon(&self) -> Icon {
        Icon::Mem
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "res.procs.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:diskram-snapshot", Vec::new()))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.procs = parse_procs(v);
        self.total = num_of(v, "totalMem");
        false
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        self.total.map_or_else(Vec::new, |tm| vec![(t(cx, "res.memory"), SharedString::from(super::view::bytes(tm)))])
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "res.procs.hint"))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.procs
            .iter()
            .map(|p| SheetRow {
                id: p.pid.to_string(),
                title: p.name.clone(),
                detail: Some(format!("pid {}{}", p.pid, p.cpu.map(|c| format!(", CPU {c:.1}%")).unwrap_or_default())),
                meta: Some(super::view::bytes(p.ram)),
                badge: p.tag.clone().map(SharedString::from),
                status: p.lock.as_ref().map(|l| (Status::Waiting, t_args(cx, "res.procs.locked", &[("why", l.clone())]))),
                selectable: p.lock.is_none(),
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("reload", t(cx, "res.refresh"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("kill", t_args(cx, "res.procs.kill", &[("count", sel.len().to_string())]), ButtonKind::Danger).enabled(!sel.is_empty()),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, sel: &[String], _: &str, _: &App) -> Step {
        match act {
            "reload" => Step::Reload,
            "kill" if !sel.is_empty() => Step::Call { channel: "ccm:diskram-kill", args: vec![kill_args(&self.procs, sel)] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) if bool_of(v, "ok") => {
                Step::Seq(vec![Step::Note(t_args(cx, "res.procs.killed", &[("count", format!("{:.0}", num_of(v, "killed").unwrap_or(0.0)))])), Step::Reload])
            }
            Ok(v) => Step::Note(t_args(cx, "res.procs.failed", &[("error", str_of(v, "error").unwrap_or("failed").to_owned())])),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "res.procs.emptyTitle"), t(cx, "res.procs.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kill_sends_only_selected_unlocked_with_start() {
        let v = json!({ "procs": [{ "pid": 10, "start": "s1", "name": "node", "ramBytes": 5 }, { "pid": 11, "start": "s2", "name": "orrery", "ramBytes": 9, "lock": "self" }] });
        let p = parse_procs(&v);
        assert_eq!(kill_args(&p, &["10".into(), "11".into()]), json!({ "targets": [{ "pid": 10, "start": "s1" }] }));
    }
}
