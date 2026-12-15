use core_vm::devices::apk_size::{fmt_delta, fmt_size, group_color, group_sort, ApkGroupDelta, ApkGroupKind, ApkSizes, SizeBy};
use core_vm::devices::inspect::{sanitize, truncate};
use core_vm::devices::model::{DevBuiltApk, DevInstallResult, DevPkgVersion, DevVariantRequest};
use core_vm::devices::perf::stamp;
use serde_json::{from_value, json, to_value};

#[test]
fn sanitize_strips_ansi_and_control_chars() {
    assert_eq!(sanitize("\u{1b}[31mred\u{1b}[0m\ttext\u{7}  here\n", 100), "red text here");
    assert_eq!(sanitize("a\u{1b}b", 100), "a b");
}

#[test]
fn sanitize_masks_secrets() {
    assert_eq!(sanitize("key sk-abcdefghijklmnop end", 100), "key [redacted] end");
    assert_eq!(sanitize("xsk-abcdefghijklmnop", 100), "xsk-abcdefghijklmnop");
    assert_eq!(sanitize("ghp_0123456789abcdefABCD tail", 100), "[redacted] tail");
    assert_eq!(sanitize("AKIAABCDEFGHIJKLMNOP", 100), "[redacted]");
    assert_eq!(sanitize("eyJhbGciOiJI.eyJzdWIiOiIx.c2lnbmF0dXJl", 100), "[redacted]");
    assert_eq!(sanitize("sk-short", 100), "sk-short");
}

#[test]
fn sanitize_masks_url_params_and_opaque_ids() {
    assert_eq!(sanitize("https://x.dev/cb?Token=abc123&page=2", 100), "https://x.dev/cb?Token=[redacted]&page=2");
    assert_eq!(sanitize("a?code=zz#frag", 100), "a?code=[redacted]#frag");
    assert_eq!(sanitize("?key=", 100), "?key=");
    assert_eq!(sanitize("?monkey=1", 100), "?monkey=1");
    let id = "a".repeat(40);
    assert_eq!(sanitize(&format!("id {id} ok"), 100), "id [redacted] ok");
    assert_eq!(sanitize(&"a".repeat(39), 100), "a".repeat(39));
    assert_eq!(sanitize(&format!("{id}-"), 100), "[redacted]-");
}

#[test]
fn truncate_counts_utf16_and_adds_ellipsis() {
    assert_eq!(truncate("abcdef", 4), "abc\u{2026}");
    assert_eq!(truncate("abcd", 4), "abcd");
    assert_eq!(sanitize("abcdef", 3), "ab\u{2026}");
}

#[test]
fn sizes_format_per_locale_and_unit() {
    assert_eq!(fmt_size(1_234_567.0, "en"), "1.18 MB");
    assert_eq!(fmt_size(1_234_567.0, "vi"), "1,18 MB");
    assert_eq!(fmt_size(5.0 * 1024f64.powi(3), "en"), "5 GB");
    assert_eq!(fmt_size(-1536.0, "en"), "-1.5 KB");
    assert_eq!(fmt_size(-5.0, "en"), "-5 B");
    assert_eq!(fmt_size(1023.0, "en"), "1,023 B");
    assert_eq!(fmt_delta(-1536.0, "en"), "\u{2212}1.5 KB");
    assert_eq!(fmt_delta(f64::NAN, "en"), "0 B");
}

#[test]
fn group_helpers() {
    assert_eq!(group_color(ApkGroupKind::Arsc), "bg-model-3");
    let d = |b: Option<(f64, f64)>, a: Option<(f64, f64)>| ApkGroupDelta { id: String::new(), before: b.map(|(c, s)| ApkSizes { compressed: c, size: s }), after: a.map(|(c, s)| ApkSizes { compressed: c, size: s }) };
    let small = d(Some((1.0, 1.0)), Some((2.0, 2.0)));
    let big = d(None, Some((10.0, 20.0)));
    assert_eq!(group_sort(&small, &big, SizeBy::Size), 19.0);
    assert_eq!(group_sort(&big, &small, SizeBy::Compressed), -9.0);
}

#[test]
fn stamp_formats_utc_minutes() {
    assert_eq!(stamp(1_793_268_000_000.0), "2026-10-29 10:00");
    assert_eq!(stamp(0.0), "1970-01-01 00:00");
    assert_eq!(stamp(-60_000.0), "1969-12-31 23:59");
}

#[test]
fn install_result_roundtrips_both_error_kinds() {
    for v in [json!({ "ok": true }), json!({ "ok": false, "error": "signature" }), json!({ "ok": false, "error": "denied", "detail": "x" })] {
        let r: DevInstallResult = from_value(v.clone()).unwrap();
        assert_eq!(to_value(&r).unwrap(), v);
    }
}

#[test]
fn pkg_version_roundtrips_all_shapes() {
    let shapes = [
        json!({ "ok": true, "installed": false }),
        json!({ "ok": true, "installed": true, "versionName": "1.2.3", "versionCode": 7.0 }),
        json!({ "ok": true, "installed": true, "versionName": "1.2.3" }),
        json!({ "ok": false, "error": "adb-missing" }),
    ];
    for v in shapes {
        let p: DevPkgVersion = from_value(v.clone()).unwrap();
        assert_eq!(to_value(&p).unwrap(), v);
    }
    assert!(!from_value::<DevPkgVersion>(json!({ "ok": false, "error": "busy" })).unwrap().is_ok());
}

#[test]
fn variant_request_and_built_apk_keep_their_wire_names() {
    let apply = json!({ "op": "apply", "id": "R58M", "night": true, "fontScale": 1.3 });
    assert_eq!(to_value(from_value::<DevVariantRequest>(apply.clone()).unwrap()).unwrap(), apply);
    let restore = json!({ "op": "restore", "id": "R58M" });
    assert_eq!(to_value(from_value::<DevVariantRequest>(restore.clone()).unwrap()).unwrap(), restore);
    assert_eq!(to_value(from_value::<DevVariantRequest>(json!({ "op": "sweep" })).unwrap()).unwrap(), json!({ "op": "sweep" }));
    let built = json!({ "ok": true, "apk": "/a.apk", "appId": "dev.x" });
    assert_eq!(to_value(from_value::<DevBuiltApk>(built.clone()).unwrap()).unwrap(), built);
}
