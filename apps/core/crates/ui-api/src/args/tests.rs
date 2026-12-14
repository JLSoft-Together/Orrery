use super::*;
use serde_json::json;

#[test]
fn missing_arg_is_null() {
    assert_eq!(nth(&[], 3), &Value::Null);
}

#[test]
fn parse_reports_position_without_value() {
    let err = parse::<u32>(&[json!("secret-token")], 0, "n").unwrap_err();
    assert_eq!(err.detail.as_deref(), Some("arg 0 n"));
}

#[test]
fn text_defaults_to_empty() {
    assert_eq!(text(&[json!(1)], 0), "");
    assert_eq!(text(&[json!("a")], 0), "a");
}

#[test]
fn count_rejects_fractions_negatives_and_non_numbers() {
    let v = json!({"a": 3, "b": 1.5, "c": -1, "d": "x", "e": 3.0});
    assert_eq!(count(&v, "a"), Some(3));
    assert_eq!(count(&v, "e"), Some(3));
    assert_eq!(count(&v, "b"), None);
    assert_eq!(count(&v, "c"), None);
    assert_eq!(count(&v, "d"), None);
    assert_eq!(count(&v, "z"), None);
}
