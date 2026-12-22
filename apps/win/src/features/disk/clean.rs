use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::{count_text, format_size};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub path: String,
    pub size: f64,
    pub group: String,
    pub locked: bool,
    pub warn: bool,
}

pub fn parse_items(v: &Value) -> Vec<Item> {
    let mut items: Vec<Item> = list_of(v, "items")
        .iter()
        .filter_map(|i| {
            Some(Item {
                path: str_of(i, "path")?.to_owned(),
                size: num_of(i, "size").unwrap_or(0.0),
                group: str_of(i, "category").or(str_of(i, "group")).unwrap_or("other").to_owned(),
                locked: str_of(i, "locked").is_some() || bool_of(i, "hold"),
                warn: bool_of(i, "warn"),
            })
        })
        .collect();
    items.sort_by(|a, b| a.group.cmp(&b.group).then(b.size.total_cmp(&a.size)));
    items
}

pub fn label_of(id: &str) -> String {
    let s = id.replace(['-', '_'], " ");
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

pub fn delete_args(paths: &[String], permanent: bool) -> Value {
    if permanent { json!({ "paths": paths, "permanent": true }) } else { json!({ "paths": paths }) }
}

pub fn done_note(v: &Value, cx: &App) -> SharedString {
    if bool_of(v, "cancelled") {
        return t(cx, "disk.tools.cancelled");
    }
    t_args(cx, "disk.tools.freed", &[("size", format_size(num_of(v, "freed"))), ("done", list_of(v, "done").len().to_string()), ("failed", list_of(v, "failed").len().to_string())])
}

#[derive(Default)]
pub struct CleanSheet {
    pub cats: Vec<(String, bool)>,
    pub items: Vec<Item>,
    pub tab: &'static str,
    pub scanning: bool,
}

impl CleanSheet {
    pub fn new() -> CleanSheet {
        CleanSheet { tab: "cats", ..Default::default() }
    }

    fn sum(&self, sel: &[String]) -> f64 {
        self.items.iter().filter(|i| sel.contains(&i.path)).map(|i| i.size).sum()
    }
}

impl SheetModel for CleanSheet {
    fn id(&self) -> &'static str {
        "clean"
    }
    fn icon(&self) -> Icon {
        Icon::Trash
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "disk.clean.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        self.cats.is_empty().then(|| ("ccm:diskclean-categories", Vec::new()))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if let Some(a) = v.as_array() {
            self.cats = a.iter().filter_map(|c| Some((str_of(c, "id")?.to_owned(), bool_of(c, "preselect")))).collect();
        }
        false
    }
    fn preselect(&self) -> Vec<String> {
        self.cats.iter().filter(|c| c.1).map(|c| c.0.clone()).collect()
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("cats", t(cx, "disk.clean.cats")), ("results", t_args(cx, "disk.clean.results", &[("count", self.items.len().to_string())]))]
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:diskclean-progress"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        let p = &ev.payload;
        let label = t_args(
            cx,
            "disk.clean.progress",
            &[("cat", label_of(str_of(p, "category").unwrap_or(""))), ("count", count_text(num_of(p, "count").unwrap_or(0.0))), ("size", format_size(num_of(p, "bytes")))],
        );
        Step::Progress(None, label)
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, if self.tab == "cats" { "disk.clean.hint" } else { "disk.tools.safe" }))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        if self.tab == "cats" {
            return self
                .cats
                .iter()
                .map(|(id, pre)| SheetRow { id: id.clone(), title: label_of(id), badge: pre.then(|| t(cx, "disk.clean.suggested")), selectable: true, ..Default::default() })
                .collect();
        }
        self.items
            .iter()
            .map(|i| SheetRow {
                id: i.path.clone(),
                title: i.path.clone(),
                meta: Some(format_size(Some(i.size))),
                group: Some(label_of(&i.group)),
                status: if i.locked {
                    Some((Status::Waiting, t(cx, "disk.clean.locked")))
                } else if i.warn {
                    Some((Status::Waiting, t(cx, "disk.clean.warn")))
                } else {
                    None
                },
                selectable: !i.locked,
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        if self.tab == "cats" {
            let mut v = Vec::new();
            if self.scanning {
                v.push(SheetAct::new("cancel", t(cx, "disk.tools.cancel"), ButtonKind::Ghost));
            }
            v.push(
                SheetAct::new("scan", t_args(cx, "disk.clean.scan", &[("count", sel.len().to_string())]), ButtonKind::Primary)
                    .icon(Icon::Search)
                    .enabled(!sel.is_empty() && !self.scanning),
            );
            return v;
        }
        let size = format_size(Some(self.sum(sel)));
        vec![
            SheetAct::new("permanent", t(cx, "disk.tools.permanent"), ButtonKind::Danger).enabled(!sel.is_empty()),
            SheetAct::new("trash", t_args(cx, "disk.tools.trash", &[("count", sel.len().to_string()), ("size", size)]), ButtonKind::Primary)
                .icon(Icon::Trash)
                .enabled(!sel.is_empty()),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, sel: &[String], _: &str, _: &App) -> Step {
        match act {
            "scan" if !sel.is_empty() => {
                self.scanning = true;
                Step::Call { channel: "ccm:diskclean-scan", args: vec![json!({ "ids": sel })] }
            }
            "cancel" => Step::Call { channel: "ccm:diskclean-cancel", args: Vec::new() },
            "trash" | "permanent" if !sel.is_empty() => Step::Call { channel: "ccm:diskclean-delete", args: vec![delete_args(sel, act == "permanent")] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => {
                self.scanning = false;
                return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())]));
            }
        };
        match act {
            "scan" => {
                self.scanning = false;
                if bool_of(v, "busy") {
                    return Step::Note(t(cx, "disk.tools.busy"));
                }
                self.items = parse_items(v);
                self.tab = "results";
                Step::Seq(vec![Step::Progress(Some(1.0), t_args(cx, "disk.clean.found", &[("count", self.items.len().to_string())])), Step::Reload])
            }
            "cancel" => {
                self.scanning = false;
                Step::Note(t(cx, "disk.tools.cancelled"))
            }
            _ => {
                let gone: Vec<String> = list_of(v, "done").iter().filter_map(|d| str_of(d, "path")).map(str::to_owned).collect();
                self.items.retain(|i| !gone.contains(&i.path));
                Step::Seq(vec![Step::Note(done_note(v, cx)), Step::Reload])
            }
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "disk.clean.emptyTitle"), t(cx, "disk.clean.emptyBody"))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DupeGroup {
    pub size: f64,
    pub files: Vec<(String, f64)>,
}

