use core_vm::editor::edit_block::{editor_keeps_key, is_edit_key, is_save_key, is_select_all_key, KeyInfo};
use core_vm::http_file::parse_env_file;
use core_vm::json_tree::parse_json_tree;

fn key(code: &str, k: &str, ctrl: bool, meta: bool, alt: bool, shift: bool) -> KeyInfo {
    KeyInfo { code: code.into(), key: k.into(), ctrl_key: ctrl, meta_key: meta, alt_key: alt, shift_key: shift }
}

#[test]
fn edit_and_save_keys() {
    assert!(is_edit_key(&key("KeyE", "e", false, false, false, false)));
    assert!(is_edit_key(&key("", "E", false, false, false, false)));
    assert!(!is_edit_key(&key("KeyE", "e", true, false, false, false)));
    assert!(is_save_key(&key("KeyS", "", true, false, false, false), false));
    assert!(is_save_key(&key("KeyS", "", false, true, false, false), true));
    assert!(!is_save_key(&key("KeyS", "", true, false, false, false), true));
    assert!(!is_save_key(&key("KeyS", "", true, false, false, true), false));
    assert!(is_select_all_key(&key("KeyA", "", true, false, false, false), false));
    assert!(is_select_all_key(&key("KeyA", "", false, true, false, false), true));
    assert!(!is_select_all_key(&key("KeyA", "", true, false, false, false), true));
    assert!(!is_select_all_key(&key("KeyA", "", false, false, false, false), false));
}

#[test]
fn alt_arrows_stay_with_editor() {
    assert!(editor_keeps_key(&key("ArrowUp", "", false, false, true, false), false));
    assert!(editor_keeps_key(&key("ArrowDown", "", false, false, true, false), false));
    assert!(!editor_keeps_key(&key("ArrowLeft", "", false, false, true, false), false));
    assert!(!editor_keeps_key(&key("KeyW", "", true, false, false, true), false));
    assert!(!editor_keeps_key(&key("ArrowUp", "", false, true, true, false), true));
}

#[test]
fn json_text_parse_strips_bom_and_reports_errors() {
    assert_eq!(parse_json_tree("\u{feff}{\"a\":1}").unwrap()["a"], 1);
    assert!(parse_json_tree("{\"a\":").is_err());
}

#[test]
fn whole_numbers_past_the_safe_range_keep_every_digit() {
    let row = |t: &str| core_vm::json_tree::preview_of(&parse_json_tree(t).unwrap());
    assert_eq!(row("9007199254740993"), "9007199254740993");
    assert_eq!(row("-9007199254740993"), "-9007199254740993");
    assert_eq!(row("18446744073709551615"), "18446744073709551615");
    assert_eq!(row("9007199254740991"), "9007199254740991");
    assert_eq!(row("1.50"), "1.5");
}

#[test]
fn env_file_rejects_non_objects_and_stringifies_values() {
    assert!(parse_env_file("[1]").is_none());
    assert!(parse_env_file("nope").is_none());
    let e = parse_env_file(r#"{"dev":{"a":"x","n":3,"b":true,"o":{"k":1}},"bad":1,"arr":[]}"#).unwrap();
    assert_eq!(e.len(), 1);
    let dev = &e["dev"];
    assert_eq!((dev["a"].as_str(), dev["n"].as_str(), dev["b"].as_str(), dev["o"].as_str()), ("x", "3", "true", r#"{"k":1}"#));
}
