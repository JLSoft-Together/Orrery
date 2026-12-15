use super::clean::{done_note, label_of};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::format_size;
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

fn err_note(v: &Value, cx: &App) -> Option<Step> {
    let e = str_of(v, "error").or(str_of(v, "code"))?;
    Some(Step::Note(t_args(cx, "disk.tools.failed", &[("error", e.to_owned())])))
}

fn reply_or_note<'a>(reply: &'a Reply, cx: &App) -> Result<&'a Value, Step> {
    match reply {
        Ok(Value::Null) => Err(Step::Note(t_args(cx, "disk.tools.failed", &[("error", "unknown".to_owned())]))),
        Ok(v) => Ok(v),
        Err(e) => Err(Step::Note(t_args(cx, e.key(), &[("detail", e.detail())]))),
    }
}

#[derive(Default)]
pub struct AppsSheet {
    pub apps: Vec<Value>,
    pub left: Option<(String, Vec<(String, f64)>)>,
    pub left_id: String,
    pub tab: &'static str,
}

impl AppsSheet {
    pub fn new() -> AppsSheet {
        AppsSheet { tab: "apps", ..Default::default() }
    }
}

impl SheetModel for AppsSheet {
    fn id(&self) -> &'static str {
        "apps"
    }
    fn icon(&self) -> Icon {
        Icon::Grid
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "disk.apps.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        (self.tab == "apps").then(|| ("ccm:diskapps-list", Vec::new()))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if !v.is_null() {
            self.apps = list_of(v, "apps").to_vec();
            self.apps.sort_by(|a, b| num_of(b, "size").unwrap_or(0.0).total_cmp(&num_of(a, "size").unwrap_or(0.0)));
        }
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        let mut v = vec![("apps", t(cx, "disk.apps.list"))];
        if let Some((name, _)) = &self.left {
            v.push(("left", t_args(cx, "disk.apps.leftOf", &[("name", name.clone())])));
        }
        v
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, if self.tab == "apps" { "disk.apps.hint" } else { "disk.tools.safe" }))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        if self.tab == "left" {
            return self
                .left
                .as_ref()
                .map(|(_, items)| {
                    items.iter().map(|(p, s)| SheetRow { id: p.clone(), title: p.clone(), meta: Some(format_size(Some(*s))), selectable: true, ..Default::default() }).collect()
                })
                .unwrap_or_default();
        }
        self.apps
            .iter()
            .filter_map(|a| {
                let id = str_of(a, "id")?.to_owned();
                let blocked = bool_of(a, "blocked");
                Some(SheetRow {
                    id,
                    title: str_of(a, "name").unwrap_or("").to_owned(),
                    detail: Some([str_of(a, "publisher"), str_of(a, "version")].into_iter().flatten().collect::<Vec<_>>().join(" ")),
                    meta: Some(format_size(num_of(a, "size"))),
                    badge: blocked.then(|| t(cx, "disk.apps.system")),
                    actions: vec![
                        SheetAct::new("leftovers", t(cx, "disk.apps.leftovers"), ButtonKind::Ghost).enabled(!blocked),
                        SheetAct::new("uninstall", t(cx, "disk.apps.uninstall"), ButtonKind::Danger).enabled(!blocked && str_of(a, "uninstall").is_some()),
                    ],
                    ..Default::default()
                })
            })
            .collect()
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        if self.tab != "left" {
            return vec![SheetAct::new("reload", t(cx, "disk.tools.reload"), ButtonKind::Ghost).icon(Icon::Refresh)];
        }
        vec![
            SheetAct::new("delLeft", t_args(cx, "disk.tools.trash", &[("count", sel.len().to_string()), ("size", String::new())]), ButtonKind::Primary)
                .icon(Icon::Trash)
                .enabled(!sel.is_empty()),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, sel: &[String], _: &str, _: &App) -> Step {
        match (act, row) {
            ("reload", _) => Step::Reload,
            ("leftovers", Some(id)) => Step::Call { channel: "ccm:diskapps-leftovers", args: vec![json!({ "id": id })] },
            ("uninstall", Some(id)) => Step::Call { channel: "ccm:diskapps-uninstall", args: vec![json!({ "id": id })] },
            ("delLeft", _) if !sel.is_empty() => Step::Call { channel: "ccm:diskapps-delete", args: vec![json!({ "id": self.left_id, "paths": sel })] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply_or_note(reply, cx) {
            Ok(v) => v,
            Err(s) => return s,
        };
        match act {
            "leftovers" => {
                let id = str_of(v, "id").unwrap_or("").to_owned();
                let name = self.apps.iter().find(|a| str_of(a, "id") == Some(id.as_str())).and_then(|a| str_of(a, "name")).unwrap_or("").to_owned();
                let items = list_of(v, "items").iter().filter_map(|i| Some((str_of(i, "path")?.to_owned(), num_of(i, "size").unwrap_or(0.0)))).collect();
                self.left_id = id;
                self.left = Some((name, items));
                self.tab = "left";
                Step::Reload
            }
            "uninstall" => err_note(v, cx)
                .unwrap_or_else(|| Step::Seq(vec![Step::Note(t(cx, if str_of(v, "mode") == Some("started") { "disk.apps.started" } else { "disk.apps.trashed" })), Step::Reload])),
            _ => {
                let gone: Vec<String> = list_of(v, "done").iter().filter_map(|d| str_of(d, "path")).map(str::to_owned).collect();
                if let Some((_, items)) = &mut self.left {
                    items.retain(|i| !gone.contains(&i.0));
                }
                Step::Seq(vec![Step::Note(done_note(v, cx)), Step::Reload])
            }
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "disk.apps.emptyTitle"), t(cx, "disk.apps.emptyBody"))
    }
}

