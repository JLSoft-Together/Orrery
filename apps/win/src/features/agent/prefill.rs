use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use gpui::{App, ClipboardEntry, SharedString};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const ATTACH_MAX: usize = 50;

pub fn quote_path(p: &str) -> String {
    if p.contains(char::is_whitespace) { format!("\"{p}\"") } else { p.to_owned() }
}

pub fn picked_paths(v: &Value) -> Vec<String> {
    let arr = v.as_array().map(Vec::as_slice).unwrap_or_else(|| list_of(v, "paths"));
    arr.iter().filter_map(|x| x.as_str().or_else(|| str_of(x, "path"))).map(str::to_owned).collect()
}

fn clipboard_files(cx: &App) -> Vec<String> {
    let Some(item) = cx.read_from_clipboard() else { return Vec::new() };
    item.entries()
        .iter()
        .filter_map(|e| match e {
            ClipboardEntry::ExternalPaths(p) => Some(p.paths().iter().map(|p| p.to_string_lossy().into_owned())),
            _ => None,
        })
        .flatten()
        .collect()
}

#[derive(Default)]
pub struct AttachSheet {
    pub items: Vec<String>,
    pub sent: BTreeSet<String>,
    pub dir: std::path::PathBuf,
}

impl AttachSheet {
    pub fn new(dir: std::path::PathBuf) -> AttachSheet {
        AttachSheet { dir, ..Default::default() }
    }

    pub fn add(&mut self, paths: Vec<String>) -> usize {
        let before = self.items.len();
        for p in paths {
            if self.items.len() < ATTACH_MAX && !self.items.contains(&p) {
                self.items.push(p);
            }
        }
        self.items.len() - before
    }

    pub fn insert_text(&self, sel: &[String]) -> String {
        let chosen: Vec<&String> = if sel.is_empty() { self.items.iter().collect() } else { self.items.iter().filter(|p| sel.contains(p)).collect() };
        chosen.iter().map(|p| quote_path(p)).collect::<Vec<_>>().join(" ")
    }

    fn added(&mut self, paths: Vec<String>, cx: &App) -> Step {
        Step::Note(t_args(cx, "agent.attach.added", &[("count", self.add(paths).to_string())]))
    }

    fn paste_image(&self, cx: &App) -> Option<String> {
        let item = cx.read_from_clipboard()?;
        let img = item.entries().iter().find_map(|e| match e {
            ClipboardEntry::Image(i) => Some(i.clone()),
            _ => None,
        })?;
        std::fs::create_dir_all(&self.dir).ok()?;
        let ext = format!("{:?}", img.format).to_ascii_lowercase();
        let path = self.dir.join(format!("paste-{}.{ext}", jiff::Timestamp::now().as_millisecond()));
        std::fs::write(&path, &img.bytes).ok()?;
        Some(path.to_string_lossy().into_owned())
    }
}

