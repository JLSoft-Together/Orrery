use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use blake2::{Blake2b512, Digest};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::json;

use super::error::UpdateError;
use super::feed::{self, Os, Query};
use super::plan::{self, Runner, Step};
use super::verify;
use crate::channel::Channel;

struct Pair {
    kp: Ed25519KeyPair,
    id: [u8; 8],
}

fn pair(seed: u8, id: u8) -> Pair {
    Pair { kp: Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap(), id: [id; 8] }
}

fn pubkey_b64(p: &Pair) -> String {
    let mut raw = b"Ed".to_vec();
    raw.extend_from_slice(&p.id);
    raw.extend_from_slice(p.kp.public_key().as_ref());
    let text = format!("untrusted comment: minisign public key: TEST\n{}\n", STANDARD.encode(raw));
    STANDARD.encode(text)
}

fn sign_with(p: &Pair, data: &[u8], prehashed: bool, trusted: &str) -> String {
    let msg = if prehashed { Blake2b512::digest(data).to_vec() } else { data.to_vec() };
    let sig = p.kp.sign(&msg);
    let mut raw = if prehashed { b"ED".to_vec() } else { b"Ed".to_vec() };
    raw.extend_from_slice(&p.id);
    raw.extend_from_slice(sig.as_ref());
    let mut tail = sig.as_ref().to_vec();
    tail.extend_from_slice(trusted.as_bytes());
    let global = p.kp.sign(&tail);
    let text = format!("untrusted comment: signature\n{}\ntrusted comment: {trusted}\n{}\n", STANDARD.encode(raw), STANDARD.encode(global.as_ref()));
    STANDARD.encode(text)
}

const NAME: &str = "Orrery_Setup_5.0.1.exe";

fn trusted_for(name: &str) -> String {
    format!("timestamp:1\tfile:{name}")
}

fn sign(p: &Pair, data: &[u8]) -> String {
    sign_with(p, data, true, &trusted_for(NAME))
}

fn vp(key: &str, sig: &str, sha: Option<&str>, f: &Path) -> Result<(), UpdateError> {
    let dst = f.parent().unwrap().join(format!("st-{}", crate::config::random_hex(6)));
    verify::verify_and_stage(key, sig, sha, f, NAME, &dst)
}

fn sha_hex(data: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, data).as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn scratch(name: &str) -> PathBuf {
    let d = crate::config::test_temp_dir().join(format!("orrery-upd-{name}-{}-{}", std::process::id(), crate::config::random_hex(4)));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &Path, name: &str, data: &[u8]) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, data).unwrap();
    p
}

const BODY: &[u8] = b"installer bytes";

#[test]
fn good_signature_and_sha_are_accepted_in_both_minisign_modes() {
    let p = pair(1, 7);
    let dir = scratch("good");
    let f = write(&dir, "a.dmg", BODY);
    let key = pubkey_b64(&p);
    assert_eq!(vp(&key, &sign(&p, BODY), Some(&sha_hex(BODY)), &f), Ok(()));
    assert_eq!(vp(&key, &sign_with(&p, BODY, false, &trusted_for(NAME)), Some(&sha_hex(BODY)), &f), Err(UpdateError::BadSignature));
    assert_eq!(vp(&key, &sign(&p, BODY), Some(&format!("sha256:{}", sha_hex(BODY).to_uppercase())), &f), Ok(()));
}

#[test]
fn tampered_file_is_rejected_by_the_signature() {
    let p = pair(1, 7);
    let dir = scratch("tamper");
    let sig = sign(&p, BODY);
    let evil = write(&dir, "a.dmg", b"installer bytez");
    assert_eq!(vp(&pubkey_b64(&p), &sig, Some(&sha_hex(b"installer bytez")), &evil), Err(UpdateError::BadSignature));
}

