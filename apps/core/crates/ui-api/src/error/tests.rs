use super::*;
use serde_json::json;

#[test]
fn detail_hides_absolute_paths() {
    let e = UiError::failed("cannot read /Users/jin/secret.txt and C:\\Users\\jin\\a.txt and \\\\srv\\share and ~/x");
    let d = e.detail.unwrap();
    assert_eq!(d, "cannot read <path> and <path> and <path> and <path>");
}

#[test]
fn detail_hides_env_assignments() {
    let e = UiError::invalid("bad API_KEY=sk-live-1 PATH=/usr/bin");
    assert_eq!(e.detail.unwrap(), "bad API_KEY=<redacted> PATH=<redacted>");
}

#[test]
fn detail_is_capped() {
    let e = UiError::failed(&"word ".repeat(500));
    assert!(e.detail.unwrap().chars().count() <= MAX_DETAIL);
}

#[test]
fn empty_detail_becomes_none() {
    assert_eq!(UiError::failed("   ").detail, None);
}

#[test]
fn serde_shape_is_camel_case_and_omits_empty_detail() {
    assert_eq!(serde_json::to_value(UiError::new(ErrorCode::NotFound)).unwrap(), json!({"code": "notFound"}));
    assert_eq!(serde_json::to_value(UiError::invalid("x")).unwrap(), json!({"code": "invalid", "detail": "x"}));
}

#[test]
fn unknown_code_maps_to_unknown() {
    let e: UiError = serde_json::from_value(json!({"code": "somethingNew"})).unwrap();
    assert_eq!(e.code, ErrorCode::Unknown);
}

#[test]
fn desk_error_carries_only_the_code() {
    let d: DeskError = UiError::failed("at /Users/jin/x").into();
    assert_eq!(d, DeskError::Failed("failed".into()));
}
