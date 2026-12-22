use crate::vm::channels::{Channels, Reply};
use core_vm::editor::edit_block::{DiskChange, EditBlock, ViewInfo, disk_change_action, edit_block};
use core_vm::editor::outline::OutlineItem;
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiskView {
    pub kind: String,
    pub text: String,
    pub size: f64,
    pub mtime_ms: f64,
    pub invalid_utf8: bool,
}

pub fn parse_view(v: &Value) -> Option<DiskView> {
    let kind = v.get("kind")?.as_str()?.to_owned();
    let num = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    Some(DiskView {
        kind,
        text: v.get("text").and_then(Value::as_str).unwrap_or_default().to_owned(),
        size: num("size"),
        mtime_ms: num("mtimeMs"),
        invalid_utf8: v.get("invalidUtf8").and_then(Value::as_bool).unwrap_or(false),
    })
}

pub fn read_disk(hub: &dyn Channels, path: &str) -> Option<DiskView> {
    hub.call("ccm:read-file", &[json!(path)]).ok().and_then(|v| parse_view(&v))
}

impl DiskView {
    pub fn info(&self) -> ViewInfo {
        ViewInfo { kind: self.kind.clone(), size: self.size, invalid_utf8: self.invalid_utf8, mtime_ms: self.mtime_ms }
    }

    pub fn is_text(&self) -> bool {
        self.kind == "text"
    }
}

pub fn block_of(view: Option<&DiskView>) -> Option<EditBlock> {
    let lines = view.map_or(0.0, |v| v.text.split('\n').count() as f64);
    edit_block(view.map(DiskView::info).as_ref(), lines, true)
}

pub fn block_key(b: EditBlock) -> &'static str {
    match b {
        EditBlock::Large => "files.edit.block.large",
        EditBlock::Lines => "files.edit.block.lines",
        EditBlock::Encoding => "files.edit.block.encoding",
        EditBlock::Kind => "files.edit.block.kind",
        EditBlock::Unavailable => "files.edit.block.unavailable",
    }
}

