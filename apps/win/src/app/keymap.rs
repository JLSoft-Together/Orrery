use crate::features::changes::{CommitStaged, ToggleChangesSide, ToggleChangesWrap, ToggleDiffOptions};
use crate::features::files::{FindInFile, ToggleSidePanel, ToggleWrap};
use crate::term::{Copy, Find, Paste};
use crate::ui::keymap::{WsNew, WsSplitRight};
use core_vm::shortcuts::Bindings;
use gpui::{App, KeyBinding, Keystroke, NoAction, OperatingSystem, actions};

actions!(orrery, [Jump, NewSession, Inbox, ToggleView, CycleTheme, Quit, OpenChanges, OpenOrbit, OpenUsage, ToggleCompact, CycleRailMode, FocusRail, ToggleSideRight]);

pub const ROOT_CONTEXT: &str = "Orrery";
pub const TERMINAL_CONTEXT: &str = "Terminal";
pub const FILES_CONTEXT: &str = "Files";
pub const CHANGES_CONTEXT: &str = "Changes";

pub fn is_mac() -> bool {
    cfg!(target_os = "macos")
}

pub fn legacy_bindings(mac: bool) -> Vec<KeyBinding> {
    let root = Some(ROOT_CONTEXT);
    let term = Some(TERMINAL_CONTEXT);
    let mut v = vec![
        KeyBinding::new("ctrl-j", Jump, root),
        KeyBinding::new("ctrl-j", NoAction, term),
        KeyBinding::new("ctrl-shift-j", Jump, root),
        KeyBinding::new("ctrl-shift-n", NewSession, root),
        KeyBinding::new("ctrl-shift-i", Inbox, root),
        KeyBinding::new("ctrl-alt-v", ToggleView, root),
        KeyBinding::new("ctrl-shift-m", ToggleCompact, root),
        KeyBinding::new("ctrl-shift-b", CycleRailMode, root),
        KeyBinding::new("ctrl-alt-b", ToggleSideRight, root),
        KeyBinding::new("ctrl-shift-r", FocusRail, root),
        KeyBinding::new("ctrl-shift-l", CycleTheme, root),
        KeyBinding::new("ctrl-shift-g", OpenChanges, root),
        KeyBinding::new("ctrl-shift-o", OpenOrbit, root),
        KeyBinding::new("ctrl-shift-u", OpenUsage, root),
        KeyBinding::new("ctrl-shift-c", Copy, term),
        KeyBinding::new("ctrl-shift-v", Paste, term),
        KeyBinding::new("ctrl-shift-f", Find, term),
        KeyBinding::new("ctrl-f", FindInFile, Some(FILES_CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleSidePanel, Some(FILES_CONTEXT)),
        KeyBinding::new("alt-z", ToggleWrap, Some(FILES_CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleChangesSide, Some(CHANGES_CONTEXT)),
        KeyBinding::new("alt-z", ToggleChangesWrap, Some(CHANGES_CONTEXT)),
        KeyBinding::new("ctrl-enter", CommitStaged, Some(CHANGES_CONTEXT)),
        KeyBinding::new("ctrl-shift-d", ToggleDiffOptions, Some(CHANGES_CONTEXT)),
    ];
    if !mac {
        v.extend([KeyBinding::new("ctrl-alt-t", WsNew, root), KeyBinding::new("ctrl-shift-d", WsSplitRight, root)]);
    } else {
        v.extend([
            KeyBinding::new("cmd-n", NewSession, root),
            KeyBinding::new("cmd-i", Inbox, root),
            KeyBinding::new("cmd-alt-v", ToggleView, root),
            KeyBinding::new("cmd-shift-m", ToggleCompact, root),
            KeyBinding::new("cmd-l", ToggleSideRight, root),
            KeyBinding::new("cmd-c", Copy, term),
            KeyBinding::new("cmd-v", Paste, term),
            KeyBinding::new("cmd-f", Find, term),
            KeyBinding::new("cmd-f", FindInFile, Some(FILES_CONTEXT)),
            KeyBinding::new("cmd-b", ToggleSidePanel, Some(FILES_CONTEXT)),
            KeyBinding::new("cmd-b", ToggleChangesSide, Some(CHANGES_CONTEXT)),
            KeyBinding::new("cmd-enter", CommitStaged, Some(CHANGES_CONTEXT)),
            KeyBinding::new("cmd-q", Quit, None),
        ]);
    }
    v
}

pub fn bindings(shortcuts: &Bindings, mac: bool, cx: &App) -> Vec<KeyBinding> {
    let mut v = crate::ui::keymap::key_bindings(shortcuts, mac, Some(ROOT_CONTEXT), cx);
    v.extend(legacy_bindings(mac));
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
    let mac = is_mac();
    let os = if mac { OperatingSystem::Mac } else { OperatingSystem::Windows };
    let shortcuts = Bindings::default();
    let mut rows: Vec<ShortcutRow> = Vec::new();
    for slot in core_vm::menu::SLOTS {
        let Some(stroke) = crate::ui::keymap::command_keystroke(&shortcuts, slot.command_id, mac) else { continue };
        let Ok(k) = Keystroke::parse_with_os(&stroke, os) else { continue };
        rows.push(ShortcutRow { key: format!("keys.cmd.{}", slot.command_id), keys: k.display(os).to_string(), scope: "keys.scope.app" });
    }
    for b in legacy_bindings(mac).iter().filter(|b| !b.action().partial_eq(&NoAction) && !b.action().name().starts_with("orrery_cmd::")) {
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
    use gpui::TestAppContext;
    use std::collections::HashSet;

    #[gpui::test]
    fn terminal_keeps_ctrl_k_and_ctrl_j(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let b = bindings(&Bindings::default(), false, cx);
            let muted = b.iter().filter(|k| k.action().partial_eq(&NoAction)).count();
            assert_eq!(muted, 1);
            assert!(b.iter().any(|k| k.action().partial_eq(&Jump)));
            assert!(b.iter().any(|k| k.action().partial_eq(&Copy)));
            let palette = b.iter().find(|k| k.action().partial_eq(&crate::ui::keymap::Palette)).expect("palette");
            let ctx = palette.predicate().map(|p| p.to_string()).unwrap_or_default();
            assert!(ctx.contains("Orrery") && ctx.contains("Terminal"), "{ctx}");
        });
    }

    #[gpui::test]
    fn no_two_bindings_share_a_chord_in_the_same_context(cx: &mut TestAppContext) {
        cx.update(|cx| {
            for mac in [false, true] {
                let mut seen = HashSet::new();
                for b in bindings(&Bindings::default(), mac, cx) {
                    let ctx = b.predicate().map(|p| p.to_string()).unwrap_or_default();
                    let chord = format!("{:?}", b.keystrokes());
                    assert!(seen.insert((chord.clone(), ctx.clone())), "mac={mac} duplicate {chord} in {ctx} ({})", b.action().name());
                }
            }
        });
    }

    #[test]
    fn shortcut_rows_have_labels_in_both_locales() {
        let rows = shortcut_rows();
        assert!(rows.len() > 30);
        let read = |f: &str| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(f)).expect("i18n");
        let (en, vi) = (read("i18n/en.json"), read("i18n/vi.json"));
        for r in &rows {
            assert!(!r.keys.is_empty());
            for k in [r.key.as_str(), r.scope] {
                let q = format!("\"{k}\":");
                assert!(en.contains(&q) && vi.contains(&q), "missing {k}");
            }
        }
        assert!(rows.iter().any(|r| r.key == "keys.cmd.palette" && r.keys.contains('K')));
    }
}
