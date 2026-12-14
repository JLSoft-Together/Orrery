use super::*;
use serde_json::json;

fn f(rule: &str, status: &str, detail: &str) -> Value {
    json!({"rule": rule, "status": status, "detail": detail, "file": "/p/app/build.gradle", "line": 3, "params": {}})
}

fn ok_findings() -> Vec<Value> {
    vec![
        f("signing", "ok", "named"),
        f("firebase", "ok", "paired"),
        json!({"rule": "version-code", "status": "ok", "detail": "raised", "file": "/p/pubspec.yaml", "line": 4, "params": {"code": 12, "prev": 11}}),
        json!({"rule": "version-name", "status": "ok", "detail": "value", "file": "/p/pubspec.yaml", "line": 4, "params": {"name": "1.4.3"}}),
    ]
}

#[test]
fn green_when_keystore_found_and_nothing_fails() {
    let rows = preflight(&ok_findings(), &KeyFact::Found("upload.jks".into()));
    assert_eq!(rows.iter().map(|r| r["id"].as_str().unwrap()).collect::<Vec<_>>(), ["keystore", "googleServices", "admobTest", "version"]);
    assert!(rows.iter().all(|r| r["status"] == "ok"));
    assert_eq!(rows[3]["params"]["name"], "1.4.3");
    assert_eq!(rows[0]["params"]["store"], "upload.jks");
    assert!(is_green(&rows));
}

#[test]
fn keystore_problems_block() {
    let base = ok_findings();
    for (fact, detail) in [
        (KeyFact::PropsMissing("/p/android/key.properties".into()), "propsMissing"),
        (KeyFact::StoreKeyMissing("/p/android/key.properties".into()), "storeKeyMissing"),
        (KeyFact::StoreMissing("/p/android/app/up.jks".into()), "storeMissing"),
    ] {
        let rows = preflight(&base, &fact);
        assert_eq!(rows[0]["status"], "fail");
        assert_eq!(rows[0]["detail"], detail);
        assert!(!is_green(&rows));
    }
    let mut debug = base.clone();
    debug[0] = f("signing", "warn", "debugKey");
    assert_eq!(keystore_row(&debug, &KeyFact::NotUsed)["detail"], "debugKey");
    assert_eq!(keystore_row(&debug, &KeyFact::NotUsed)["status"], "fail");
    let unverified = keystore_row(&base, &KeyFact::NotUsed);
    assert_eq!((unverified["status"].as_str(), unverified["detail"].as_str()), (Some("warn"), Some("unverified")));
}

#[test]
fn firebase_admob_and_version_rows() {
    assert_eq!(firebase_row(&[])["detail"], "notUsed");
    assert_eq!(firebase_row(&[f("firebase", "warn", "noJson")])["status"], "fail");
    assert_eq!(firebase_row(&[f("firebase", "warn", "noPlugin")])["status"], "warn");
    assert_eq!(admob_row(&[])["status"], "ok");
    assert_eq!(admob_row(&[f("admob-test", "warn", "guarded"), f("admob-test", "fail", "release")])["status"], "fail");
    assert_eq!(admob_row(&[f("admob-test", "warn", "debugPath")])["status"], "warn");
    assert_eq!(version_row(&[])["status"], "fail");
    assert_eq!(version_row(&[f("version-code", "fail", "notRaised")])["detail"], "notRaised");
    assert_eq!(version_row(&[f("version-code", "unknown", "expr")])["status"], "warn");
    assert!(!is_green(&[]));
}

#[test]
fn finds_no_ads_switches() {
    assert_eq!(noads_define("const noAds = bool.fromEnvironment('NO_ADS');").as_deref(), Some("NO_ADS"));
    assert_eq!(noads_define("bool.fromEnvironment(\"APP_NOADS\", defaultValue: false)").as_deref(), Some("APP_NOADS"));
    assert_eq!(noads_define("bool.fromEnvironment('TEST_ADS')"), None);
    let kts = "android {\n  productFlavors {\n    create(\"full\") {}\n    create(\"noAds\") { dimension = \"ads\" }\n  }\n}";
    assert_eq!(noads_flavor(kts).as_deref(), Some("noAds"));
    let groovy = "android {\n  productFlavors {\n    full {}\n    noads {\n    }\n  }\n}";
    assert_eq!(noads_flavor(groovy).as_deref(), Some("noads"));
    assert_eq!(noads_flavor("android { buildTypes { noAds {} } }"), None);
}