pub fn disk_action(next: Option<&DiskView>, known_mtime: f64, dirty: bool) -> DiskChange {
    disk_change_action(next.map(DiskView::info).as_ref(), Some(known_mtime), dirty)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SaveOutcome {
    Saved(f64),
    Conflict,
    Failed(&'static str),
}

pub fn save_args(path: &str, text: &str, expected_mtime: f64, auto: bool) -> Vec<Value> {
    let mut args = json!({"path": path, "text": text, "expectedMtime": expected_mtime});
    if auto {
        args["auto"] = Value::Bool(true);
    }
    vec![args]
}

pub fn recreate_args(path: &str, text: &str) -> Vec<Value> {
    vec![json!({"path": path, "text": text})]
}

pub fn minimap_of(text: &str) -> Vec<crate::ui::kit::MinimapRow> {
    use crate::ui::kit::{MinimapRow, MinimapTone};
    text.split('\n').map(|l| MinimapRow::of_line(l, MinimapTone::Plain)).collect()
}

pub fn save_outcome(reply: &Reply) -> SaveOutcome {
    let Ok(v) = reply else { return SaveOutcome::Failed("files.edit.err.failed") };
    if v.get("ok") == Some(&Value::Bool(true)) {
        return SaveOutcome::Saved(v.get("mtimeMs").and_then(Value::as_f64).unwrap_or(0.0));
    }
    SaveOutcome::Failed(match v.get("error").and_then(Value::as_str) {
        Some("conflict") => return SaveOutcome::Conflict,
        Some("denied") => "files.edit.err.denied",
        Some("missing") => "files.edit.err.missing",
        Some("too-large") => "files.edit.err.large",
        Some("encoding") => "files.edit.err.encoding",
        Some("busy") => "files.edit.err.busy",
        _ => "files.edit.err.failed",
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum EditNote {
    Conflict(f64),
    Failed(&'static str),
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Confirm {
    Reload,
    Keep(f64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leave {
    Close,
    Tab,
    Open(String, Option<usize>),
}

pub fn grammar_of(path: &str) -> Option<&'static str> {
    let ext = crate::vm::file_view::ext_of(path);
    Some(match ext.as_str() {
        "js" | "mjs" | "cjs" => "javascript",
        "jsx" => "jsx",
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "tsx",
        "vue" => "vue",
        "svelte" => "svelte",
        "py" | "pyw" => "python",
        "java" => "java",
        "kt" | "kts" => "kotlin",
        "dart" => "dart",
        "cs" => "csharp",
        "swift" => "swift",
        "go" => "go",
        "rs" => "rust",
        "gradle" | "groovy" => "groovy",
        "scala" => "scala",
        "css" => "css",
        "scss" => "scss",
        "less" => "less",
        "yml" | "yaml" => "yaml",
        "md" | "markdown" | "mdown" => "markdown",
        "json" | "jsonc" => "json",
        _ => return None,
    })
}

pub fn outline_of(path: &str, text: &str) -> Option<Vec<OutlineItem>> {
    core_vm::editor::outline::outline(text, grammar_of(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(v: Value) -> Option<DiskView> {
        parse_view(&v)
    }

    #[test]
    fn view_parses_the_read_reply() {
        let v = view(json!({"kind": "text", "text": "a\nb", "size": 3, "mtimeMs": 12.5, "bom": true, "eol": "crlf"})).expect("view");
        assert_eq!((v.kind.as_str(), v.text.as_str(), v.size, v.mtime_ms, v.invalid_utf8), ("text", "a\nb", 3.0, 12.5, false));
        assert!(view(Value::Null).is_none());
        assert!(view(json!({"text": "x"})).is_none());
    }

    #[test]
    fn edit_blocks_follow_core_rules() {
        let ok = view(json!({"kind": "text", "text": "a", "size": 1, "mtimeMs": 1})).expect("v");
        assert_eq!(block_of(Some(&ok)), None);
        let bad = view(json!({"kind": "text", "text": "\u{fffd}", "size": 3, "mtimeMs": 1, "invalidUtf8": true})).expect("v");
        assert_eq!(block_of(Some(&bad)), Some(EditBlock::Encoding));
        let big = view(json!({"kind": "text", "text": "a", "size": 3_000_000, "mtimeMs": 1})).expect("v");
        assert_eq!(block_of(Some(&big)), Some(EditBlock::Large));
        let many = DiskView { kind: "text".into(), text: "a\n".repeat(50_001), size: 10.0, mtime_ms: 1.0, invalid_utf8: false };
        assert_eq!(block_of(Some(&many)), Some(EditBlock::Lines));
        let img = view(json!({"kind": "image", "size": 3, "mtimeMs": 1})).expect("v");
        assert_eq!(block_of(Some(&img)), Some(EditBlock::Kind));
        assert_eq!(block_of(None), Some(EditBlock::Kind));
        assert_eq!(block_key(EditBlock::Encoding), "files.edit.block.encoding");
    }

    #[test]
    fn disk_changes_pick_ignore_reload_conflict() {
        let same = view(json!({"kind": "text", "text": "a", "size": 1, "mtimeMs": 10})).expect("v");
        let newer = view(json!({"kind": "text", "text": "b", "size": 1, "mtimeMs": 99})).expect("v");
        assert_eq!(disk_action(Some(&same), 10.0, true), DiskChange::Ignore);
        assert_eq!(disk_action(Some(&newer), 10.0, false), DiskChange::Reload);
        assert_eq!(disk_action(Some(&newer), 10.0, true), DiskChange::Conflict);
        assert_eq!(disk_action(None, 10.0, true), DiskChange::Ignore);
    }

    #[test]
    fn save_replies_map_to_outcomes() {
        assert_eq!(save_outcome(&Ok(json!({"ok": true, "path": "/a", "mtimeMs": 7.0, "size": 1}))), SaveOutcome::Saved(7.0));
        assert_eq!(save_outcome(&Ok(json!({"ok": false, "error": "conflict"}))), SaveOutcome::Conflict);
        assert_eq!(save_outcome(&Ok(json!({"ok": false, "error": "denied"}))), SaveOutcome::Failed("files.edit.err.denied"));
        assert_eq!(save_outcome(&Ok(json!({"ok": false, "error": "encoding"}))), SaveOutcome::Failed("files.edit.err.encoding"));
        assert_eq!(save_outcome(&Ok(json!({"ok": false, "error": "busy"}))), SaveOutcome::Failed("files.edit.err.busy"));
        assert_eq!(save_outcome(&Ok(json!({"ok": false}))), SaveOutcome::Failed("files.edit.err.failed"));
        assert_eq!(save_outcome(&Err(crate::vm::channels::ChannelError::Offline)), SaveOutcome::Failed("files.edit.err.failed"));
        let args = save_args("/r/a.rs", "x", 5.0, false);
        assert_eq!(args[0]["expectedMtime"], json!(5.0));
        assert_eq!(args[0]["path"], json!("/r/a.rs"));
    }

    #[test]
    fn grammar_and_outline_follow_the_extension() {
        assert_eq!(grammar_of("/r/a.RS"), Some("rust"));
        assert_eq!(grammar_of("/r/a.kts"), Some("kotlin"));
        assert_eq!(grammar_of("/r/a.txt"), None);
        let items = outline_of("/r/a.rs", "pub struct A;\nfn main() {}\n").expect("items");
        assert!(items.iter().any(|i| i.name == "main" && i.line == 2));
        assert!(outline_of("/r/a.txt", "x").is_none());
        let md = outline_of("/r/a.md", "# T\n## S\n").expect("md");
        assert_eq!(md.iter().map(|i| i.depth).collect::<Vec<_>>(), [0, 1]);
    }
}
