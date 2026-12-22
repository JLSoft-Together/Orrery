use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};

pub const NOTES_MAX: usize = 200_000;

pub fn safe_href(href: &str) -> Option<String> {
    let h = href.trim();
    let lower = h.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return Some(h.to_owned());
    }
    if lower.contains(':') && !h.starts_with('/') && !(h.len() > 2 && h.as_bytes()[1] == b':') {
        return None;
    }
    (!h.is_empty()).then(|| h.to_owned())
}

pub fn links_of(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find("](") {
        let after = &rest[i + 2..];
        let Some(end) = after.find(')') else { break };
        if let Some(h) = safe_href(&after[..end]) {
            out.push(h);
        }
        rest = &after[end + 1..];
    }
    for word in line.split_whitespace() {
        let w = word.trim_matches(|c: char| matches!(c, '<' | '>' | '(' | ')' | ',' | '.'));
        if (w.starts_with("https://") || w.starts_with("http://")) && !out.iter().any(|o| o == w) {
            out.push(w.to_owned());
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotesMode {
    View,
    Edit,
}

pub struct NotesSheet {
    pub root: String,
    pub lines: Vec<String>,
    pub mode: NotesMode,
    pub editing: Option<usize>,
    loaded: bool,
    mtime: Option<f64>,
}

impl NotesSheet {
    pub fn new(root: String) -> NotesSheet {
        NotesSheet { root, lines: Vec::new(), mode: NotesMode::View, editing: None, loaded: false, mtime: None }
    }

    pub fn text(&self) -> String {
        let mut s = self.lines.join("\n");
        if !s.is_empty() {
            s.push('\n');
        }
        s.chars().take(NOTES_MAX).collect()
    }

    fn save(&self) -> Step {
        let mut req = json!({ "root": self.root, "text": self.text() });
        if let Some(m) = self.mtime {
            req["expectedMtime"] = json!(m);
        }
        Step::Call { channel: "ccm:notes-write", args: vec![req] }
    }

    fn resolve(&self, href: &str) -> String {
        if href.starts_with("http") || std::path::Path::new(href).is_absolute() { href.to_owned() } else { format!("{}/{}", self.root.trim_end_matches(['/', '\\']), href) }
    }
}

impl SheetModel for NotesSheet {
    fn id(&self) -> &'static str {
        "notes"
    }
    fn icon(&self) -> Icon {
        Icon::Comment
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.notes.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        (!self.loaded).then(|| ("ccm:notes-read", vec![json!(self.root)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if !v.is_null() {
            self.loaded = bool_of(v, "ok");
            self.mtime = v.get("mtimeMs").and_then(Value::as_f64);
            self.lines = str_of(v, "text").map(|t| t.lines().map(str::to_owned).collect()).unwrap_or_default();
        }
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("view", t(cx, "agent.notes.view")), ("edit", t(cx, "agent.notes.edit"))]
    }
    fn tab(&self) -> &'static str {
        if self.mode == NotesMode::View { "view" } else { "edit" }
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.mode = if tab == "edit" { NotesMode::Edit } else { NotesMode::View };
        self.editing = None;
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "agent.notes.line"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, if self.mode == NotesMode::View { "agent.notes.viewHint" } else { "agent.notes.editHint" }))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, l)| self.mode == NotesMode::Edit || !l.trim().is_empty())
            .map(|(i, l)| {
                let actions = match self.mode {
                    NotesMode::View => links_of(l)
                        .into_iter()
                        .take(2)
                        .enumerate()
                        .map(|(j, _)| SheetAct::new(if j == 0 { "open0" } else { "open1" }, t(cx, "agent.notes.open"), ButtonKind::Ghost).icon(Icon::Link))
                        .collect(),
                    NotesMode::Edit => vec![
                        SheetAct::new("editLine", t(cx, "agent.notes.change"), ButtonKind::Ghost),
                        SheetAct::new("delLine", t(cx, "agent.notes.delete"), ButtonKind::Ghost).icon(Icon::Trash),
                    ],
                };
                SheetRow { id: i.to_string(), title: l.clone(), badge: (self.editing == Some(i)).then(|| t(cx, "agent.notes.editing")), actions, ..Default::default() }
            })
            .collect()
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let key = if self.editing.is_some() { "agent.notes.saveLine" } else { "agent.notes.addLine" };
        vec![SheetAct::new("enter", t(cx, key), ButtonKind::Primary).enabled(!field.trim().is_empty())]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], field: &str, _: &App) -> Step {
        let ix = row.and_then(|r| r.parse::<usize>().ok());
        match (act, ix) {
            ("open0" | "open1", Some(i)) => {
                let n = usize::from(act == "open1");
                self.lines.get(i).and_then(|l| links_of(l).get(n).cloned()).map_or(Step::Nothing, |h| Step::Open(self.resolve(&h)))
            }
            ("editLine", Some(i)) => {
                self.mode = NotesMode::Edit;
                self.editing = Some(i);
                Step::Field(self.lines.get(i).cloned().unwrap_or_default())
            }
            ("delLine", Some(i)) if i < self.lines.len() => {
                self.lines.remove(i);
                self.editing = None;
                self.save()
            }
            ("enter", _) if !field.trim().is_empty() => {
                let line = field.trim_end().to_owned();
                match self.editing.take() {
                    Some(i) if i < self.lines.len() => self.lines[i] = line,
                    _ => self.lines.push(line),
                }
                Step::Seq(vec![Step::Field(String::new()), self.save()])
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) if bool_of(v, "ok") => {
                self.mtime = v.get("mtimeMs").and_then(Value::as_f64);
                Step::Note(t(cx, "agent.notes.saved"))
            }
            Ok(v) if str_of(v, "error") == Some("conflict") => {
                self.loaded = false;
                Step::Seq(vec![Step::Note(t(cx, "agent.notes.conflict")), Step::Reload])
            }
            Ok(v) => Step::Note(t_args(cx, "agent.failed", &[("error", str_of(v, "error").unwrap_or("failed").to_owned())])),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.notes.emptyTitle"), t(cx, "agent.notes.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_block_odd_schemes() {
        assert_eq!(safe_href("javascript:alert(1)"), None);
        assert_eq!(safe_href("file:///etc/passwd"), None);
        assert_eq!(safe_href("https://x.dev").as_deref(), Some("https://x.dev"));
        assert_eq!(safe_href("docs/a.md").as_deref(), Some("docs/a.md"));
        assert_eq!(safe_href("C:\\x\\a.md").as_deref(), Some("C:\\x\\a.md"));
        assert_eq!(links_of("see [spec](docs/s.md) and https://a.b/c."), vec!["docs/s.md".to_owned(), "https://a.b/c".to_owned()]);
        assert!(links_of("[x](javascript:1)").is_empty());
    }

    #[gpui::test]
    fn edit_add_and_delete_save_whole_text(cx: &mut gpui::TestAppContext) {
        let mut n = NotesSheet::new("/r".into());
        n.parse(&json!({ "ok": true, "text": "a\nb\n" }));
        assert_eq!(n.load(), None);
        let step = cx.update(|cx| n.act("delLine", Some("0"), &[], "", cx));
        assert_eq!(step, Step::Call { channel: "ccm:notes-write", args: vec![json!({ "root": "/r", "text": "b\n" })] });
        let step = cx.update(|cx| n.act("enter", None, &[], "c ", cx));
        assert!(matches!(step, Step::Seq(_)));
        assert_eq!(n.text(), "b\nc\n");
    }

    #[gpui::test]
    fn saves_carry_the_mtime_they_read_and_a_conflict_reloads(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| crate::window::main_win::install_globals(&crate::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx));
        let mut n = NotesSheet::new("/r".into());
        n.parse(&json!({ "ok": true, "text": "a\nb\n", "mtimeMs": 5.0 }));
        let step = cx.update(|cx| n.act("delLine", Some("0"), &[], "", cx));
        assert_eq!(step, Step::Call { channel: "ccm:notes-write", args: vec![json!({ "root": "/r", "text": "b\n", "expectedMtime": 5.0 })] });
        let saved = cx.update(|cx| n.replied("delLine", &Ok(json!({ "ok": true, "mtimeMs": 6.0 })), cx));
        assert!(matches!(saved, Step::Note(_)));
        let step = cx.update(|cx| n.act("delLine", Some("0"), &[], "", cx));
        assert_eq!(step, Step::Call { channel: "ccm:notes-write", args: vec![json!({ "root": "/r", "text": "", "expectedMtime": 6.0 })] });
        let lost = cx.update(|cx| n.replied("delLine", &Ok(json!({ "ok": false, "error": "conflict" })), cx));
        assert!(matches!(&lost, Step::Seq(s) if matches!(s.as_slice(), [Step::Note(_), Step::Reload])));
        assert!(n.load().is_some());
    }
}