#[test]
fn wrong_signing_key_is_rejected() {
    let good = pair(1, 7);
    let other = pair(2, 9);
    let dir = scratch("wrongkey");
    let f = write(&dir, "a.dmg", BODY);
    let sha = sha_hex(BODY);
    assert_eq!(vp(&pubkey_b64(&good), &sign(&other, BODY), Some(&sha), &f), Err(UpdateError::KeyMismatch));
    let forged = Pair { kp: Ed25519KeyPair::from_seed_unchecked(&[2; 32]).unwrap(), id: good.id };
    assert_eq!(vp(&pubkey_b64(&good), &sign(&forged, BODY), Some(&sha), &f), Err(UpdateError::BadSignature));
}

#[test]
fn preview_key_refuses_a_stable_signature_and_the_reverse() {
    let preview = pair(3, 1);
    let stable = pair(4, 2);
    let dir = scratch("channels");
    let f = write(&dir, "a.exe", BODY);
    let sha = sha_hex(BODY);
    assert_eq!(vp(&pubkey_b64(&preview), &sign(&stable, BODY), Some(&sha), &f), Err(UpdateError::KeyMismatch));
    assert_eq!(vp(&pubkey_b64(&stable), &sign(&preview, BODY), Some(&sha), &f), Err(UpdateError::KeyMismatch));
    assert_eq!(vp(&pubkey_b64(&preview), &sign(&preview, BODY), Some(&sha), &f), Ok(()));
}

#[test]
fn sha_mismatch_and_missing_are_rejected() {
    let p = pair(1, 7);
    let dir = scratch("sha");
    let f = write(&dir, "a.dmg", BODY);
    let key = pubkey_b64(&p);
    let sig = sign(&p, BODY);
    assert_eq!(vp(&key, &sig, Some(&sha_hex(b"other")), &f), Err(UpdateError::ShaMismatch));
    assert_eq!(vp(&key, &sig, None, &f), Err(UpdateError::ShaMissing));
    assert_eq!(vp(&key, &sig, Some("nothex"), &f), Err(UpdateError::ShaMissing));
}

#[test]
fn empty_garbled_or_truncated_signatures_are_rejected() {
    let p = pair(1, 7);
    let dir = scratch("garbled");
    let f = write(&dir, "a.dmg", BODY);
    let key = pubkey_b64(&p);
    let sha = sha_hex(BODY);
    assert_eq!(vp(&key, "", Some(&sha), &f), Err(UpdateError::SignatureMissing));
    assert_eq!(vp(&key, "!!!", Some(&sha), &f), Err(UpdateError::BadSignature));
    let good = String::from_utf8(STANDARD.decode(sign(&p, BODY)).unwrap()).unwrap();
    let cut: String = good.lines().take(2).collect::<Vec<_>>().join("\n");
    assert_eq!(vp(&key, &STANDARD.encode(cut), Some(&sha), &f), Err(UpdateError::BadSignature));
    assert_eq!(vp("garbage", &sign(&p, BODY), Some(&sha), &f), Err(UpdateError::BadKey));
}

#[test]
fn a_changed_trusted_comment_breaks_the_global_signature() {
    let p = pair(1, 7);
    let dir = scratch("trusted");
    let f = write(&dir, "a.dmg", BODY);
    let good = String::from_utf8(STANDARD.decode(sign(&p, BODY)).unwrap()).unwrap();
    let evil = good.replace("timestamp:1", "timestamp:2");
    assert_eq!(vp(&pubkey_b64(&p), &STANDARD.encode(evil), Some(&sha_hex(BODY)), &f), Err(UpdateError::BadSignature));
}

