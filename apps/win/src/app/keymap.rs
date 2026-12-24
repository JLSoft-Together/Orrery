use crate::features::changes::{CommitStaged, ToggleChangesSide, ToggleChangesWrap, ToggleDiffOptions};
use crate::features::files::{FindInFile, ToggleSidePanel, ToggleWrap};
use crate::term::{Copy, Find, Paste};
use crate::ui::keymap::{WsNew, WsSplitRight};
use crate::vm::prefs_store;
use crate::window::zoom::{ZoomIn, ZoomOut, ZoomReset};
use core_vm::shortcuts::{Bindings, parse_chord};
use gpui::{App, KeyBinding, KeyBindingMetaIndex, Keystroke, NoAction, OperatingSystem, actions};

actions!(orrery, [Jump, NewSession, Inbox, ToggleView, CycleTheme, Quit, OpenChanges, OpenOrbit, OpenUsage, ToggleCompact, CycleRailMode, FocusRail, ToggleSideRight, CommandHistory]);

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
        KeyBinding::new("ctrl-shift-h", CommandHistory, root),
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
    let (grow, shrink, reset) = if mac { (["cmd-=", "cmd-+", "cmd-shift-="], "cmd--", "cmd-0") } else { (["ctrl-=", "ctrl-+", "ctrl-shift-="], "ctrl--", "ctrl-0") };
    v.extend(grow.map(|k| KeyBinding::new(k, ZoomIn, root)));
    v.extend([KeyBinding::new(shrink, ZoomOut, root), KeyBinding::new(reset, ZoomReset, root)]);
    if !mac {
        v.extend([KeyBinding::new("ctrl-alt-t", WsNew, root), KeyBinding::new("ctrl-shift-d", WsSplitRight, root)]);
    } else {
        v.extend([
            KeyBinding::new("cmd-n", NewSession, root),
            KeyBinding::new("cmd-i", Inbox, root),
            KeyBinding::new("cmd-alt-v", ToggleView, root),
            KeyBinding::new("cmd-shift-m", ToggleCompact, root),
            KeyBinding::new("cmd-l", ToggleSideRight, root),
            KeyBinding::new("cmd-shift-h", CommandHistory, root),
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

const OWN: KeyBindingMetaIndex = KeyBindingMetaIndex(0x0EEE);

pub fn stored(cx: &App) -> Bindings {
    Bindings::load(prefs_store::try_get(cx).and_then(|p| p.shortcuts.as_deref()))
}

fn tagged(v: Vec<KeyBinding>) -> Vec<KeyBinding> {
    v.into_iter().map(|b| b.with_meta(OWN)).collect()
}

pub fn install(cx: &mut App) {
    let v = tagged(bindings(&stored(cx), is_mac(), cx));
    cx.bind_keys(v);
}

pub fn reinstall(cx: &mut App) {
    let ours = tagged(bindings(&stored(cx), is_mac(), cx));
    let map = cx.key_bindings();
    {
        let mut km = map.borrow_mut();
        let kept: Vec<KeyBinding> = km.bindings().filter(|b| b.meta() != Some(OWN)).cloned().collect();
        km.clear();
        km.add_bindings(kept);
        km.add_bindings(ours);
    }
    cx.refresh_windows();
}

fn os_of(mac: bool) -> OperatingSystem {
    if mac { OperatingSystem::Mac } else { OperatingSystem::Windows }
}

pub fn conflict_label(b: &Bindings, id: &str, keys: &[String], mac: bool) -> Option<String> {
    if let Some(with) = b.find_conflict(id, keys, mac) {
        return Some(format!("keys.cmd.{with}"));
    }
    let want = Keystroke::parse_with_os(&crate::ui::keymap::keystroke(&parse_chord(keys, mac)?)?, os_of(mac)).ok()?;
    legacy_bindings(mac)
        .iter()
        .filter(|l| !l.action().partial_eq(&NoAction) && !l.action().name().starts_with("orrery_cmd::"))
        .find(|l| l.keystrokes().len() == 1 && l.keystrokes()[0].inner() == &want)
        .map(|l| action_key(l.action().name()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutRow {
    pub key: String,
    pub keys: String,
    pub scope: &'static str,
    pub id: Option<String>,
    pub changed: bool,
    pub missing: bool,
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
    shortcut_rows_for(&Bindings::default())
}

pub fn shortcut_rows_for(shortcuts: &Bindings) -> Vec<ShortcutRow> {
    let mac = is_mac();
    let os = os_of(mac);
    let mut rows: Vec<ShortcutRow> = Vec::new();
    for slot in core_vm::menu::SLOTS {
        let id = slot.command_id;
        let Some(stroke) = crate::ui::keymap::command_keystroke(shortcuts, id, mac) else { continue };
        let Ok(k) = Keystroke::parse_with_os(&stroke, os) else { continue };
        rows.push(ShortcutRow {
            key: format!("keys.cmd.{id}"),
            keys: k.display(os).to_string(),
            scope: "keys.scope.app",
            id: core_vm::shortcuts::bindings::is_rebindable(id).then(|| id.to_owned()),
            changed: shortcuts.is_overridden(id),
            missing: super::keymap_cmd::NO_OP.contains(&id),
        });
    }
    for b in legacy_bindings(mac).iter().filter(|b| !b.action().partial_eq(&NoAction) && !b.action().name().starts_with("orrery_cmd::")) {
        let keys = b.keystrokes().iter().map(|k| k.display(os).to_string()).collect::<Vec<_>>().join(" ");
        let (key, scope) = (action_key(b.action().name()), scope(b));
        match rows.iter_mut().find(|r| r.key == key && r.scope == scope) {
            Some(r) => {
                r.keys.push_str(", ");
                r.keys.push_str(&keys);
            }
            None => rows.push(ShortcutRow { key, keys, scope, id: None, changed: false, missing: false }),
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
