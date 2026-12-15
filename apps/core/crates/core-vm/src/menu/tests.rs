use super::*;
use crate::shortcuts::bindings::default_keys;

#[test]
fn every_command_with_a_key_has_a_menu_slot() {
    for mac in [true, false] {
        for id in command_ids() {
            let keys = default_keys(id, mac);
            let Some(chord) = parse_chord(&keys, mac) else { continue };
            let terminal = reserved_reason(&keys, mac) == Some(ReservedReason::Terminal);
            if mac && terminal {
                assert!(slot_of(id).is_none() || menu_chord(&Bindings::default(), id, mac).is_none(), "{id} terminal chord must stay out of the menu");
                continue;
            }
            assert!(slot_of(id).is_some(), "{id} has chord {chord:?} (mac={mac}) but no menu slot");
        }
    }
}

#[test]
fn display_only_commands_have_no_single_chord() {
    for id in DISPLAY_ONLY {
        for mac in [true, false] {
            assert!(parse_chord(&default_keys(id, mac), mac).is_none(), "{id} mac={mac}");
        }
        assert!(slot_of(id).is_none(), "{id}");
    }
}

#[test]
fn slots_and_exceptions_cover_every_command() {
    for id in command_ids() {
        assert!(slot_of(id).is_some() || DISPLAY_ONLY.contains(&id), "{id} missing from SLOTS and DISPLAY_ONLY");
    }
    for s in SLOTS {
        assert!(command_ids().contains(&s.command_id), "{} is not a registry command", s.command_id);
    }
    let mut seen: Vec<&str> = Vec::new();
    for s in SLOTS {
        assert!(!seen.contains(&s.command_id), "duplicate slot {}", s.command_id);
        seen.push(s.command_id);
    }
}

#[test]
fn mac_menu_keeps_terminal_chords_out() {
    let spec = build(&Bindings::default(), true, &MenuModel::default());
    assert!(spec.item("wsDropTerm").is_none());
    assert!(spec.item("wsNavBack").is_none());
    assert!(spec.item("wsNew").is_some());
    let win = build(&Bindings::default(), false, &MenuModel::default());
    assert!(win.item("wsDropTerm").is_some());
    assert!(win.item("wsSplit").is_some());
    assert!(spec.item("wsSplit").is_none());
}

#[test]
fn menu_follows_rebinding() {
    let mut b = Bindings::default();
    assert!(b.set_binding("wsNotes", &["Ctrl", "Shift", "N"], false).ok);
    let spec = build(&b, false, &MenuModel::default());
    let c = &spec.item("wsNotes").expect("notes").shortcut;
    assert_eq!(c.code, "KeyN");
    assert_eq!(c.mods, vec!["Ctrl".to_string(), "Shift".to_string()]);
}

#[test]
fn state_comes_from_the_model() {
    let model = MenuModel { disabled: vec!["wsClose".into()], checked: vec![("wsFocusMode".into(), true)] };
    let spec = build(&Bindings::default(), true, &model);
    assert!(!spec.item("wsClose").expect("close").enabled);
    assert!(spec.item("wsNew").expect("new").enabled);
    assert_eq!(spec.item("wsFocusMode").expect("focus").check, Some(true));
    assert_eq!(spec.item("wsNew").expect("new").check, None);
}

#[test]
fn separators_never_lead_or_double() {
    for mac in [true, false] {
        let spec = build(&Bindings::default(), mac, &MenuModel::default());
        for m in &spec.menus {
            assert!(!matches!(m.entries.first(), Some(MenuEntry::Separator)), "{}", m.id);
            assert!(!matches!(m.entries.last(), Some(MenuEntry::Separator)), "{}", m.id);
            assert!(m.entries.windows(2).all(|w| !matches!(w, [MenuEntry::Separator, MenuEntry::Separator])));
        }
    }
}

#[test]
fn no_two_items_share_a_chord() {
    for mac in [true, false] {
        let spec = build(&Bindings::default(), mac, &MenuModel::default());
        let mut seen: Vec<String> = Vec::new();
        for i in spec.items() {
            let id = crate::shortcuts::keys::chord_id(&i.shortcut);
            assert!(!seen.contains(&id), "{} duplicates {id} (mac={mac})", i.command_id);
            seen.push(id);
        }
    }
}

#[test]
fn json_has_stable_shape() {
    let v: serde_json::Value = serde_json::from_str(&build_json(None, true)).expect("json");
    let file = v["menus"].as_array().expect("menus").iter().find(|m| m["id"] == "file").expect("file");
    assert_eq!(file["titleKey"].as_str(), Some("menu.file"));
    let first = &file["entries"][0];
    assert_eq!(first["kind"], "item");
    assert_eq!(first["commandId"], "wsNew");
    assert_eq!(first["shortcut"]["code"], "KeyT");
}
