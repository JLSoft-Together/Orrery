use core_vm::shortcuts::{Bindings, Chord, ReservedReason, parse_chord, reserved_reason};
use gpui::{Action, App, KeyBinding, KeyBindingContextPredicate, actions};
use std::rc::Rc;

const TERMINAL: &str = "Terminal";

actions!(
    orrery_cmd,
    [
        Settings,
        WsNew,
        WsSplit,
        WsSplitRight,
        WsSplitDown,
        WsClose,
        WsReopen,
        WsFind,
        WsTermSearch,
        WsSearch,
        WsZoom,
        WsFocusMode,
        WsExplorer,
        WsAttention,
        WsShareMode,
        Palette,
        PaletteTerm,
        WsQuickOpen,
        WsRecent,
        WsProjects,
        WsOutline,
        WsUsages,
        WsBookmark,
        WsNavBack,
        WsNavForward,
        WsJumpSource,
        WsShowDiff,
        WsMru,
        WsAsked,
        WsOldestWait,
        WsPrompts,
        WsNotes,
        WsGroupAdd,
        WsAccountNext,
        WsDropTerm
    ]
);

pub fn action_for(id: &str) -> Option<Box<dyn Action>> {
    Some(match id {
        "settings" => Box::new(Settings),
        "wsNew" => Box::new(WsNew),
        "wsSplit" => Box::new(WsSplit),
        "wsSplitRight" => Box::new(WsSplitRight),
        "wsSplitDown" => Box::new(WsSplitDown),
        "wsClose" => Box::new(WsClose),
        "wsReopen" => Box::new(WsReopen),
        "wsFind" => Box::new(WsFind),
        "wsTermSearch" => Box::new(WsTermSearch),
        "wsSearch" => Box::new(WsSearch),
        "wsZoom" => Box::new(WsZoom),
        "wsFocusMode" => Box::new(WsFocusMode),
        "wsExplorer" => Box::new(WsExplorer),
        "wsAttention" => Box::new(WsAttention),
        "wsShareMode" => Box::new(WsShareMode),
        "palette" => Box::new(Palette),
        "paletteTerm" => Box::new(PaletteTerm),
        "wsQuickOpen" => Box::new(WsQuickOpen),
        "wsRecent" => Box::new(WsRecent),
        "wsProjects" => Box::new(WsProjects),
        "wsOutline" => Box::new(WsOutline),
        "wsUsages" => Box::new(WsUsages),
        "wsBookmark" => Box::new(WsBookmark),
        "wsNavBack" => Box::new(WsNavBack),
        "wsNavForward" => Box::new(WsNavForward),
        "wsJumpSource" => Box::new(WsJumpSource),
        "wsShowDiff" => Box::new(WsShowDiff),
        "wsMru" => Box::new(WsMru),
        "wsAsked" => Box::new(WsAsked),
        "wsOldestWait" => Box::new(WsOldestWait),
        "wsPrompts" => Box::new(WsPrompts),
        "wsNotes" => Box::new(WsNotes),
        "wsGroupAdd" => Box::new(WsGroupAdd),
        "wsAccountNext" => Box::new(WsAccountNext),
        "wsDropTerm" => Box::new(WsDropTerm),
        _ => return None,
    })
}

fn key_name(code: &str) -> Option<String> {
    if let Some(c) = code.strip_prefix("Key").filter(|r| r.len() == 1) {
        return Some(c.to_ascii_lowercase());
    }
    if let Some(c) = code.strip_prefix("Digit").filter(|r| r.len() == 1) {
        return Some(c.to_string());
    }
    if code.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=12).contains(&n))) {
        return Some(code.to_ascii_lowercase());
    }
    let named = match code {
        "Tab" => "tab",
        "Enter" => "enter",
        "Escape" => "escape",
        "Space" => "space",
        "PageUp" => "pageup",
        "PageDown" => "pagedown",
        "Home" => "home",
        "End" => "end",
        "Delete" => "delete",
        "Backspace" => "backspace",
        "Backquote" => "`",
        "Minus" => "-",
        "Equal" => "=",
        "Period" => ".",
        "Comma" => ",",
        "Slash" => "/",
        "Semicolon" => ";",
        "Quote" => "'",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Backslash" => "\\",
        "ArrowLeft" => "left",
        "ArrowRight" => "right",
        "ArrowUp" => "up",
        "ArrowDown" => "down",
        _ => return None,
    };
    Some(named.to_string())
}

pub fn keystroke(chord: &Chord) -> Option<String> {
    let mut parts: Vec<&str> = chord
        .mods
        .iter()
        .filter_map(|m| match m.as_str() {
            "Ctrl" => Some("ctrl"),
            "Alt" => Some("alt"),
            "Shift" => Some("shift"),
            "Mod" => Some("cmd"),
            _ => None,
        })
        .collect();
    let key = key_name(&chord.code)?;
    parts.push(&key);
    Some(parts.join("-"))
}

pub fn command_keystroke(bindings: &Bindings, id: &str, mac: bool) -> Option<String> {
    keystroke(&parse_chord(&bindings.effective_keys(id, mac), mac)?)
}

pub fn reaches_terminal(bindings: &Bindings, id: &str, mac: bool) -> bool {
    reserved_reason(&bindings.effective_keys(id, mac), mac) == Some(ReservedReason::Terminal)
}