pub fn parse_groups(v: &Value) -> Vec<DupeGroup> {
    let mut g: Vec<DupeGroup> = list_of(v, "groups")
        .iter()
        .map(|g| {
            let mut files: Vec<(String, f64)> = list_of(g, "files").iter().filter_map(|f| Some((str_of(f, "path")?.to_owned(), num_of(f, "mtime").unwrap_or(0.0)))).collect();
            files.sort_by(|a, b| b.1.total_cmp(&a.1));
            DupeGroup { size: num_of(g, "size").unwrap_or(0.0), files }
        })
        .filter(|g| g.files.len() >= 2)
        .collect();
    g.sort_by(|a, b| (b.size * (b.files.len() - 1) as f64).total_cmp(&(a.size * (a.files.len() - 1) as f64)));
    g
}

#[derive(Default)]
pub struct DupesSheet {
    pub groups: Vec<DupeGroup>,
    pub running: bool,
    pub wasted: Option<f64>,
}

impl DupesSheet {
    pub fn extra_paths(&self) -> Vec<String> {
        self.groups.iter().flat_map(|g| g.files.iter().skip(1).map(|f| f.0.clone())).collect()
    }
}

impl SheetModel for DupesSheet {
    fn id(&self) -> &'static str {
        "dupes"
    }
    fn icon(&self) -> Icon {
        Icon::Copy
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "disk.dupes.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        None
    }
    fn parse(&mut self, _: &Value) -> bool {
        false
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:diskmap-dupes-progress", "ccm:diskmap-dupes-done"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        let p = &ev.payload;
        if ev.name == "ccm:diskmap-dupes-done" {
            self.running = false;
            if let Some(e) = str_of(p, "error") {
                return Step::Note(t_args(cx, "disk.tools.failed", &[("error", e.to_owned())]));
            }
            self.groups = parse_groups(p);
            self.wasted = num_of(p, "wasted");
            return Step::Seq(vec![Step::Progress(Some(1.0), t_args(cx, "disk.dupes.found", &[("count", self.groups.len().to_string())])), Step::Reload]);
        }
        let (done, all) = (num_of(p, "filesDone").unwrap_or(0.0), num_of(p, "files").unwrap_or(0.0));
        let frac = (all > 0.0).then(|| (done / all) as f32);
        Step::Progress(
            frac,
            t_args(cx, "disk.dupes.progress", &[("stage", str_of(p, "stage").unwrap_or("").to_owned()), ("groups", count_text(num_of(p, "groups").unwrap_or(0.0)))]),
        )
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        self.wasted.map_or_else(Vec::new, |w| {
            vec![(t(cx, "disk.dupes.wasted"), SharedString::from(format_size(Some(w)))), (t(cx, "disk.dupes.groups"), SharedString::from(self.groups.len().to_string()))]
        })
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "disk.dupes.hint"))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        for (gi, g) in self.groups.iter().enumerate().take(500) {
            for (fi, (path, _)) in g.files.iter().enumerate() {
                rows.push(SheetRow {
                    id: path.clone(),
                    title: path.clone(),
                    meta: Some(format_size(Some(g.size))),
                    group: Some(
                        t_args(cx, "disk.dupes.group", &[("n", (gi + 1).to_string()), ("count", g.files.len().to_string()), ("size", format_size(Some(g.size)))]).to_string(),
                    ),
                    badge: (fi == 0).then(|| t(cx, "disk.dupes.keep")),
                    selectable: fi > 0,
                    ..Default::default()
                });
            }
        }
        rows
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new(if self.running { "cancel" } else { "start" }, t(cx, if self.running { "disk.tools.cancel" } else { "disk.dupes.start" }), ButtonKind::Secondary),
            SheetAct::new("trash", t_args(cx, "disk.tools.trash", &[("count", sel.len().to_string()), ("size", String::new())]), ButtonKind::Primary)
                .icon(Icon::Trash)
                .enabled(!sel.is_empty()),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, sel: &[String], _: &str, _: &App) -> Step {
        match act {
            "start" => {
                self.running = true;
                Step::Call { channel: "ccm:diskmap-dupes", args: vec![json!({ "level": "balanced" })] }
            }
            "cancel" => Step::Call { channel: "ccm:diskmap-dupes-cancel", args: Vec::new() },
            "trash" if !sel.is_empty() => Step::Call { channel: "ccm:diskmap-delete", args: vec![delete_args(sel, false)] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => {
                self.running = false;
                return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())]));
            }
        };
        match act {
            "start" if !bool_of(v, "started") => {
                self.running = false;
                let e = str_of(v, "error").unwrap_or("failed");
                Step::Note(t(cx, if e == "not-indexed" { "disk.dupes.notIndexed" } else { "disk.tools.busy" }))
            }
            "start" => Step::Progress(None, t(cx, "disk.dupes.running")),
            "cancel" => {
                self.running = false;
                Step::Note(t(cx, "disk.tools.cancelled"))
            }
            _ => {
                let gone: Vec<String> = list_of(v, "done").iter().filter_map(|d| str_of(d, "path")).map(str::to_owned).collect();
                for g in &mut self.groups {
                    g.files.retain(|f| !gone.contains(&f.0));
                }
                self.groups.retain(|g| g.files.len() >= 2);
                Step::Seq(vec![Step::Note(done_note(v, cx)), Step::Reload])
            }
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "disk.dupes.emptyTitle"), t(cx, "disk.dupes.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_items_sort_and_lock() {
        let items = parse_items(
            &json!({ "items": [{ "path": "/a", "size": 10, "category": "npm" }, { "path": "/b", "size": 99, "category": "npm", "locked": "pid 3" }, { "path": "/c", "size": 5, "category": "gradle" }] }),
        );
        assert_eq!(items.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), vec!["/c", "/b", "/a"]);
        assert!(items[1].locked);
        assert_eq!(label_of("dev-cache"), "Dev cache");
        assert_eq!(delete_args(&["/x".into()], false), json!({ "paths": ["/x"] }));
        assert_eq!(delete_args(&["/x".into()], true)["permanent"], true);
    }

    #[test]
    fn dupes_keep_newest_and_rank_by_waste() {
        let g = parse_groups(&json!({ "groups": [
            { "size": 10, "files": [{ "path": "/old", "mtime": 1 }, { "path": "/new", "mtime": 9 }] },
            { "size": 100, "files": [{ "path": "/x", "mtime": 1 }, { "path": "/y", "mtime": 2 }, { "path": "/z", "mtime": 3 }] },
            { "size": 5, "files": [{ "path": "/solo", "mtime": 1 }] }
        ] }));
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].files[0].0, "/z");
        let s = DupesSheet { groups: g, ..Default::default() };
        assert_eq!(s.extra_paths(), vec!["/y", "/x", "/old"]);
    }
}
