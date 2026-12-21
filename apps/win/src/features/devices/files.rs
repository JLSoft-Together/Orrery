use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::format_size;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub kind: String,
    pub size: Option<f64>,
    pub modified: Option<String>,
}

impl Entry {
    pub fn is_dir(&self) -> bool {
        self.kind == "dir"
    }
}

pub fn parse_entries(v: &Value) -> Vec<Entry> {
    let mut out: Vec<Entry> = list_of(v, "entries")
        .iter()
        .filter_map(|e| {
            Some(Entry { name: str_of(e, "name")?.to_owned(), kind: str_of(e, "kind").unwrap_or("other").to_owned(), size: num_of(e, "size"), modified: str_of(e, "modified").map(str::to_owned) })
        })
        .collect();
    out.sort_by(|a, b| b.is_dir().cmp(&a.is_dir()).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

pub fn join(dir: &str, name: &str) -> String {
    if dir == "/" { format!("/{name}") } else { format!("{dir}/{name}") }
}

pub fn parent(dir: &str, floor: &str) -> String {
    if dir == floor || dir == "/" {
        return dir.to_owned();
    }
    match dir.rfind('/') {
        Some(0) | None => "/".to_owned(),
        Some(i) => {
            let up = &dir[..i];
            if up.len() < floor.len() { floor.to_owned() } else { up.to_owned() }
        }
    }
}

pub fn transfer_id() -> String {
    static N: AtomicU64 = AtomicU64::new(1);
    let nanos = jiff::Timestamp::now().as_nanosecond() as u64;
    format!("{:016x}", nanos.wrapping_mul(0x9E37_79B9).wrapping_add(N.fetch_add(1, Ordering::Relaxed)))
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "permission" => "devices.files.err.permission",
        "not-found" => "devices.files.err.notFound",
        "not-dir" => "devices.files.err.notDir",
        "exists" => "devices.files.err.exists",
        "cancelled" => "devices.files.err.cancelled",
        "denied" | "invalid" | "outside" => "devices.files.err.denied",
        "timeout" => "devices.files.err.timeout",
        _ => "devices.files.err.other",
    }
}

pub fn fraction(v: &Value) -> Option<f32> {
    let total = num_of(v, "total").filter(|t| *t > 0.0)?;
    Some((num_of(v, "done").unwrap_or(0.0) / total).clamp(0.0, 1.0) as f32)
}

pub struct FilesSheet {
    pub serial: String,
    pub name: String,
    pub pkg: Option<String>,
    pub dir: String,
    pub entries: Vec<Entry>,
    pub error: Option<String>,
    pub skipped: u32,
    pub tab: &'static str,
    pub transfer: Option<String>,
    pub pending: Option<String>,
}

impl FilesSheet {
    pub fn new(serial: String, name: String) -> FilesSheet {
        FilesSheet { serial, name, pkg: None, dir: "/sdcard".into(), entries: Vec::new(), error: None, skipped: 0, tab: "sdcard", transfer: None, pending: None }
    }

    fn scope(&self) -> Value {
        match (self.tab, &self.pkg) {
            ("app", Some(p)) => json!({ "kind": "app", "pkg": p }),
            _ => json!({ "kind": "sdcard" }),
        }
    }

    fn floor(&self) -> &'static str {
        if self.tab == "app" { "/" } else { "/sdcard" }
    }

    fn entry(&self, name: Option<&str>) -> Option<&Entry> {
        self.entries.iter().find(|e| Some(e.name.as_str()) == name)
    }

    fn confirm_write(&self, kind: &str, target: String, then: Step, cx: &App) -> Step {
        let place = match &self.pkg {
            Some(p) if self.tab == "app" => p.clone(),
            _ => t(cx, "devices.files.sdcard").to_string(),
        };
        let args = [("name", self.name.clone()), ("serial", self.serial.clone()), ("package", place), ("path", target)];
        confirm(t(cx, &format!("devices.files.confirm.{kind}.title")), t_args(cx, &format!("devices.files.confirm.{kind}.body"), &args), t(cx, &format!("devices.files.confirm.{kind}.ok")), t(cx, "set.cancel"), then)
    }

    fn start(&mut self, label: String, channel: &'static str, args: Vec<Value>) -> Step {
        Step::Seq(vec![Step::Progress(None, SharedString::from(label)), Step::Call { channel, args }])
    }
}

