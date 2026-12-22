use super::config::{config_json, field_value, fields, parse_pair, set_field};
use crate::vm::run_dto::{RunConfig, parse_run_configs};
use serde_json::json;

fn flutter() -> RunConfig {
    parse_run_configs(&json!([{ "id": "c1", "name": "main", "type": "flutter", "cwd": "/p", "mode": "debug", "env": { "API_KEY": "s3cret" } }])).remove(0)
}

#[test]
fn fields_follow_the_config_type_and_validate() {
    assert_eq!(fields("android").len(), 5);
    assert_eq!(fields("custom").iter().map(|f| f.0).collect::<Vec<_>>(), ["name", "command"]);
    let mut c = flutter();
    assert!(set_field(&mut c, "flavor", " prod "));
    assert_eq!(field_value(&c, "flavor"), "prod");
    assert!(!set_field(&mut c, "mode", "fast") && !set_field(&mut c, "name", "  ") && !set_field(&mut c, "nope", "x"));
    assert_eq!((c.mode.as_str(), c.name.as_str()), ("debug", "main"));
}

#[test]
fn env_pairs_need_a_valid_key() {
    assert_eq!(parse_pair("A_B=1=2"), Some(("A_B".into(), "1=2".into())));
    assert_eq!(parse_pair("K="), Some(("K".into(), String::new())));
    assert!(parse_pair("1A=x").is_none() && parse_pair("=x").is_none() && parse_pair("a b=x").is_none() && parse_pair("novalue").is_none());
}

#[test]
fn save_payload_is_typed_and_keeps_env() {
    let j = config_json(&flutter());
    assert_eq!((j["type"].as_str(), j["env"]["API_KEY"].as_str(), j["mode"].as_str()), (Some("flutter"), Some("s3cret"), Some("debug")));
    assert!(j.get("command").is_none() && j.get("module").is_none());
    let a = parse_run_configs(&json!([{ "id": "a", "type": "android", "module": ":app" }])).remove(0);
    assert_eq!(config_json(&a)["module"], ":app");
}
