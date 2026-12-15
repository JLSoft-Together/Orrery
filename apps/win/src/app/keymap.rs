use crate::features::changes::{CommitStaged, ToggleChangesSide, ToggleChangesWrap};
use crate::features::files::{FindInFile, ToggleSidePanel, ToggleWrap};
use crate::term::{Copy, Find, Paste};
use gpui::{KeyBinding, NoAction, OperatingSystem, actions};

actions!(
    orrery,
    [
        TogglePalette,
        Jump,
        NewSession,
        Inbox,
        ToggleView,
        NewShell,
        SplitRight,
        CloseTab,
        CycleTheme,
        Quit,
        OpenSettings,
        OpenChanges,
        OpenFiles,
        OpenOrbit,
        OpenUsage,
        ReopenClosed,
        PaneOverview,
        ToggleFocusMode,
        SwitchProject,
        ToggleCompact,
        CycleRailMode,
        FocusRail
    ]
);

pub const ROOT_CONTEXT: &str = "Orrery";
pub const TERMINAL_CONTEXT: &str = "Terminal";
pub const FILES_CONTEXT: &str = "Files";
pub const CHANGES_CONTEXT: &str = "Changes";

pub fn bindings() -> Vec<KeyBinding> {
    let root = Some(ROOT_CONTEXT);
    let term = Some(TERMINAL_CONTEXT);
    let mut v = vec![
        KeyBinding::new("ctrl-k", TogglePalette, root),
        KeyBinding::new("ctrl-k", NoAction, term),
        KeyBinding::new("ctrl-shift-k", TogglePalette, root),
        KeyBinding::new("ctrl-j", Jump, root),
        KeyBinding::new("ctrl-j", NoAction, term),
        KeyBinding::new("ctrl-shift-j", Jump, root),
        KeyBinding::new("ctrl-shift-n", NewSession, root),
        KeyBinding::new("ctrl-shift-i", Inbox, root),
        KeyBinding::new("ctrl-.", ToggleView, root),
        KeyBinding::new("ctrl-alt-t", NewShell, root),
        KeyBinding::new("ctrl-shift-t", ReopenClosed, root),
        KeyBinding::new("ctrl-tab", PaneOverview, root),
        KeyBinding::new("ctrl-shift-enter", ToggleFocusMode, root),
        KeyBinding::new("ctrl-alt-p", SwitchProject, root),
        KeyBinding::new("ctrl-shift-m", ToggleCompact, root),
        KeyBinding::new("ctrl-shift-b", CycleRailMode, root),
        KeyBinding::new("ctrl-shift-r", FocusRail, root),
        KeyBinding::new("ctrl-shift-d", SplitRight, root),
        KeyBinding::new("ctrl-shift-w", CloseTab, root),
        KeyBinding::new("ctrl-shift-l", CycleTheme, root),
        KeyBinding::new("ctrl-shift-c", Copy, term),
        KeyBinding::new("ctrl-shift-v", Paste, term),
        KeyBinding::new("ctrl-shift-f", Find, term),
        KeyBinding::new("ctrl-,", OpenSettings, root),
        KeyBinding::new("ctrl-shift-g", OpenChanges, root),
        KeyBinding::new("ctrl-shift-e", OpenFiles, root),
        KeyBinding::new("ctrl-shift-o", OpenOrbit, root),
        KeyBinding::new("ctrl-shift-u", OpenUsage, root),
        KeyBinding::new("ctrl-f", FindInFile, Some(FILES_CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleSidePanel, Some(FILES_CONTEXT)),
        KeyBinding::new("alt-z", ToggleWrap, Some(FILES_CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleChangesSide, Some(CHANGES_CONTEXT)),
        KeyBinding::new("alt-z", ToggleChangesWrap, Some(CHANGES_CONTEXT)),
        KeyBinding::new("ctrl-enter", CommitStaged, Some(CHANGES_CONTEXT)),
    ];
    if cfg!(target_os = "macos") {
        v.extend([
            KeyBinding::new("cmd-k", TogglePalette, root),
            KeyBinding::new("cmd-j", Jump, root),
            KeyBinding::new("cmd-n", NewSession, root),
            KeyBinding::new("cmd-i", Inbox, root),
            KeyBinding::new("cmd-.", ToggleView, root),
            KeyBinding::new("cmd-t", NewShell, root),
            KeyBinding::new("cmd-shift-t", ReopenClosed, root),
            KeyBinding::new("cmd-shift-enter", ToggleFocusMode, root),
            KeyBinding::new("cmd-shift-m", ToggleCompact, root),
            KeyBinding::new("cmd-d", SplitRight, root),
            KeyBinding::new("cmd-w", CloseTab, root),
            KeyBinding::new("cmd-c", Copy, term),
            KeyBinding::new("cmd-v", Paste, term),
            KeyBinding::new("cmd-f", Find, term),
            KeyBinding::new("cmd-f", FindInFile, Some(FILES_CONTEXT)),
            KeyBinding::new("cmd-,", OpenSettings, root),
            KeyBinding::new("cmd-b", ToggleSidePanel, Some(FILES_CONTEXT)),
            KeyBinding::new("cmd-b", ToggleChangesSide, Some(CHANGES_CONTEXT)),
            KeyBinding::new("cmd-enter", CommitStaged, Some(CHANGES_CONTEXT)),
            KeyBinding::new("cmd-q", Quit, None),
        ]);
    }
    v
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutRow {
    pub key: String,
    pub keys: String,
    pub scope: &'static str,
}

pub fn action_key(name: &str) -> String {
    format!("keys.{}", name.rsplit("::").next().unwrap_or(name))
}

fn scope(b: &KeyBinding) -> &'static str {
    let p = b.predicate().map(|p| p.to_string()).unwrap_or_default();
    if p.contains(TERMINAL_CONTEXT) {
        "keys.scope.terminal"
    } else if p.contains(FILES_CONTEXT) {
        "keys.scope.files"
    } else if p.contains(CHANGES_CONTEXT) {
        "keys.scope.changes"
    } else {
        "keys.scope.app"
    }
}

pub fn shortcut_rows() -> Vec<ShortcutRow> {
    let os = if cfg!(target_os = "macos") { OperatingSystem::Mac } else { OperatingSystem::Windows };
    let mut rows: Vec<ShortcutRow> = Vec::new();
    for b in bindings().iter().filter(|b| !b.action().partial_eq(&NoAction)) {
        let keys = b.keystrokes().iter().map(|k| k.display(os).to_string()).collect::<Vec<_>>().join(" ");
        let (key, scope) = (action_key(b.action().name()), scope(b));
        match rows.iter_mut().find(|r| r.key == key && r.scope == scope) {
            Some(r) => {
                r.keys.push_str(", ");
                r.keys.push_str(&keys);
            }
            None => rows.push(ShortcutRow { key, keys, scope }),
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_keeps_ctrl_k_and_ctrl_j() {
        let b = bindings();
        let muted: Vec<_> = b.iter().filter(|k| k.action().partial_eq(&NoAction)).collect();
        assert_eq!(muted.len(), 2);
        assert!(b.iter().any(|k| k.action().partial_eq(&Jump)));
        assert!(b.iter().any(|k| k.action().partial_eq(&Copy)));
    }

    #[test]
    fn shortcut_rows_have_labels_in_both_locales() {
        let rows = shortcut_rows();
        assert!(rows.len() > 15);
        let read = |f: &str| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(f)).expect("i18n");
        let (en, vi) = (read("i18n/en.json"), read("i18n/vi.json"));
        for r in &rows {
            assert!(!r.keys.is_empty());
            for k in [r.key.as_str(), r.scope] {
                let q = format!("\"{k}\":");
                assert!(en.contains(&q) && vi.contains(&q), "missing {k}");
            }
        }
        assert!(rows.iter().any(|r| r.key == "keys.TogglePalette" && r.keys.contains('K')));
    }
}