impl SheetModel for AttachSheet {
    fn id(&self) -> &'static str {
        "attach"
    }
    fn icon(&self) -> Icon {
        Icon::Upload
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.attach.title")
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        None
    }
    fn parse(&mut self, _: &Value) -> bool {
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "agent.attach.hint"))
    }
    fn files(&self) -> Option<&[String]> {
        Some(&self.items)
    }
    fn dropped(&mut self, paths: Vec<String>, cx: &App) -> Step {
        self.added(paths, cx)
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.items
            .iter()
            .map(|p| SheetRow {
                id: p.clone(),
                title: std::path::Path::new(p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| p.clone()),
                detail: Some(p.clone()),
                badge: self.sent.contains(p).then(|| t(cx, "agent.attach.sent")),
                selectable: true,
                actions: vec![SheetAct::new("remove", t(cx, "agent.attach.remove"), ButtonKind::Ghost).icon(Icon::Trash)],
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("pick", t(cx, "agent.attach.add"), ButtonKind::Secondary).icon(Icon::Plus),
            SheetAct::new("paste", t(cx, "agent.attach.paste"), ButtonKind::Secondary),
            SheetAct::new("clearSent", t(cx, "agent.attach.clearSent"), ButtonKind::Ghost).enabled(!self.sent.is_empty()),
            SheetAct::new("insert", t_args(cx, "agent.attach.insert", &[("count", if sel.is_empty() { self.items.len() } else { sel.len() }.to_string())]), ButtonKind::Primary)
                .icon(Icon::Send)
                .enabled(!self.items.is_empty()),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, sel: &[String], _: &str, cx: &App) -> Step {
        match (act, row) {
            ("remove", Some(p)) => {
                self.items.retain(|i| i != p);
                self.sent.remove(p);
                Step::Nothing
            }
            ("pick", _) => Step::Call { channel: "ccm:pick-files", args: Vec::new() },
            ("paste", _) => {
                let files = clipboard_files(cx);
                if !files.is_empty() {
                    return self.added(files, cx);
                }
                match self.paste_image(cx) {
                    Some(p) => {
                        self.add(vec![p]);
                        Step::Note(t(cx, "agent.attach.pasted"))
                    }
                    None => Step::Note(t(cx, "agent.attach.noImage")),
                }
            }
            ("clearSent", _) => {
                let sent = std::mem::take(&mut self.sent);
                self.items.retain(|p| !sent.contains(p));
                Step::Nothing
            }
            ("insert", _) if !self.items.is_empty() => {
                let text = self.insert_text(sel);
                let chosen: Vec<String> = if sel.is_empty() { self.items.clone() } else { sel.to_vec() };
                self.sent.extend(chosen);
                Step::Fill(text)
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) => self.added(picked_paths(v), cx),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.attach.emptyTitle"), t(cx, "agent.attach.emptyBody"))
    }
}

pub fn handoff_name(now: jiff::Zoned) -> String {
    format!(".planning/HANDOFF-{}.md", now.strftime("%Y-%m-%d-%H%M"))
}

pub struct CompactSheet {
    pub cwd: String,
    pub busy: bool,
    pub files: Vec<(String, i64, u64)>,
    pub name: String,
}

impl CompactSheet {
    pub fn new(cwd: String, busy: bool) -> CompactSheet {
        CompactSheet { cwd, busy, files: Vec::new(), name: handoff_name(jiff::Zoned::now()) }
    }
}

impl SheetModel for CompactSheet {
    fn id(&self) -> &'static str {
        "compact"
    }
    fn icon(&self) -> Icon {
        Icon::Undo
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.compact.title")
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:handoff-list", vec![json!(self.cwd)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.files = v
            .as_array()
            .map(|a| {
                a.iter().filter_map(|f| Some((str_of(f, "name")?.to_owned(), num_of(f, "modifiedAt").unwrap_or(0.0) as i64, num_of(f, "bytes").unwrap_or(0.0) as u64))).collect()
            })
            .unwrap_or_default();
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, if self.busy { "agent.compact.busy" } else { "agent.compact.hint" }))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.files
            .iter()
            .map(|(name, _, bytes)| SheetRow {
                id: name.clone(),
                title: name.clone(),
                meta: Some(format!("{:.1} KB", *bytes as f64 / 1024.0)),
                actions: vec![
                    SheetAct::new("preview", t(cx, "agent.compact.preview"), ButtonKind::Ghost),
                    SheetAct::new("resume", t(cx, "agent.compact.resume"), ButtonKind::Secondary).icon(Icon::Send),
                ],
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("slash", t(cx, "agent.compact.slash"), ButtonKind::Secondary).enabled(!self.busy),
            SheetAct::new("handoff", t(cx, "agent.compact.handoff"), ButtonKind::Primary).icon(Icon::Send).enabled(!self.busy),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        match (act, row) {
            ("handoff", _) => Step::Fill(t_args(cx, "agent.compact.prompt", &[("file", self.name.clone())]).to_string()),
            ("slash", _) => Step::Fill("/compact".into()),
            ("preview", Some(n)) => Step::Call { channel: "ccm:handoff-preview", args: vec![json!(self.cwd), json!(n)] },
            ("resume", Some(n)) => Step::Fill(t_args(cx, "agent.compact.resumeLine", &[("file", format!(".planning/{n}"))]).to_string()),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) if bool_of(v, "ok") => Step::Note(SharedString::from(list_of(v, "lines").iter().filter_map(Value::as_str).take(6).collect::<Vec<_>>().join("\n"))),
            Ok(_) => Step::Note(t(cx, "agent.compact.noPreview")),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.compact.emptyTitle"), t(cx, "agent.compact.emptyBody"))
    }
}

pub struct ResumeSheet {
    pub session: String,
    pub reset_at: Option<i64>,
    pub reset_label: String,
    pub scheduled: Option<String>,
    pub text: String,
}

impl SheetModel for ResumeSheet {
    fn id(&self) -> &'static str {
        "resume"
    }
    fn icon(&self) -> Icon {
        Icon::Clock
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.resume.title")
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        None
    }
    fn parse(&mut self, _: &Value) -> bool {
        false
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "agent.resume.text"))
    }
    fn field_init(&self) -> String {
        self.text.clone()
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.scheduled {
            Some(s) => t_args(cx, "agent.resume.scheduledAt", &[("time", s.clone())]),
            None if self.reset_at.is_some() => t_args(cx, "agent.resume.resetsAt", &[("time", self.reset_label.clone())]),
            None => t(cx, "agent.resume.noReset"),
        })
    }
    fn rows(&self, _: &App) -> Vec<SheetRow> {
        Vec::new()
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.resume.title"), t(cx, "agent.resume.body"))
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let has = !crate::vm::resume::clean_text(field).is_empty();
        vec![
            SheetAct::new("cancel", t(cx, "agent.resume.cancel"), ButtonKind::Ghost).enabled(self.scheduled.is_some()),
            SheetAct::new("now", t(cx, "agent.resume.now"), ButtonKind::Secondary).enabled(has),
            SheetAct::new("schedule", t(cx, "agent.resume.schedule"), ButtonKind::Primary).icon(Icon::Clock).enabled(has && self.reset_at.is_some()),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], field: &str, _: &App) -> Step {
        let text = crate::vm::resume::clean_text(field);
        match act {
            "now" if !text.is_empty() => Step::Seq(vec![Step::Fill(text), Step::Close]),
            "schedule" | "enter" if !text.is_empty() && self.reset_at.is_some() => Step::Seq(vec![Step::Event("resume.set", text), Step::Close]),
            "cancel" => Step::Seq(vec![Step::Event("resume.cancel", self.session.clone()), Step::Close]),
            _ => Step::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attach_quotes_and_caps() {
        let mut a = AttachSheet::default();
        assert_eq!(a.add(vec!["/a b.png".into(), "/c.png".into(), "/c.png".into()]), 2);
        assert_eq!(a.insert_text(&[]), "\"/a b.png\" /c.png");
        assert_eq!(a.insert_text(&["/c.png".into()]), "/c.png");
        assert_eq!(picked_paths(&json!(["/x"])), vec!["/x".to_owned()]);
        assert_eq!(picked_paths(&json!({ "paths": [{ "path": "/y" }] })), vec!["/y".to_owned()]);
        a.add((0..100).map(|i| format!("/f{i}")).collect());
        assert_eq!(a.items.len(), ATTACH_MAX);
    }

    #[test]
    fn handoff_file_name_has_time() {
        let z: jiff::Zoned = "2026-12-15T19:17:00+07:00[Asia/Ho_Chi_Minh]".parse().unwrap();
        assert_eq!(handoff_name(z), ".planning/HANDOFF-2026-12-15-1917.md");
    }
}
