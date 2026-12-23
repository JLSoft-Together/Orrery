use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::error::UpdateError;
use super::feed::{self, Os, Query};
use super::native_tests::{pair, pubkey_b64, scratch, sha_hex, sign_with, trusted_for, write, BODY};
use super::verify;
use crate::channel::Channel;

fn asset_name() -> String {
    feed::expected_name(Channel::Stable, Os::current(), super::arch(), "5.0.1").unwrap()
}

fn setup(tag: &str, body: &[u8]) -> (PathBuf, PathBuf) {
    let dir = scratch(tag);
    let work = dir.join("updates");
    std::fs::create_dir_all(&work).unwrap();
    let file = write(&work, &asset_name(), body);
    (work, file)
}

fn check(file: &Path, work: &Path, p: &Value, key: Option<&str>) -> Result<PathBuf, UpdateError> {
    super::native_prepare_check(Channel::Stable, file, p, "5.0.0", work, key)
}

fn stage_dirs(work: &Path) -> usize {
    std::fs::read_dir(work).unwrap().filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().starts_with("stage-")).count()
}

#[test]
fn without_a_key_a_matching_feed_sha_is_enough() {
    let (work, file) = setup("sha-ok", BODY);
    let staged = check(&file, &work, &json!({"version": "5.0.1", "sha256": sha_hex(BODY)}), None).unwrap();
    assert_eq!(std::fs::read(&staged).unwrap(), BODY);
    assert_eq!(staged.file_name().unwrap().to_string_lossy(), asset_name());
    let prefixed = json!({"version": "5.0.1", "sha256": format!("sha256:{}", sha_hex(BODY).to_uppercase()), "signature": "ignored"});
    assert!(check(&file, &work, &prefixed, None).is_ok());
}

#[test]
fn without_a_key_a_wrong_sha_is_rejected_and_staging_removed() {
    let (work, file) = setup("sha-bad", BODY);
    let p = json!({"version": "5.0.1", "sha256": sha_hex(b"other bytes")});
    assert_eq!(check(&file, &work, &p, None), Err(UpdateError::ShaMismatch));
    assert_eq!(stage_dirs(&work), 0);
}

#[test]
fn without_a_key_a_missing_or_malformed_sha_is_rejected() {
    let (work, file) = setup("sha-none", BODY);
    assert_eq!(check(&file, &work, &json!({"version": "5.0.1"}), None), Err(UpdateError::ShaMissing));
    assert_eq!(check(&file, &work, &json!({"version": "5.0.1", "sha256": "xyz"}), None), Err(UpdateError::ShaMissing));
    assert_eq!(check(&file, &work, &json!({"version": "5.0.1", "sha256": null}), None), Err(UpdateError::ShaMissing));
    assert_eq!(stage_dirs(&work), 0);
}

#[test]
fn sha_only_mode_keeps_name_and_version_rules() {
    let (work, file) = setup("sha-rules", BODY);
    let sha = sha_hex(BODY);
    assert_eq!(check(&file, &work, &json!({"version": "5.0.0", "sha256": sha}), None), Err(UpdateError::NotNewer));
    assert_eq!(check(&file, &work, &json!({"version": "5.0.2", "sha256": sha}), None), Err(UpdateError::BadName));
    let other = write(&work, "Orrery_Setup_5.0.1.msi", BODY);
    assert_eq!(check(&other, &work, &json!({"version": "5.0.1", "sha256": sha}), None), Err(UpdateError::BadName));
}

#[test]
fn with_a_key_a_missing_signature_is_rejected_even_with_a_good_sha() {
    let (work, file) = setup("key-nosig", BODY);
    let key = pubkey_b64(&pair(1, 7));
    let sha = sha_hex(BODY);
    assert_eq!(check(&file, &work, &json!({"version": "5.0.1", "sha256": sha}), Some(&key)), Err(UpdateError::SignatureMissing));
    assert_eq!(check(&file, &work, &json!({"version": "5.0.1", "sha256": sha, "signature": ""}), Some(&key)), Err(UpdateError::SignatureMissing));
    assert_eq!(stage_dirs(&work), 0);
}