fn predicate(context: Option<&str>, outside_terminal: bool) -> Option<Rc<KeyBindingContextPredicate>> {
    let text = match (context, outside_terminal) {
        (Some(c), true) => format!("{c} && !{TERMINAL}"),
        (None, true) => format!("!{TERMINAL}"),
        (Some(c), false) => c.to_string(),
        (None, false) => return None,
    };
    KeyBindingContextPredicate::parse(&text).ok().map(Rc::new)
}

pub fn key_bindings(bindings: &Bindings, mac: bool, context: Option<&str>, cx: &App) -> Vec<KeyBinding> {
    core_vm::menu::SLOTS
        .iter()
        .filter_map(|slot| {
            let stroke = command_keystroke(bindings, slot.command_id, mac)?;
            let action = action_for(slot.command_id)?;
            let at = predicate(context, reaches_terminal(bindings, slot.command_id, mac));
            KeyBinding::load(&stroke, action, at, false, None, cx).ok()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::menu::{DISPLAY_ONLY, SLOTS, command_ids};
    use gpui::{Keystroke, OperatingSystem, TestAppContext};

    fn os(mac: bool) -> OperatingSystem {
        if mac { OperatingSystem::Mac } else { OperatingSystem::Windows }
    }

    #[test]
    fn every_default_chord_becomes_a_parsable_keystroke() {
        let b = Bindings::default();
        for mac in [true, false] {
            let mut seen = 0;
            for id in command_ids() {
                let Some(s) = command_keystroke(&b, id, mac) else { continue };
                Keystroke::parse_with_os(&s, os(mac)).unwrap_or_else(|e| panic!("{id} {s}: {e:?}"));
                seen += 1;
            }
            assert!(seen > 30, "mac={mac} seen={seen}");
        }
    }

    #[test]
    fn mod_maps_to_cmd_on_mac_and_ctrl_on_windows() {
        let b = Bindings::default();
        assert_eq!(command_keystroke(&b, "wsNew", true).as_deref(), Some("cmd-t"));
        assert_eq!(command_keystroke(&b, "wsNew", false).as_deref(), Some("ctrl-shift-t"));
        assert_eq!(command_keystroke(&b, "palette", false).as_deref(), Some("ctrl-k"));
        assert_eq!(command_keystroke(&b, "wsJumpSource", true).as_deref(), Some("f4"));
        assert_eq!(command_keystroke(&b, "wsMru", false).as_deref(), Some("ctrl-tab"));
        assert_eq!(command_keystroke(&b, "wsNavBack", false).as_deref(), Some("ctrl-alt-left"));
    }

    #[test]
    fn terminal_chords_bind_outside_the_terminal_and_display_only_rows_never() {
        let b = Bindings::default();
        assert!(reaches_terminal(&b, "wsDropTerm", false));
        assert!(!reaches_terminal(&b, "wsNew", true));
        for id in DISPLAY_ONLY {
            assert_eq!(command_keystroke(&b, id, true), None, "{id}");
            assert_eq!(command_keystroke(&b, id, false), None, "{id}");
        }
    }

    #[test]
    fn palette_is_ctrl_k_outside_the_terminal_and_ctrl_shift_k_inside_it() {
        let b = Bindings::default();
        assert_eq!(command_keystroke(&b, "paletteTerm", false).as_deref(), Some("ctrl-shift-k"));
        assert!(reaches_terminal(&b, "palette", false));
        assert!(!reaches_terminal(&b, "paletteTerm", false));
    }

    #[test]
    fn rebinding_changes_the_keystroke() {
        let mut b = Bindings::default();
        assert!(b.set_binding("wsNotes", &["Ctrl", "Shift", "N"], false).ok);
        assert_eq!(command_keystroke(&b, "wsNotes", false).as_deref(), Some("ctrl-shift-n"));
    }

    #[test]
    fn every_slot_has_an_action() {
        for s in SLOTS {
            assert!(action_for(s.command_id).is_some(), "{}", s.command_id);
        }
        assert!(action_for("wsTab").is_none());
    }

    #[test]
    fn terminal_predicate_matches_root_but_not_a_focused_terminal() {
        let p = predicate(Some("Orrery"), true).expect("predicate");
        let root = gpui::KeyContext::parse("Orrery").expect("ctx");
        let term = gpui::KeyContext::parse("Terminal").expect("ctx");
        assert!(p.depth_of(std::slice::from_ref(&root)).is_some());
        assert!(p.depth_of(&[root.clone(), term.clone()]).is_none());
        let plain = predicate(Some("Orrery"), false).expect("predicate");
        assert!(plain.depth_of(&[root, term]).is_some());
    }

    #[gpui::test]
    fn builds_one_binding_per_bound_command(cx: &mut TestAppContext) {
        let b = Bindings::default();
        cx.update(|cx| {
            let v = key_bindings(&b, false, Some("Orrery"), cx);
            let expect = SLOTS.iter().filter(|s| command_keystroke(&b, s.command_id, false).is_some()).count();
            assert_eq!(v.len(), expect);
            assert!(v.iter().any(|k| k.action().partial_eq(&WsNew)));
            let drop = v.iter().find(|k| k.action().partial_eq(&WsDropTerm)).expect("drop");
            assert!(drop.predicate().map(|p| p.to_string()).unwrap_or_default().contains("Terminal"));
            let new = v.iter().find(|k| k.action().partial_eq(&WsNew)).expect("new");
            assert!(!new.predicate().map(|p| p.to_string()).unwrap_or_default().contains("Terminal"));
        });
    }
}
