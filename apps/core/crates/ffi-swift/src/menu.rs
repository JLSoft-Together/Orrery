#[uniffi::export]
pub fn menu_spec_json(overrides_json: Option<String>) -> String {
    core_vm::menu::build_json(overrides_json.as_deref(), true)
}

#[cfg(test)]
mod tests {
    use super::menu_spec_json;

    #[test]
    fn mac_spec_lists_file_menu_first_after_app() {
        let v: serde_json::Value = serde_json::from_str(&menu_spec_json(None)).expect("json");
        let ids: Vec<&str> = v["menus"].as_array().expect("menus").iter().filter_map(|m| m["id"].as_str()).collect();
        assert_eq!(ids, ["app", "file", "edit", "view", "go", "tools"]);
    }

    #[test]
    fn overrides_move_the_shortcut() {
        let raw = Some(r#"{"wsNotes":["Mod","Shift","N"]}"#.to_string());
        let v: serde_json::Value = serde_json::from_str(&menu_spec_json(raw)).expect("json");
        let tools = v["menus"].as_array().expect("menus").iter().find(|m| m["id"] == "tools").expect("tools");
        let notes = tools["entries"].as_array().expect("entries").iter().find(|e| e["commandId"] == "wsNotes").expect("notes");
        assert_eq!(notes["shortcut"]["code"], "KeyN");
        assert_eq!(notes["shortcut"]["mods"], serde_json::json!(["Shift", "Mod"]));
    }
}
