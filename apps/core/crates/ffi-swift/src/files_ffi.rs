use core_vm::diff::{text_diff, LineType, TEXT_DIFF_CONTEXT};
use core_vm::explorer::menu::{explorer_key, explorer_menu, ExplorerKey, ExplorerMenuCtx, ExplorerMenuEntry, ExplorerMenuItem, KeyInput};
use core_vm::explorer::tree::TreeRow;
use core_vm::file_links::hover::is_secret_path;
use core_vm::json_tree::parse_tree;

const ENTRY_IDS: [&str; 4] = ["new-file", "new-folder", "rename", "trash"];

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ExplorerEntryItemDto {
    pub id: String,
    pub shortcut: Option<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ExplorerEntryKeyDto {
    Rename,
    Trash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum DraftRowKindDto {
    Hunk,
    Context,
    Added,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DraftDiffRowDto {
    pub kind: DraftRowKindDto,
    pub old_line: Option<i64>,
    pub new_line: Option<i64>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DraftDiffDto {
    pub identical: bool,
    pub rows: Vec<DraftDiffRowDto>,
}

fn collect(item: ExplorerMenuItem, out: &mut Vec<ExplorerEntryItemDto>) {
    if ENTRY_IDS.contains(&item.id.as_str()) {
        out.push(ExplorerEntryItemDto { id: item.id, shortcut: item.shortcut, disabled: item.disabled });
    }
    for child in item.children {
        collect(child, out);
    }
}

#[uniffi::export]
pub fn explorer_entry_menu(path: String, name: String, depth: u32, directory: bool, mac: bool) -> Vec<ExplorerEntryItemDto> {
    let row = TreeRow { path, name, directory, depth: depth as usize, ..Default::default() };
    let ctx = ExplorerMenuCtx { mac, ..Default::default() };
    let mut out = Vec::new();
    for entry in explorer_menu(&row, &ctx) {
        if let ExplorerMenuEntry::Item(item) = entry {
            collect(item, &mut out);
        }
    }
    out
}

#[uniffi::export]
pub fn explorer_entry_key(key: String, shift: bool, ctrl: bool, meta: bool, alt: bool, mac: bool) -> Option<ExplorerEntryKeyDto> {
    match explorer_key(&KeyInput { key: &key, shift, ctrl, meta, alt }, mac) {
        Some(ExplorerKey::Rename) => Some(ExplorerEntryKeyDto::Rename),
        Some(ExplorerKey::Trash) => Some(ExplorerEntryKeyDto::Trash),
        _ => None,
    }
}

#[uniffi::export]
pub fn editor_secret_path(path: String) -> bool {
    is_secret_path(&path)
}

#[uniffi::export]
pub fn editor_draft_diff(disk: String, draft: String) -> DraftDiffDto {
    let plain = |s: &str| s.replace("\r\n", "\n").replace('\r', "\n");
    let diff = text_diff(&plain(&disk), &plain(&draft), "file", TEXT_DIFF_CONTEXT);
    let mut rows = Vec::new();
    for hunk in diff.file.hunks {
        rows.push(DraftDiffRowDto { kind: DraftRowKindDto::Hunk, old_line: None, new_line: None, text: hunk.header });
        for line in hunk.lines {
            let kind = match line.kind {
                LineType::Add => DraftRowKindDto::Added,
                LineType::Del => DraftRowKindDto::Removed,
                LineType::Ctx => DraftRowKindDto::Context,
                LineType::Note => continue,
            };
            rows.push(DraftDiffRowDto { kind, old_line: line.old, new_line: line.new, text: line.text });
        }
    }
    DraftDiffDto { identical: diff.identical, rows }
}

#[uniffi::export]
pub fn editor_yaml_tree(text: String) -> Option<String> {
    parse_tree("yaml", &text).ok().and_then(|v| serde_json::to_string(&v).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_menu_and_keys_follow_the_shared_explorer_rules() {
        let items = explorer_entry_menu("/r/a.txt".into(), "a.txt".into(), 1, false, true);
        assert_eq!(items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ENTRY_IDS);
        assert_eq!(items[3].shortcut.as_deref(), Some("⌘⌫"));
        assert!(explorer_entry_menu("/r".into(), "r".into(), 0, true, true)[2].disabled);
        assert_eq!(explorer_entry_key("Backspace".into(), false, false, true, false, true), Some(ExplorerEntryKeyDto::Trash));
        assert_eq!(explorer_entry_key("F6".into(), true, false, false, false, true), Some(ExplorerEntryKeyDto::Rename));
        assert_eq!(explorer_entry_key("Backspace".into(), false, false, false, false, true), None);
    }

    #[test]
    fn draft_diff_marks_both_sides_and_ignores_line_endings() {
        assert!(editor_draft_diff("a\r\nb\r\n".into(), "a\nb\n".into()).identical);
        let d = editor_draft_diff("a\nb\n".into(), "a\nc\n".into());
        assert!(d.rows.iter().any(|r| r.kind == DraftRowKindDto::Added && r.text == "c"));
        assert!(d.rows.iter().any(|r| r.kind == DraftRowKindDto::Removed && r.text == "b"));
        assert!(editor_secret_path("/r/.env".into()));
    }

    #[test]
    fn yaml_becomes_ordered_json_and_bad_or_huge_input_is_refused() {
        assert_eq!(editor_yaml_tree("b: 1\na:\n  - x\n".into()).as_deref(), Some(r#"{"b":1,"a":["x"]}"#));
        assert_eq!(editor_yaml_tree("a: [1, 2".into()), None);
        assert_eq!(editor_yaml_tree("a".repeat(300 * 1024)), None);
    }
}
