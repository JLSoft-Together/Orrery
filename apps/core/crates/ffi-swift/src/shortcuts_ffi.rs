use core_vm::focus;
use core_vm::shortcuts::bindings::is_rebindable;
use core_vm::shortcuts::{app_shortcuts, chord_from_event, chord_id, chord_keys, default_keys, default_workspace_shortcuts, format_keys, keys_id, view_shortcuts, Bindings, KeyLike, ShortcutDef};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ShortcutRowDto {
    pub id: String,
    pub keys: Vec<String>,
    pub display: Vec<String>,
    pub default_keys: Vec<String>,
    pub overridden: bool,
    pub rebindable: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ShortcutGroupDto {
    pub id: String,
    pub rows: Vec<ShortcutRowDto>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ShortcutSetDto {
    pub ok: bool,
    pub reason: Option<String>,
    pub with_id: Option<String>,
    pub overrides_json: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ShortcutMatchDto {
    pub id: String,
    pub reverse: bool,
}

fn row(b: &Bindings, d: &ShortcutDef) -> ShortcutRowDto {
    let overridden = b.is_overridden(&d.id);
    let keys = if overridden { b.effective_keys(&d.id, true) } else { d.keys.clone() };
    ShortcutRowDto {
        id: d.id.clone(),
        display: format_keys(&keys, true),
        keys,
        default_keys: if is_rebindable(&d.id) { default_keys(&d.id, true) } else { d.keys.clone() },
        overridden,
        rebindable: is_rebindable(&d.id) && Bindings::is_available(&d.id, true),
    }
}

fn group(b: &Bindings, id: &str, defs: Vec<ShortcutDef>) -> ShortcutGroupDto {
    ShortcutGroupDto { id: id.to_string(), rows: defs.iter().map(|d| row(b, d)).collect() }
}

#[uniffi::export]
pub fn shortcut_groups(overrides_json: Option<String>) -> Vec<ShortcutGroupDto> {
    let b = Bindings::load(overrides_json.as_deref());
    let app = app_shortcuts();
    let of = |g: &str| app.iter().filter(|d| d.group == g).cloned().collect::<Vec<_>>();
    vec![
        group(&b, "panels", of("panels")),
        group(&b, "map", of("map")),
        group(&b, "workspace", default_workspace_shortcuts(true)),
        group(&b, "view", view_shortcuts(true)),
        group(&b, "help", of("help")),
    ]
}

#[uniffi::export]
pub fn shortcut_rebindable_rows(overrides_json: Option<String>) -> Vec<ShortcutRowDto> {
    let b = Bindings::load(overrides_json.as_deref());
    Bindings::available_commands(true)
        .into_iter()
        .map(|id| ShortcutRowDto {
            id: id.to_string(),
            keys: b.effective_keys(id, true),
            display: format_keys(&b.effective_keys(id, true), true),
            default_keys: default_keys(id, true),
            overridden: b.is_overridden(id),
            rebindable: true,
        })
        .collect()
}

#[uniffi::export]
pub fn shortcut_set(overrides_json: Option<String>, id: String, keys: Vec<String>) -> ShortcutSetDto {
    let mut b = Bindings::load(overrides_json.as_deref());
    let res = b.set_binding(&id, &keys, true);
    ShortcutSetDto { ok: res.ok, reason: res.reason.map(str::to_string), with_id: res.with, overrides_json: if res.ok { b.stored() } else { overrides_json } }
}

#[uniffi::export]
pub fn shortcut_validate(overrides_json: Option<String>, id: String, keys: Vec<String>) -> ShortcutSetDto {
    let b = Bindings::load(overrides_json.as_deref());
    let res = b.validate_binding(&id, &keys, true);
    ShortcutSetDto { ok: res.ok, reason: res.reason.map(str::to_string), with_id: res.with, overrides_json }
}

#[uniffi::export]
pub fn shortcut_reset(overrides_json: Option<String>, id: Option<String>) -> Option<String> {
    let mut b = Bindings::load(overrides_json.as_deref());
    match id {
        Some(id) => b.reset_binding(&id),
        None => b.reset_all(),
    }
    b.stored()
}

#[uniffi::export]
pub fn shortcut_overrides_normalized(overrides_json: Option<String>) -> Option<String> {
    Bindings::load(overrides_json.as_deref()).stored()
}

fn mac_code(key_code: u16) -> Option<&'static str> {
    Some(match key_code {
        0 => "KeyA",
        1 => "KeyS",
        2 => "KeyD",
        3 => "KeyF",
        4 => "KeyH",
        5 => "KeyG",
        6 => "KeyZ",
        7 => "KeyX",
        8 => "KeyC",
        9 => "KeyV",
        11 => "KeyB",
        12 => "KeyQ",
        13 => "KeyW",
        14 => "KeyE",
        15 => "KeyR",
        16 => "KeyY",
        17 => "KeyT",
        18 => "Digit1",
        19 => "Digit2",
        20 => "Digit3",
        21 => "Digit4",
        22 => "Digit6",
        23 => "Digit5",
        24 => "Equal",
        25 => "Digit9",
        26 => "Digit7",
        27 => "Minus",
        28 => "Digit8",
        29 => "Digit0",
        30 => "BracketRight",
        31 => "KeyO",
        32 => "KeyU",
        33 => "BracketLeft",
        34 => "KeyI",
        35 => "KeyP",
        36 | 76 => "Enter",
        37 => "KeyL",
        38 => "KeyJ",
        39 => "Quote",
        40 => "KeyK",
        41 => "Semicolon",
        42 => "Backslash",
        43 => "Comma",
        44 => "Slash",
        45 => "KeyN",
        46 => "KeyM",
        47 => "Period",
        48 => "Tab",
        49 => "Space",
        50 => "Backquote",
        51 => "Backspace",
        53 => "Escape",
        96 => "F5",
        97 => "F6",
        98 => "F7",
        99 => "F3",
        100 => "F8",
        101 => "F9",
        103 => "F11",
        109 => "F10",
        111 => "F12",
        115 => "Home",
        116 => "PageUp",
        117 => "Delete",
        118 => "F4",
        119 => "End",
        120 => "F2",
        121 => "PageDown",
        122 => "F1",
        123 => "ArrowLeft",
        124 => "ArrowRight",
        125 => "ArrowDown",
        126 => "ArrowUp",
        _ => return None,
    })
}

fn mac_event(key_code: u16, ctrl: bool, alt: bool, shift: bool, cmd: bool) -> Option<KeyLike> {
    Some(KeyLike { code: mac_code(key_code)?.to_string(), ctrl_key: ctrl, alt_key: alt, shift_key: shift, meta_key: cmd, alt_graph: false })
}

#[uniffi::export]
pub fn shortcut_chord_from_mac(key_code: u16, ctrl: bool, alt: bool, shift: bool, cmd: bool) -> Option<Vec<String>> {
    let e = mac_event(key_code, ctrl, alt, shift, cmd)?;
    chord_from_event(&e, true).map(|c| chord_keys(&c))
}

#[uniffi::export]
pub fn shortcut_match(overrides_json: Option<String>, key_code: u16, ctrl: bool, alt: bool, shift: bool, cmd: bool) -> Option<ShortcutMatchDto> {
    let e = mac_event(key_code, ctrl, alt, shift, cmd)?;
    let got = chord_id(&chord_from_event(&e, true)?);
    let b = Bindings::load(overrides_json.as_deref());
    for id in Bindings::available_commands(true) {
        let keys = b.effective_keys(id, true);
        if keys_id(&keys, true).as_deref() == Some(got.as_str()) {
            return Some(ShortcutMatchDto { id: id.to_string(), reverse: false });
        }
        if id == "wsMru" && !keys.iter().any(|k| k == "Shift") {
            let mut with_shift = keys.clone();
            with_shift.push("Shift".to_string());
            if keys_id(&with_shift, true).as_deref() == Some(got.as_str()) {
                return Some(ShortcutMatchDto { id: id.to_string(), reverse: true });
            }
        }
    }
    None
}

#[uniffi::export]
pub fn shortcut_format(keys: Vec<String>) -> Vec<String> {
    format_keys(&keys, true)
}

#[uniffi::export]
pub fn wrap_index(at: i64, step: i64, count: i64) -> i64 {
    focus::wrap_index(at, step, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_palette_matches_cmd_k() {
        let m = shortcut_match(None, 40, false, false, false, true).expect("palette");
        assert_eq!(m.id, "palette");
        assert!(!m.reverse);
    }

    #[test]
    fn rebind_moves_the_match() {
        let set = shortcut_set(None, "wsNotes".into(), vec!["Mod".into(), "Shift".into(), "N".into()]);
        assert!(set.ok, "{:?}", set.reason);
        let json = set.overrides_json.clone();
        let m = shortcut_match(json.clone(), 45, false, false, true, true).expect("notes");
        assert_eq!(m.id, "wsNotes");
        assert!(shortcut_match(json, 45, true, true, false, false).is_none());
    }

    #[test]
    fn reserved_and_conflict_report_reason() {
        let sys = shortcut_validate(None, "wsNotes".into(), vec!["Mod".into(), "C".into()]);
        assert!(!sys.ok);
        assert_eq!(sys.reason.as_deref(), Some("system"));
        let clash = shortcut_validate(None, "wsNotes".into(), vec!["Mod".into(), "T".into()]);
        assert_eq!(clash.reason.as_deref(), Some("conflict"));
        assert_eq!(clash.with_id.as_deref(), Some("wsNew"));
    }

    #[test]
    fn chord_from_mac_orders_modifiers() {
        assert_eq!(shortcut_chord_from_mac(40, false, false, true, true), Some(vec!["Shift".to_string(), "Mod".to_string(), "K".to_string()]));
        assert_eq!(shortcut_chord_from_mac(55, false, false, false, true), None);
    }

    #[test]
    fn wrap_matches_focus_rules() {
        assert_eq!(wrap_index(-1, 1, 4), 0);
        assert_eq!(wrap_index(-1, -1, 4), 3);
        assert_eq!(wrap_index(3, 1, 4), 0);
        assert_eq!(wrap_index(0, 1, 0), -1);
    }

    #[test]
    fn groups_cover_five_sections_and_reset_clears() {
        let g = shortcut_groups(None);
        assert_eq!(g.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["panels", "map", "workspace", "view", "help"]);
        let set = shortcut_set(None, "wsNotes".into(), vec!["Mod".into(), "Shift".into(), "N".into()]);
        assert!(shortcut_reset(set.overrides_json, None).is_none());
    }
}