#[test]
fn with_a_key_signature_and_sha_must_both_hold() {
    let (work, file) = setup("key-good", BODY);
    let p = pair(1, 7);
    let key = pubkey_b64(&p);
    let sig = sign_with(&p, BODY, true, &trusted_for(&asset_name()));
    let good = json!({"version": "5.0.1", "sha256": sha_hex(BODY), "signature": sig});
    assert_eq!(std::fs::read(check(&file, &work, &good, Some(&key)).unwrap()).unwrap(), BODY);
    let no_sha = json!({"version": "5.0.1", "signature": sig});
    assert_eq!(check(&file, &work, &no_sha, Some(&key)), Err(UpdateError::ShaMissing));
    let bad_sha = json!({"version": "5.0.1", "sha256": sha_hex(b"x"), "signature": sig});
    assert_eq!(check(&file, &work, &bad_sha, Some(&key)), Err(UpdateError::ShaMismatch));
}

#[test]
fn verify_package_picks_the_mode_from_the_key() {
    let dir = scratch("vp-mode");
    let f = write(&dir, "a.exe", BODY);
    let sha = sha_hex(BODY);
    let dst = |n: &str| dir.join(n);
    assert_eq!(verify::verify_package(None, "", Some(&sha), &f, "a.exe", &dst("s1")), Ok(()));
    assert_eq!(verify::verify_package(None, "", None, &f, "a.exe", &dst("s2")), Err(UpdateError::ShaMissing));
    assert_eq!(verify::verify_package(Some("garbage"), "", Some(&sha), &f, "a.exe", &dst("s3")), Err(UpdateError::BadKey));
    assert!(!dst("s2").exists() && !dst("s3").exists());
}

fn unsigned_feed() -> feed::NativeFeed {
    let url = "https://github.com/JLSoft-Together/Orrery/releases/download/v5.0.1/Orrery_Setup_5.0.1.exe";
    feed::parse_feed(&json!({"version": "5.0.1", "platforms": {"windows-x86_64": {"url": url, "sha256": format!("sha256:{}", "C".repeat(64))}}}).to_string()).unwrap()
}

fn win_query(signed: bool) -> Query<'static> {
    Query { channel: Channel::Stable, os: Os::Windows, arch: "x64", current: "5.0.0", os_version: Some("10.0.19045"), allow_local: false, signed }
}

#[test]
fn feed_signature_is_optional_and_sha_is_normalized() {
    let f = unsigned_feed();
    let a = &f.platforms["windows-x86_64"];
    assert_eq!((a.signature.as_deref(), a.sha256.as_deref()), (None, Some("c".repeat(64).as_str())));
    assert_eq!(feed::select(&f, &win_query(false)).unwrap().name, "Orrery_Setup_5.0.1.exe");
    assert_eq!(feed::select(&f, &win_query(true)), Err(UpdateError::SignatureMissing));
    let mut g = unsigned_feed();
    g.platforms.get_mut("windows-x86_64").unwrap().sha256 = None;
    assert_eq!(feed::select(&g, &win_query(false)), Err(UpdateError::ShaMissing));
    let bad = feed::parse_feed(&json!({"version": "5.0.1", "platforms": {"windows-x86_64": {"url": "u", "sha256": "xyz", "signature": " "}}}).to_string()).unwrap();
    assert_eq!((bad.platforms["windows-x86_64"].sha256.as_deref(), bad.platforms["windows-x86_64"].signature.as_deref()), (None, None));
}

#[test]
fn update_env_reports_whether_a_key_is_compiled() {
    let v = super::env_signed(super::env_for(Channel::Stable, false, true, false), false);
    assert_eq!(v["signed"], json!(false));
    assert_eq!(super::env_signed(v, true)["signed"], json!(true));
}