#[test]
fn a_signature_made_for_another_asset_name_is_refused() {
    let p = pair(1, 7);
    let dir = scratch("replay");
    let f = write(&dir, NAME, BODY);
    let other = sign_with(&p, BODY, true, &trusted_for("Orrery_Setup_4.0.0.exe"));
    assert_eq!(vp(&pubkey_b64(&p), &other, Some(&sha_hex(BODY)), &f), Err(UpdateError::BadName));
    let none = sign_with(&p, BODY, true, "timestamp:1");
    assert_eq!(vp(&pubkey_b64(&p), &none, Some(&sha_hex(BODY)), &f), Err(UpdateError::BadName));
    let tail = sign_with(&p, BODY, true, "timestamp:1\tfile:Orrery_Setup_5.0.1.exe ");
    assert_eq!(vp(&pubkey_b64(&p), &tail, Some(&sha_hex(BODY)), &f), Err(UpdateError::BadName));
}

#[test]
fn trusted_comment_keeps_tabs_and_spaces() {
    let p = pair(1, 7);
    let text = String::from_utf8(STANDARD.decode(sign_with(&p, BODY, true, "a\tfile:X y ")).unwrap()).unwrap();
    assert_eq!(verify::parse_signature(&STANDARD.encode(text)).unwrap().trusted_file(), Some("X y "));
}

#[test]
fn staging_copies_the_verified_bytes_and_cleans_up_on_failure() {
    let p = pair(1, 7);
    let dir = scratch("stage");
    let f = write(&dir, NAME, BODY);
    let dst = dir.join("staged.exe");
    verify::verify_and_stage(&pubkey_b64(&p), &sign(&p, BODY), Some(&sha_hex(BODY)), &f, NAME, &dst).unwrap();
    assert_eq!(std::fs::read(&dst).unwrap(), BODY);
    let again = verify::verify_and_stage(&pubkey_b64(&p), &sign(&p, BODY), Some(&sha_hex(BODY)), &f, NAME, &dst);
    assert_eq!(again, Err(UpdateError::Io));
    std::fs::remove_file(&dst).unwrap();
    let bad = verify::verify_and_stage(&pubkey_b64(&p), &sign(&p, BODY), Some(&sha_hex(b"x")), &f, NAME, &dst);
    assert_eq!(bad, Err(UpdateError::ShaMismatch));
    assert!(!dst.exists());
}

#[test]
fn channel_keys_never_cross() {
    assert_eq!(verify::choose_key(Channel::Preview, Some("P"), Some("S"), None), Ok("P"));
    assert_eq!(verify::choose_key(Channel::Stable, Some("P"), Some("S"), None), Ok("S"));
    assert_eq!(verify::choose_key(Channel::Stable, Some("P"), None, None), Err(UpdateError::NoKey));
    assert_eq!(verify::choose_key(Channel::Stable, Some("P"), Some(" "), Some("G")), Ok("G"));
    assert_eq!(verify::choose_key(Channel::Preview, None, None, None), Err(UpdateError::NoKey));
    assert_eq!(verify::choose_key(Channel::Stable, Some("P"), None, None), Err(UpdateError::NoKey));
    assert_eq!(verify::choose_key(Channel::Tauri, Some("P"), Some("S"), Some("G")), Err(UpdateError::WrongChannel));
}

fn feed_json(version: &str, arm: &str, x64: &str, win: &str) -> String {
    let base = "https://github.com/JLSoft-Together/Orrery/releases/download/v5";
    json!({
        "version": version,
        "minOs": {"windows": "10.0.17763", "macos": "15.0"},
        "rollback": true,
        "notes": "n",
        "pubDate": "2026-12-16T00:00:00Z",
        "platforms": {
            "darwin-aarch64": {"url": format!("{base}/{arm}"), "signature": "sig", "sha256": "a".repeat(64), "format": "dmg"},
            "darwin-x86_64": {"url": format!("{base}/{x64}"), "signature": "sig", "sha256": "b".repeat(64), "format": "dmg"},
            "windows-x86_64": {"url": format!("{base}/{win}"), "signature": "sig", "sha256": "c".repeat(64), "format": "nsis"}
        }
    })
    .to_string()
}

fn stable_feed() -> feed::NativeFeed {
    feed::parse_feed(&feed_json("5.0.1", "Orrery_5.0.1_arm64.dmg", "Orrery_5.0.1_x64.dmg", "Orrery_Setup_5.0.1.exe")).unwrap()
}