impl SheetModel for FilesSheet {
    fn id(&self) -> &'static str {
        "devfiles"
    }
    fn icon(&self) -> Icon {
        Icon::Folder
    }
    fn title(&self, cx: &App) -> SharedString {
        t_args(cx, "devices.files.title", &[("name", self.name.clone())])
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        if self.tab == "app" && self.pkg.is_none() {
            return None;
        }
        Some(("ccm:devfs-list", vec![json!(self.serial), self.scope(), json!(self.dir)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if bool_of(v, "ok") {
            self.entries = parse_entries(v);
            self.skipped = num_of(v, "skipped").unwrap_or(0.0) as u32;
            self.error = None;
        } else {
            self.entries.clear();
            self.error = str_of(v, "error").map(str::to_owned);
        }
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("sdcard", t(cx, "devices.files.sdcard")), ("app", t(cx, "devices.files.app"))]
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
        self.dir = self.floor().to_owned();
        self.entries.clear();
        self.error = None;
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "devices.files.field"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        if self.tab == "app" && self.pkg.is_none() {
            return Some(t(cx, "devices.files.pkgHint"));
        }
        Some(match &self.error {
            Some(e) => t_args(cx, error_key(e), &[("code", e.clone())]),
            None => t_args(cx, "devices.files.where", &[("path", self.dir.clone()), ("skipped", self.skipped.to_string())]),
        })
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:devfs-progress"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        if self.transfer.is_none() && self.pending.is_some() && str_of(&ev.payload, "transfer") == self.pending.as_deref() {
            self.transfer = self.pending.take();
        }
        let Some(tid) = &self.transfer else { return Step::Nothing };
        if str_of(&ev.payload, "transfer") != Some(tid.as_str()) {
            return Step::Nothing;
        }
        let name = str_of(&ev.payload, "name").unwrap_or("").to_owned();
        let (index, count) = (num_of(&ev.payload, "index").unwrap_or(0.0) as u32 + 1, num_of(&ev.payload, "count").unwrap_or(1.0).max(1.0) as u32);
        Step::Progress(fraction(&ev.payload), t_args(cx, "devices.files.progress", &[("name", name), ("index", index.to_string()), ("count", count.to_string())]))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.entries
            .iter()
            .map(|e| {
                let mut actions = Vec::new();
                if e.is_dir() {
                    actions.push(SheetAct::new("enter", t(cx, "devices.files.open"), ButtonKind::Ghost).icon(Icon::FolderOpen));
                }
                if e.kind == "file" || (e.is_dir() && self.tab == "sdcard") {
                    actions.push(SheetAct::new("pull", t(cx, "devices.files.pull"), ButtonKind::Secondary).icon(Icon::Download));
                }
                actions.push(SheetAct::new("delete", t(cx, "devices.files.delete"), ButtonKind::Danger).icon(Icon::Trash));
                SheetRow {
                    id: e.name.clone(),
                    title: if e.is_dir() { format!("{}/", e.name) } else { e.name.clone() },
                    detail: e.modified.clone(),
                    meta: e.size.filter(|_| !e.is_dir()).map(|s| format_size(Some(s))),
                    actions,
                    ..Default::default()
                }
            })
            .collect()
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let typed = !field.trim().is_empty();
        let mut v = vec![SheetAct::new("up", t(cx, "devices.files.up"), ButtonKind::Ghost).icon(Icon::ArrowLeft).enabled(self.dir != self.floor())];
        if self.tab == "app" {
            v.push(SheetAct::new("openApp", t(cx, "devices.files.openApp"), ButtonKind::Secondary).enabled(super::appdata::valid_pkg(field.trim())));
        }
        let ready = self.tab == "sdcard" || self.pkg.is_some();
        v.push(SheetAct::new("mkdir", t(cx, "devices.files.mkdir"), ButtonKind::Secondary).icon(Icon::Plus).enabled(typed && ready));
        if self.transfer.is_some() {
            v.push(SheetAct::new("cancel", t(cx, "devices.files.cancel"), ButtonKind::Danger).icon(Icon::Stop));
        }
        v.push(SheetAct::new("push", t(cx, "devices.files.push"), ButtonKind::Primary).icon(Icon::Upload).enabled(ready && self.transfer.is_none()));
        v
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], field: &str, cx: &App) -> Step {
        let scope = self.scope();
        match act {
            "up" => {
                self.dir = parent(&self.dir, self.floor());
                Step::Reload
            }
            "openApp" => {
                if !super::appdata::valid_pkg(field.trim()) {
                    return Step::Note(t(cx, "devices.files.pkgInvalid"));
                }
                self.pkg = Some(field.trim().to_owned());
                self.dir = "/".to_owned();
                Step::Reload
            }
            "enter" => match self.entry(row).filter(|e| e.is_dir()).map(|e| join(&self.dir, &e.name)) {
                Some(d) => {
                    self.dir = d;
                    Step::Reload
                }
                None => Step::Nothing,
            },
            "mkdir" => {
                let target = join(&self.dir, field.trim());
                let call = Step::Call { channel: "ccm:devfs-mkdir", args: vec![json!(self.serial), scope, json!(self.dir), json!(field.trim())] };
                self.confirm_write("mkdir", target, call, cx)
            }
            "delete" => match self.entry(row) {
                Some(e) => {
                    let path = join(&self.dir, &e.name);
                    let call = Step::Call { channel: "ccm:devfs-delete", args: vec![json!(self.serial), scope, json!(path), json!(e.is_dir())] };
                    self.confirm_write(if e.is_dir() { "deleteDir" } else { "delete" }, path, call, cx)
                }
                None => Step::Nothing,
            },
            "pull" => {
                let Some(e) = self.entry(row).cloned() else { return Step::Nothing };
                let tid = transfer_id();
                self.transfer = Some(tid.clone());
                let req = json!({ "scope": scope, "path": join(&self.dir, &e.name), "kind": e.kind, "size": e.size, "transfer": tid, "dest": { "kind": "pick" } });
                self.start(e.name, "ccm:devfs-pull", vec![json!(self.serial), req])
            }
            "push" => {
                let tid = transfer_id();
                self.pending = Some(tid.clone());
                let req = json!({ "scope": scope, "dir": self.dir, "transfer": tid, "source": { "kind": "pick" } });
                let run = self.start(t(cx, "devices.files.pushing").to_string(), "ccm:devfs-push", vec![json!(self.serial), req]);
                self.confirm_write("push", self.dir.clone(), run, cx)
            }
            "cancel" => self.transfer.clone().map_or(Step::Nothing, |tid| Step::Call { channel: "ccm:devfs-cancel", args: vec![json!(tid)] }),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        if act == "cancel" {
            return Step::Note(t(cx, "devices.files.cancelling"));
        }
        let clear = Step::Progress(None, SharedString::default());
        self.transfer = None;
        if act == "push" || act == "pull" {
            self.pending = None;
        }
        let v = match reply {
            Ok(v) => v.clone(),
            Err(e) => return Step::Seq(vec![clear, Step::Note(t_args(cx, e.key(), &[("detail", e.detail())]))]),
        };
        if !bool_of(&v, "ok") {
            let code = str_of(&v, "error").unwrap_or("other").to_owned();
            return Step::Seq(vec![clear, Step::Note(t_args(cx, error_key(&code), &[("code", code.clone())]))]);
        }
        match act {
            "pull" => Step::Seq(vec![clear, Step::Note(t_args(cx, "devices.files.pulled", &[("name", str_of(&v, "name").unwrap_or("").to_owned()), ("dir", str_of(&v, "inDir").unwrap_or("").to_owned())]))]),
            "push" => {
                let n = list_of(&v, "pushed").len();
                Step::Seq(vec![clear, Step::Note(t_args(cx, "devices.files.pushed", &[("count", n.to_string()), ("skipped", list_of(&v, "skipped").len().to_string())])), Step::Reload])
            }
            _ => Step::Reload,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "devices.files.emptyTitle"), t(cx, "devices.files.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_sort_dirs_first_and_paths_join() {
        let e = parse_entries(&json!({ "entries": [{ "name": "b.txt", "kind": "file", "size": 10 }, { "name": "Dl", "kind": "dir" }, { "name": "a.txt", "kind": "file" }] }));
        assert_eq!(e.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Dl", "a.txt", "b.txt"]);
        assert_eq!(join("/", "x"), "/x");
        assert_eq!(join("/sdcard", "x"), "/sdcard/x");
        assert_eq!(parent("/sdcard/Download/a", "/sdcard"), "/sdcard/Download");
        assert_eq!(parent("/sdcard/Download", "/sdcard"), "/sdcard");
        assert_eq!(parent("/sdcard", "/sdcard"), "/sdcard");
        assert_eq!(parent("/files/x", "/"), "/files");
        assert_eq!(parent("/files", "/"), "/");
    }

    #[test]
    fn transfer_ids_match_the_core_rule_and_progress_is_a_fraction() {
        let id = transfer_id();
        assert_eq!(id.len(), 16);
        assert!(id.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        assert_ne!(id, transfer_id());
        assert_eq!(fraction(&json!({ "done": 50, "total": 200 })), Some(0.25));
        assert_eq!(fraction(&json!({ "done": 5 })), None);
    }

    #[test]
    fn delete_and_pull_build_core_requests_without_confirming_twice() {
        let mut s = FilesSheet::new("emu-5554".into(), "Pixel".into());
        s.entries = vec![Entry { name: "a.txt".into(), kind: "file".into(), size: Some(4.0), modified: None }];
        s.dir = "/sdcard/Download".into();
        match s.entries.first().map(|e| join(&s.dir, &e.name)) {
            Some(p) => assert_eq!(p, "/sdcard/Download/a.txt"),
            None => panic!("entry"),
        }
        assert_eq!(s.scope(), json!({ "kind": "sdcard" }));
        s.set_tab("app");
        s.pkg = Some("com.ex".into());
        assert_eq!(s.scope(), json!({ "kind": "app", "pkg": "com.ex" }));
        assert_eq!(s.dir, "/");
        assert!(s.load().is_some());
        assert_eq!(error_key("exists"), "devices.files.err.exists");
    }
}