#[derive(Default)]
pub struct MoveSheet {
    pub cands: Vec<Value>,
    pub moves: Vec<Value>,
    pub volumes: Option<(String, Vec<Value>)>,
    pub plan: Option<Value>,
    pub tab: &'static str,
}

impl MoveSheet {
    pub fn new() -> MoveSheet {
        MoveSheet { tab: "cands", ..Default::default() }
    }
}

impl SheetModel for MoveSheet {
    fn id(&self) -> &'static str {
        "move"
    }
    fn icon(&self) -> Icon {
        Icon::Disk
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "disk.move.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        match self.tab {
            "cands" => Some(("ccm:diskmove-list", Vec::new())),
            "history" => Some(("ccm:diskmove-state", Vec::new())),
            _ => None,
        }
    }
    fn parse(&mut self, v: &Value) -> bool {
        match self.tab {
            "cands" if v.is_array() => self.cands = v.as_array().cloned().unwrap_or_default(),
            "history" if !v.is_null() => self.moves = list_of(v, "moves").to_vec(),
            _ => {}
        }
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        let mut v = vec![("cands", t(cx, "disk.move.cands"))];
        if self.volumes.is_some() {
            v.push(("vols", t(cx, "disk.move.vols")));
        }
        v.push(("history", t(cx, "disk.move.history")));
        v
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:diskmove-progress"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        let p = &ev.payload;
        let (b, all) = (num_of(p, "bytes").unwrap_or(0.0), num_of(p, "total").unwrap_or(0.0));
        Step::Progress((all > 0.0).then(|| (b / all) as f32), t_args(cx, "disk.move.phase", &[("phase", str_of(p, "phase").unwrap_or("").to_owned())]))
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        self.plan.as_ref().map_or_else(Vec::new, |p| {
            vec![
                (t(cx, "disk.move.size"), SharedString::from(format_size(num_of(p, "bytes")))),
                (t(cx, "disk.move.need"), SharedString::from(format_size(num_of(p, "need")))),
                (t(cx, "disk.move.free"), SharedString::from(format_size(num_of(p, "free")))),
            ]
        })
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.plan {
            Some(p) => t_args(cx, "disk.move.planned", &[("from", str_of(p, "source").unwrap_or("").to_owned()), ("to", str_of(p, "target").unwrap_or("").to_owned())]),
            None => t(cx, "disk.move.hint"),
        })
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        match self.tab {
            "vols" => self
                .volumes
                .as_ref()
                .map(|(_, vols)| {
                    vols.iter()
                        .filter_map(|v| {
                            let ok = bool_of(v, "ok");
                            Some(SheetRow {
                                id: str_of(v, "mount")?.to_owned(),
                                title: str_of(v, "label").or(str_of(v, "mount")).unwrap_or("").to_owned(),
                                meta: Some(t_args(cx, "disk.move.freeOf", &[("free", format_size(num_of(v, "free"))), ("total", format_size(num_of(v, "total")))]).to_string()),
                                status: (!ok).then(|| (Status::Error, SharedString::from(str_of(v, "reason").unwrap_or("").to_owned()))),
                                actions: vec![SheetAct::new("plan", t(cx, "disk.move.here"), ButtonKind::Secondary).enabled(ok)],
                                ..Default::default()
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            "history" => self
                .moves
                .iter()
                .filter_map(|m| {
                    let back = str_of(m, "state") == Some("back");
                    Some(SheetRow {
                        id: str_of(m, "id")?.to_owned(),
                        title: format!("{} > {}", str_of(m, "source").unwrap_or(""), str_of(m, "target").unwrap_or("")),
                        meta: Some(format_size(num_of(m, "bytes"))),
                        badge: back.then(|| t(cx, "disk.move.movedBack")),
                        actions: vec![SheetAct::new("back", t(cx, "disk.move.back"), ButtonKind::Secondary).enabled(!back)],
                        ..Default::default()
                    })
                })
                .collect(),
            _ => self
                .cands
                .iter()
                .filter_map(|c| {
                    let block = str_of(c, "block");
                    Some(SheetRow {
                        id: str_of(c, "id")?.to_owned(),
                        title: str_of(c, "path").unwrap_or("").to_owned(),
                        group: Some(label_of(str_of(c, "kind").unwrap_or("picked"))),
                        meta: Some(format_size(num_of(c, "size"))),
                        status: block.map(|b| (Status::Waiting, SharedString::from(b.to_owned()))),
                        actions: vec![SheetAct::new("vols", t(cx, "disk.move.choose"), ButtonKind::Secondary).enabled(block.is_none())],
                        ..Default::default()
                    })
                })
                .collect(),
        }
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("pick", t(cx, "disk.move.pick"), ButtonKind::Ghost).icon(Icon::Folder),
            SheetAct::new("cancel", t(cx, "disk.tools.cancel"), ButtonKind::Ghost),
            SheetAct::new("run", t(cx, "disk.move.run"), ButtonKind::Primary).enabled(self.plan.is_some()),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        match (act, row) {
            ("pick", _) => Step::Call { channel: "ccm:diskmove-pick", args: Vec::new() },
            ("cancel", _) => Step::Call { channel: "ccm:diskmove-cancel", args: Vec::new() },
            ("vols", Some(id)) => {
                self.volumes = Some((id.to_owned(), Vec::new()));
                self.plan = None;
                Step::Call { channel: "ccm:diskmove-volumes", args: vec![json!({ "candidate": id })] }
            }
            ("plan", Some(mount)) => {
                self.volumes.as_ref().map_or(Step::Nothing, |(c, _)| Step::Call { channel: "ccm:diskmove-plan", args: vec![json!({ "candidate": c, "volume": mount })] })
            }
            ("run", _) => {
                self.plan.as_ref().and_then(|p| str_of(p, "id")).map_or(Step::Nothing, |id| Step::Call { channel: "ccm:diskmove-run", args: vec![json!({ "plan": id })] })
            }
            ("back", Some(id)) => Step::Call { channel: "ccm:diskmove-back", args: vec![json!({ "move": id })] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply_or_note(reply, cx) {
            Ok(v) => v,
            Err(s) => return if act == "pick" { Step::Nothing } else { s },
        };
        match act {
            "vols" => {
                if let Some((_, vols)) = &mut self.volumes {
                    *vols = v.as_array().cloned().unwrap_or_default();
                }
                self.tab = "vols";
                Step::Reload
            }
            "plan" => err_note(v, cx).unwrap_or_else(|| {
                self.plan = Some(v["plan"].clone());
                Step::Note(t(cx, "disk.move.ready"))
            }),
            "run" | "back" if !bool_of(v, "ok") => {
                Step::Note(t_args(cx, "disk.tools.failed", &[("error", str_of(v, "error").unwrap_or(if bool_of(v, "cancelled") { "cancelled" } else { "failed" }).to_owned())]))
            }
            "run" | "back" => {
                self.plan = None;
                self.tab = "history";
                Step::Seq(vec![Step::Note(t(cx, if act == "run" { "disk.move.moved" } else { "disk.move.returned" })), Step::Reload])
            }
            "pick" => {
                if !v.is_null() {
                    self.cands.insert(0, v.clone());
                }
                Step::Nothing
            }
            _ => Step::Note(t(cx, "disk.tools.cancelled")),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "disk.move.emptyTitle"), t(cx, "disk.move.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_sheet_switches_tabs_by_stage() {
        let mut m = MoveSheet::new();
        assert_eq!(m.load().map(|l| l.0), Some("ccm:diskmove-list"));
        m.parse(&json!([{ "id": "c1", "path": "/big", "kind": "gradle", "size": 9 }]));
        assert_eq!(m.cands.len(), 1);
        m.set_tab("history");
        assert_eq!(m.load().map(|l| l.0), Some("ccm:diskmove-state"));
        m.parse(&json!({ "moves": [{ "id": "m1", "source": "/a", "target": "/b", "state": "moved" }], "pending": [], "running": null }));
        assert_eq!(m.moves.len(), 1);
    }
}