#[test]
fn commands_follow_variant_artifact_and_limits() {
    assert_eq!(gradle_task(":app", Artifact::Apk, None), ":app:assembleRelease");
    assert_eq!(gradle_task(":app", Artifact::Aab, Some("noAds")), ":app:bundleNoAdsRelease");
    assert_eq!(gradle_task("Demo", Artifact::Apk, None), "assembleRelease");
    let lim = Limits::from_env(Some("4"), Some("3072"));
    assert_eq!(android_args(":app", Artifact::Apk, None, &lim), [":app:assembleRelease", "--console=plain", "--max-workers=4", "-Dorg.gradle.jvmargs=-Xmx3072m"]);
    assert_eq!(Limits::from_env(Some("x"), Some("0")), Limits::default());
    assert_eq!(Limits::from_env(None, Some("100")).mem_mb, Some(512));
    assert_eq!(flutter_args(Artifact::Aab, None), ["build", "appbundle", "--release"]);
    assert_eq!(flutter_args(Artifact::Apk, Some("NO_ADS")), ["build", "apk", "--release", "--dart-define=NO_ADS=true"]);
    assert_eq!(Variant::parse("noAds").map(Variant::id), Some("noAds"));
    assert_eq!(Variant::parse("debug"), None);
    assert_eq!(Artifact::parse("aab").map(Artifact::ext), Some("aab"));
}

#[test]
fn picks_the_fresh_release_output() {
    let c = vec![
        ("/p/build/app/outputs/flutter-apk/app-debug.apk".to_string(), 5_000.0),
        ("/p/build/app/outputs/flutter-apk/app-release.apk".to_string(), 4_000.0),
        ("/p/build/app/outputs/bundle/release/app-release.aab".to_string(), 5_000.0),
        ("/p/build/app/outputs/flutter-apk/old-release.apk".to_string(), 100.0),
    ];
    assert_eq!(pick_output(&c, Artifact::Apk, 3_000.0, None).as_deref(), Some("/p/build/app/outputs/flutter-apk/app-release.apk"));
    assert_eq!(pick_output(&c, Artifact::Aab, 3_000.0, None).as_deref(), Some("/p/build/app/outputs/bundle/release/app-release.aab"));
    assert_eq!(pick_output(&c, Artifact::Apk, 9_000.0, None), None);
    let fl = vec![("/m/build/outputs/apk/full/release/app-full-release.apk".to_string(), 5_000.0), ("/m/build/outputs/apk/noAds/release/app-noAds-release.apk".to_string(), 4_500.0)];
    assert_eq!(pick_output(&fl, Artifact::Apk, 1_000.0, Some("noAds")).as_deref(), Some("/m/build/outputs/apk/noAds/release/app-noAds-release.apk"));
}

#[test]
fn previous_entry_skips_the_same_file_and_other_apps() {
    let h = vec![
        json!({"key": "a", "kind": "apk", "applicationId": "com.x", "fileSize": 10}),
        json!({"key": "b", "kind": "aab", "applicationId": "com.x", "fileSize": 20}),
        json!({"key": "c", "kind": "apk", "applicationId": "com.y", "fileSize": 30}),
        json!({"key": "d", "kind": "apk", "applicationId": "com.x", "fileSize": 40}),
    ];
    assert_eq!(previous_entry(&h, "d", "apk", Some("com.x")).map(|e| e["key"].clone()), Some(json!("a")));
    assert_eq!(previous_entry(&h, "z", "apk", Some("com.x")).map(|e| e["key"].clone()), Some(json!("d")));
    assert_eq!(previous_entry(&h, "z", "aab", None).map(|e| e["key"].clone()), Some(json!("b")));
    assert!(previous_entry(&h, "z", "apk", Some("com.q")).is_none());
    assert_eq!(size_delta(Some(10), 25), Some(15));
    assert_eq!(size_delta(Some(25), 10), Some(-15));
    assert_eq!(size_delta(None, 10), None);
}

#[test]
fn caption_is_cut_and_cleaned() {
    assert_eq!(clean_caption("a\u{7}b\nc"), "ab\nc");
    assert_eq!(clean_caption(&"x".repeat(1500)).chars().count(), CAPTION_MAX);
}