fn query<'a>(channel: Channel, os: Os, arch: &'a str, current: &'a str) -> Query<'a> {
    Query { channel, os, arch, current, os_version: Some(if os == Os::MacOs { "15.1" } else { "10.0.19045" }), allow_local: false }
}

#[test]
fn picks_the_asset_by_arch_and_os() {
    let f = stable_feed();
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")).unwrap().name, "Orrery_5.0.1_arm64.dmg");
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::MacOs, "x86_64", "5.0.0")).unwrap().name, "Orrery_5.0.1_x64.dmg");
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::Windows, "x64", "5.0.0")).unwrap().name, "Orrery_Setup_5.0.1.exe");
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::MacOs, "riscv", "5.0.0")), Err(UpdateError::NoAsset));
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::Windows, "arm64", "5.0.0")), Err(UpdateError::NoAsset));
}

#[test]
fn an_asset_of_the_wrong_channel_is_refused() {
    let f = stable_feed();
    assert_eq!(feed::select(&f, &query(Channel::Preview, Os::MacOs, "arm64", "5.0.0-preview.1")), Err(UpdateError::BadName));
    let pf = feed::parse_feed(&feed_json("5.0.0-preview.3", "Orrery_Preview_5.0.0-preview.3_arm64.dmg", "x", "Orrery_Preview_Setup_5.0.0-preview.3.exe")).unwrap();
    assert!(feed::select(&pf, &query(Channel::Preview, Os::MacOs, "arm64", "5.0.0-preview.2")).is_ok());
    assert_eq!(feed::select(&pf, &query(Channel::Stable, Os::MacOs, "arm64", "4.9.0")), Err(UpdateError::BadName));
    assert_eq!(feed::select(&pf, &query(Channel::Stable, Os::Windows, "x64", "4.9.0")), Err(UpdateError::BadName));
    assert_eq!(feed::select(&f, &query(Channel::Tauri, Os::MacOs, "arm64", "4.2.0")), Err(UpdateError::WrongChannel));
}

