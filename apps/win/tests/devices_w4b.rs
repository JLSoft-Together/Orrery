use orrery_win::vm::devices::{AdbDevice, AvdInfo};
use orrery_win::vm::devices_caption::row_caption;
use orrery_win::vm::devices_merge::{MergeInput, merge_devices};

#[test]
fn an_emulator_caption_shows_the_api_level_once() {
    let avd = AvdInfo { name: "pixel_7".into(), display_name: "Pixel 7".into(), api: Some(35), ..Default::default() };
    let rows = merge_devices(&MergeInput { avds: vec![avd], ..Default::default() }).rows;
    assert_eq!(rows.len(), 1);
    assert_eq!(row_caption(&rows[0]).matches("API 35").count(), 1, "{}", row_caption(&rows[0]));
    assert_eq!(row_caption(&rows[0]), "Pixel 7, API 35");
}

#[test]
fn a_phone_caption_adds_the_transport_and_serial() {
    let phone = AdbDevice { id: "R58M".into(), state: "ready".into(), transport: "usb".into(), model: Some("SM_A336E".into()), name: "SM_A336E".into(), online: true, ..Default::default() };
    let rows = merge_devices(&MergeInput { adb: vec![phone], ..Default::default() }).rows;
    assert_eq!(row_caption(&rows[0]), "SM_A336E usb R58M");
}

#[test]
fn a_failed_connect_shows_the_translated_text_not_the_error_code() {
    use orrery_win::vm::devices::parse_dev_result;
    use orrery_win::vm::devices_conn::failure_text;
    let r = parse_dev_result(&serde_json::json!({"ok": false, "error": "connect-failed", "detail": "failed to connect"}));
    let text = failure_text(&r, &|k| format!("T:{k}"), "fallback");
    assert_eq!(text, "T:devices.err.connectFailed");
    let unknown = parse_dev_result(&serde_json::json!({"ok": false, "error": "weird"}));
    assert_eq!(failure_text(&unknown, &|k| k.to_owned(), "fallback"), "weird");
    let bare = parse_dev_result(&serde_json::json!({"ok": false}));
    assert_eq!(failure_text(&bare, &|k| k.to_owned(), "fallback"), "fallback");
}

#[test]
fn an_online_row_is_static_done_not_the_spinning_working_status() {
    use orrery_win::vm::devices_caption::connection_status;
    use orrery_win::vm::status::Status;
    assert_eq!(connection_status(true), Status::Done);
    assert_eq!(connection_status(false), Status::Idle);
    assert!(!matches!(Status::Done.icon(), orrery_win::ui::icons::Icon::Working));
}