#[test]
fn names_must_match_version_and_arch_exactly() {
    let wrong_version = feed::parse_feed(&feed_json("5.0.1", "Orrery_5.0.0_arm64.dmg", "Orrery_5.0.1_x64.dmg", "Orrery_Setup_5.0.1.exe")).unwrap();
    assert_eq!(feed::select(&wrong_version, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")), Err(UpdateError::BadName));
    let wrong_arch = feed::parse_feed(&feed_json("5.0.1", "Orrery_5.0.1_x64.dmg", "Orrery_5.0.1_x64.dmg", "Orrery_Setup_5.0.1.exe")).unwrap();
    assert_eq!(feed::select(&wrong_arch, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")), Err(UpdateError::BadName));
    let legacy = feed::parse_feed(&feed_json("5.0.1", "Orrery-5.0.1-arm64.dmg", "x", "Orrery-Setup-5.0.1.exe")).unwrap();
    assert_eq!(feed::select(&legacy, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")), Err(UpdateError::BadName));
}

#[test]
fn old_or_equal_versions_are_never_offered() {
    let f = stable_feed();
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.1")), Err(UpdateError::NotNewer));
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::MacOs, "arm64", "5.1.0")), Err(UpdateError::NotNewer));
    let pre = feed::parse_feed(&feed_json("5.0.0", "Orrery_5.0.0_arm64.dmg", "x", "Orrery_Setup_5.0.0.exe")).unwrap();
    assert!(feed::select(&pre, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0-preview.9")).is_ok());
}

#[test]
fn min_os_blocks_old_and_unknown_systems() {
    let f = stable_feed();
    let mut q = query(Channel::Stable, Os::MacOs, "arm64", "5.0.0");
    q.os_version = Some("14.6.1");
    assert_eq!(feed::select(&f, &q), Err(UpdateError::OsTooOld));
    q.os_version = None;
    assert_eq!(feed::select(&f, &q), Err(UpdateError::OsTooOld));
    q.os_version = Some("15");
    assert!(feed::select(&f, &q).is_ok());
    let mut w = query(Channel::Stable, Os::Windows, "x64", "5.0.0");
    w.os_version = Some("10.0.17134");
    assert_eq!(feed::select(&f, &w), Err(UpdateError::OsTooOld));
    assert!(feed::os_version_ok("15.0", Some("15.0.0")));
    assert!(!feed::os_version_ok("15.0.1", Some("15.0")));
    assert!(!feed::os_version_ok("x", Some("15.0")));
}

#[test]
fn urls_outside_github_and_unsigned_entries_are_refused() {
    let mut f = stable_feed();
    f.platforms.get_mut("darwin-aarch64").unwrap().url = "https://evil.example/Orrery_5.0.1_arm64.dmg".into();
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")), Err(UpdateError::BadUrl));
    f.platforms.get_mut("darwin-aarch64").unwrap().url = "http://127.0.0.1:9/Orrery_5.0.1_arm64.dmg".into();
    assert_eq!(feed::select(&f, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")), Err(UpdateError::BadUrl));
    let mut local = query(Channel::Stable, Os::MacOs, "arm64", "5.0.0");
    local.allow_local = true;
    assert!(feed::select(&f, &local).is_ok());
    let mut g = stable_feed();
    g.platforms.get_mut("darwin-aarch64").unwrap().signature.clear();
    assert_eq!(feed::select(&g, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")), Err(UpdateError::SignatureMissing));
    let mut h = stable_feed();
    h.platforms.get_mut("darwin-aarch64").unwrap().sha256 = None;
    assert_eq!(feed::select(&h, &query(Channel::Stable, Os::MacOs, "arm64", "5.0.0")), Err(UpdateError::ShaMissing));
}

#[test]
fn feed_parsing_is_strict_about_shape() {
    assert_eq!(feed::parse_feed("not json"), Err(UpdateError::BadFeed));
    assert_eq!(feed::parse_feed(r#"{"platforms":{}}"#), Err(UpdateError::BadFeed));
    assert_eq!(feed::parse_feed(r#"{"version":"x"}"#), Err(UpdateError::BadFeed));
    assert_eq!(feed::parse_feed(r#"{"version":"5.0.0"}"#), Err(UpdateError::BadFeed));
    let frag = feed::parse_feed(r#"{"version":"5.0.0","minOs":"15.0","pub_date":"d","platforms":{"darwin-aarch64":{"url":"u","signature":"s","sha256":"h","size":10}}}"#).unwrap();
    assert_eq!((frag.min_macos.as_deref(), frag.pub_date.as_deref(), frag.platforms["darwin-aarch64"].size), (Some("15.0"), Some("d"), Some(10)));
    assert_eq!(feed::url_name("https://github.com/x/y/Orrery_5.0.0_arm64.dmg?token=1"), Some("Orrery_5.0.0_arm64.dmg".into()));
    assert_eq!(feed::url_name("https://github.com/x/y/"), None);
    assert_eq!(feed::url_name("https://github.com/x/a%20b.dmg"), None);
}

#[test]
fn local_feed_selection_works_with_allow_local() {
    let raw = json!({"version": "5.0.1", "platforms": {"darwin-aarch64": {"url": "http://127.0.0.1:4000/Orrery_5.0.1_arm64.dmg", "signature": "s", "sha256": "d".repeat(64)}}}).to_string();
    let f = feed::parse_feed(&raw).unwrap();
    let mut q = query(Channel::Stable, Os::MacOs, "arm64", "5.0.0");
    assert_eq!(feed::select(&f, &q), Err(UpdateError::BadUrl));
    q.allow_local = true;
    assert_eq!(feed::select(&f, &q).unwrap().name, "Orrery_5.0.1_arm64.dmg");
}

#[derive(Default)]
struct Fake {
    log: Vec<Step>,
    fail: Vec<&'static str>,
    app: Option<String>,
}

fn kind(s: &Step) -> &'static str {
    match s {
        Step::Attach { .. } => "attach",
        Step::WaitExit(_) => "wait",
        Step::RemoveAll(_) => "rm",
        Step::ReplaceBundle { .. } => "replace",
        Step::StripQuarantine(_) => "xattr",
        Step::Detach(_) => "detach",
        Step::Open(_) => "open",
        Step::RunInstaller { .. } => "installer",
    }
}

impl Runner for Fake {
    fn exec(&mut self, step: &Step) -> bool {
        self.log.push(step.clone());
        !self.fail.contains(&kind(step))
    }

    fn find_app(&mut self, _: &Path) -> Option<String> {
        self.app.clone()
    }
}

fn kinds(f: &Fake) -> Vec<&'static str> {
    f.log.iter().map(kind).collect()
}

#[test]
fn the_mac_plan_keeps_the_ditto_xattr_detach_open_order() {
    let mut fake = Fake { app: Some("Orrery.app".into()), ..Fake::default() };
    let steps = plan::mac_prepare(&mut fake, Path::new("/u/a.dmg"), Path::new("/u/mnt"), 42, Path::new("/Applications/Orrery.app"), Some("Orrery.app")).unwrap();
    assert_eq!(kinds(&fake), ["attach"]);
    let names: Vec<_> = steps.iter().map(kind).collect();
    assert_eq!(names, ["wait", "rm", "replace", "rm", "xattr", "detach", "open"]);
    assert_eq!(steps[2], Step::ReplaceBundle { src: "/u/mnt/Orrery.app".into(), staged: "/Applications/Orrery.app.ccm-new".into(), dest: "/Applications/Orrery.app".into() });
    let mut run = Fake::default();
    plan::run_plan(&steps, &mut run).unwrap();
    assert_eq!(kinds(&run), names);
}

#[test]
fn a_failed_attach_or_missing_app_never_continues() {
    let mut fake = Fake { fail: vec!["attach"], app: Some("Orrery.app".into()), ..Fake::default() };
    assert_eq!(plan::mac_prepare(&mut fake, Path::new("/a.dmg"), Path::new("/m"), 1, Path::new("/Applications/Orrery.app"), None), Err(UpdateError::Io));
    assert_eq!(kinds(&fake), ["attach"]);
    let mut none = Fake::default();
    assert_eq!(plan::mac_prepare(&mut none, Path::new("/a.dmg"), Path::new("/m"), 1, Path::new("/Applications/Orrery.app"), None), Err(UpdateError::Io));
    assert_eq!(kinds(&none), ["attach", "detach"]);
}

#[test]
fn a_dmg_with_another_channels_bundle_is_detached_and_refused() {
    let mut fake = Fake { app: Some("Orrery Preview.app".into()), ..Fake::default() };
    let r = plan::mac_prepare(&mut fake, Path::new("/a.dmg"), Path::new("/m"), 1, Path::new("/Applications/Orrery.app"), Some("Orrery.app"));
    assert_eq!(r, Err(UpdateError::WrongChannel));
    assert_eq!(kinds(&fake), ["attach", "detach"]);
}

#[test]
fn a_failed_replace_skips_the_rest_but_still_cleans_up() {
    let steps = plan::mac_apply_plan(9, Path::new("/m"), Path::new("/m/Orrery.app"), Path::new("/Applications/Orrery.app"));
    let mut run = Fake { fail: vec!["replace"], ..Fake::default() };
    assert_eq!(plan::run_plan(&steps, &mut run), Err(UpdateError::Io));
    assert_eq!(kinds(&run), ["wait", "rm", "replace", "rm", "detach", "open"]);
}

#[test]
fn best_effort_steps_do_not_fail_the_plan() {
    let steps = plan::mac_apply_plan(9, Path::new("/m"), Path::new("/m/Orrery.app"), Path::new("/Applications/Orrery.app"));
    let mut run = Fake { fail: vec!["xattr", "detach", "open"], ..Fake::default() };
    assert_eq!(plan::run_plan(&steps, &mut run), Ok(()));
}

#[test]
fn the_windows_plan_runs_the_nsis_flags() {
    let steps = plan::win_plan(Path::new("C:/u/Orrery_Setup_5.0.1.exe"), &super::nsis_args());
    assert_eq!(steps, vec![Step::RunInstaller { file: "C:/u/Orrery_Setup_5.0.1.exe".into(), args: vec!["/S".into(), "--updated".into(), "--force-run".into()] }]);
    let mut run = Fake { fail: vec!["installer"], ..Fake::default() };
    assert_eq!(plan::run_plan(&steps, &mut run), Err(UpdateError::Io));
}

#[test]
fn the_script_is_the_rendered_plan() {
    let steps = plan::mac_apply_plan(5, Path::new("/m"), Path::new("/m/Orrery.app"), Path::new("/Applications/Orrery.app"));
    let sh = plan::render_sh(&steps);
    assert!(sh.contains("mv '/Applications/Orrery.app' '/Applications/Orrery.app.ccm-old'"));
    assert!(sh.contains("else mv '/Applications/Orrery.app.ccm-old' '/Applications/Orrery.app'; fi"));
    assert!(!sh.contains("rm -rf '/Applications/Orrery.app' &&"));
    assert_eq!(plan::render_sh(&steps), super::mac_script(5, "/m", "/m/Orrery.app", "/Applications/Orrery.app"));
    assert!(plan::render_sh(&steps).contains("xattr -dr com.apple.quarantine '/Applications/Orrery.app'"));
}

#[test]
fn prepare_refuses_assets_of_the_wrong_channel_before_touching_the_package() {
    let dir = scratch("prepare");
    std::fs::create_dir_all(dir.join("updates")).unwrap();
    let dir = std::fs::canonicalize(&dir).unwrap();
    let (stable, preview) = if cfg!(windows) { ("Orrery_Setup_5.0.1.exe", "Orrery_Preview_Setup_5.0.1.exe") } else { ("Orrery_5.0.1_arm64.dmg", "Orrery_Preview_5.0.1_arm64.dmg") };
    let f = write(&dir.join("updates"), preview, BODY);
    let p = json!({"file": f.to_string_lossy(), "version": "5.0.9", "signature": "x", "sha256": sha_hex(BODY)});
    assert_eq!(super::prepare_channel(&dir, &p, Channel::Stable, "5.0.0"), Err("install"));
    assert_eq!(super::prepare_channel(&dir, &p, Channel::Preview, "5.0.0"), Err("asset-name"));
    let g = write(&dir.join("updates"), stable, BODY);
    let q = json!({"file": g.to_string_lossy(), "version": "5.0.2", "signature": "x", "sha256": sha_hex(BODY)});
    assert_eq!(super::prepare_channel(&dir, &q, Channel::Stable, "5.0.0"), Err("asset-name"));
    assert_eq!(super::prepare_channel(&dir, &q, Channel::Preview, "5.0.0"), Err("asset-name"));
    let d = json!({"file": g.to_string_lossy(), "version": "4.9.0", "signature": "x", "sha256": sha_hex(BODY)});
    assert_eq!(super::prepare_channel(&dir, &d, Channel::Stable, "5.0.0"), Err("not-newer"));
    let e = json!({"file": g.to_string_lossy(), "version": "5.0.0", "signature": "x", "sha256": sha_hex(BODY)});
    assert_eq!(super::prepare_channel(&dir, &e, Channel::Stable, "5.0.0"), Err("not-newer"));
    assert!(super::preview_name_ok(preview, cfg!(windows)) && !super::update_name_ok(preview, cfg!(windows)));
}
