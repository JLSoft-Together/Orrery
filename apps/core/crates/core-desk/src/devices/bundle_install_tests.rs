use super::adb::{Adb, TIMING};
use super::bundle::LIMITS;
use super::bundle_install::{info_in, install_in, Config, MAX_INSTALL_MS};
use super::bundle_session::{session_id, Pace};
use super::bundle_stage::Quota;
use super::install::clean_package;
use crate::layout::zip::tests::build_zip;
use crate::run::android::testutil::{script, tmp_dir};
use crate::run::proc::process_env;
use crate::HostLink;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

fn axml(package: &str) -> Vec<u8> {
    let strings = ["manifest", "package", package];
    let mut data = Vec::new();
    let mut offsets = Vec::new();
    for s in strings {
        offsets.extend_from_slice(&(data.len() as u32).to_le_bytes());
        data.extend_from_slice(&[s.len() as u8, s.len() as u8]);
        data.extend_from_slice(s.as_bytes());
        data.push(0);
    }
    data.resize(data.len().div_ceil(4) * 4, 0);
    let words = |v: &[u32]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    let strings_start = 28 + offsets.len() as u32;
    let mut pool = words(&[0x001c_0001, strings_start + data.len() as u32, strings.len() as u32, 0, 0x100, strings_start, 0]);
    pool.extend(offsets);
    pool.extend(data);
    let none = u32::MAX;
    let element = words(&[0x0010_0102, 56, 1, none, none, 0, 0x0014_0014, 1, 0, none, 1, 2, 0x0300_0008, 2]);
    let mut out = words(&[0x0008_0003, (8 + pool.len() + element.len()) as u32]);
    out.extend(pool);
    out.extend(element);
    out
}

fn base_apk(package: &str) -> Vec<u8> {
    build_zip(&[("AndroidManifest.xml", &axml(package), true)])
}

const CREATE: &str = "echo 'Success: created install session [1234]'";
const WRITE: &str = "echo 'Success: streamed'";

struct Rig {
    adb: Adb,
    dir: String,
    config: Config,
}

impl Rig {
    fn new(commit: &str, push: &str) -> Rig {
        Rig::with(CREATE, WRITE, commit, push)
    }

    fn with(create: &str, write: &str, commit: &str, push: &str) -> Rig {
        let dir = tmp_dir("bundleadb");
        let path = format!("{dir}/adb");
        let body = format!(
            "echo \"$*\" >> {dir}/calls\ncase \"$*\" in\n*ro.build.version.sdk*) echo 34;;\n*abilist*) echo arm64-v8a,armeabi-v7a;;\n*'wm density'*) echo 'Physical density: 480';;\n*'pm install-create'*) {create};;\n*'pm install-write'*) cat > {dir}/stdin; wc -c < {dir}/stdin >> {dir}/written; {write};;\n*'pm install-commit'*) {commit};;\n*'pm install-abandon'*) echo Success;;\n*' push '*) {push};;\n*) exit 0;;\nesac"
        );
        script(&path, &body);
        std::fs::create_dir_all(format!("{dir}/tmp")).unwrap();
        let adb = Adb { path: Arc::new(Mutex::new(Some(path))), home: "/".into(), env: process_env(), host: HostLink::default(), t: TIMING };
        let config = Config { quota: Quota { total: LIMITS.total, free: None }, pace: Pace { base_ms: 60_000, max_ms: MAX_INSTALL_MS } };
        Rig { adb, dir, config }
    }

    fn file(&self, bundle: &[u8]) -> String {
        let file = format!("{}/game.xapk", self.dir);
        std::fs::write(&file, bundle).unwrap();
        file
    }

    fn temp(&self) -> std::path::PathBuf {
        std::path::PathBuf::from(format!("{}/tmp", self.dir))
    }

    fn run(&self, bundle: &[u8]) -> Value {
        install_in(&self.adb, "R58M", &self.file(bundle), &self.temp(), self.config)
    }

    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(format!("{}/calls", self.dir)).unwrap_or_default().lines().map(String::from).collect()
    }

    fn leftovers(&self) -> usize {
        std::fs::read_dir(self.temp()).unwrap().count()
    }

    fn called(&self, needle: &str) -> bool {
        self.calls().iter().any(|c| c.contains(needle))
    }
}

fn xapk(package: &str, target: &str) -> Vec<u8> {
    let manifest = format!(r#"{{"package_name":"com.ex","split_apks":[{{"file":"base.apk","id":"base"}},{{"file":"config.arm64_v8a.apk","id":"config.arm64_v8a"}},{{"file":"config.x86.apk","id":"config.x86"}}],"expansions":[{{"file":"main.obb","install_path":"{target}"}}]}}"#);
    build_zip(&[("manifest.json", manifest.as_bytes(), false), ("base.apk", &base_apk(package), false), ("config.arm64_v8a.apk", b"abi", true), ("config.x86.apk", b"x86", true), ("main.obb", b"obbdata", true)])
}

const OBB: &str = "Android/obb/com.ex/main.1.com.ex.obb";

#[test]
fn installs_the_fitting_splits_in_one_session_then_copies_the_obb() {
    let rig = Rig::new("echo Success", "exit 0");
    assert_eq!(rig.run(&xapk("com.ex", OBB)), json!({"ok": true}));
    let calls = rig.calls();
    let at = |needle: &str| calls.iter().position(|c| c.contains(needle)).unwrap();
    assert!(at("shell pm install-create -r -t -S ") < at("shell pm install-write -S "));
    assert!(at("shell pm install-commit 1234") < at("shell mkdir -p '/sdcard/Android/obb/com.ex'"));
    assert!(calls.iter().any(|c| c.starts_with("-s R58M push ") && c.ends_with("/sdcard/Android/obb/com.ex/main.1.com.ex.obb")));
    assert!(rig.called("1234 split-0.apk -") && rig.called("1234 split-1.apk -") && !rig.called("split-2.apk"));
    let written = std::fs::read_to_string(format!("{}/written", rig.dir)).unwrap();
    assert!(written.lines().all(|l| l.trim().parse::<u64>().unwrap() > 0) && written.lines().count() == 2);
    assert!(!rig.called("uninstall") && !rig.called("install-abandon") && !calls.iter().any(|c| c.split(' ').any(|a| a == "-d")));
    assert_eq!(rig.leftovers(), 0);
}

#[test]
fn a_failed_commit_keeps_the_old_codes_abandons_its_session_and_cleans_up() {
    for (out, code) in [("Failure [INSTALL_FAILED_UPDATE_INCOMPATIBLE: signatures do not match]", "signature"), ("Failure [INSTALL_FAILED_VERSION_DOWNGRADE]", "downgrade"), ("Failure [INSTALL_FAILED_MISSING_SPLIT: Missing split for com.ex]", "no-split")] {
        let rig = Rig::new(&format!("echo '{out}'; exit 1"), "exit 0");
        let reply = rig.run(&xapk("com.ex", OBB));
        assert_eq!((reply["ok"].clone(), reply["error"].clone()), (json!(false), json!(code)), "{out}");
        assert!(rig.called("pm install-abandon 1234") && !rig.called(" push ") && !rig.called("uninstall"));
        assert_eq!(rig.leftovers(), 0);
    }
}

#[test]
fn a_timeout_while_writing_or_committing_abandons_only_that_session() {
    for (write, commit) in [("exec sleep 30", "echo Success"), (WRITE, "exec sleep 30")] {
        let mut rig = Rig::with(CREATE, write, commit, "exit 0");
        rig.config.pace = Pace { base_ms: 3_000, max_ms: 3_000 };
        assert_eq!(rig.run(&xapk("com.ex", OBB))["error"], "timeout");
        let abandoned: Vec<String> = rig.calls().into_iter().filter(|c| c.contains("install-abandon")).collect();
        assert_eq!(abandoned, ["-s R58M shell pm install-abandon 1234"]);
        assert_eq!(rig.leftovers(), 0);
    }
}

#[test]
fn without_a_session_id_nothing_is_abandoned() {
    let rig = Rig::with("echo 'Failure [INSTALL_FAILED_INSUFFICIENT_STORAGE]'", WRITE, "echo Success", "exit 0");
    assert_eq!(rig.run(&xapk("com.ex", OBB))["error"], "storage");
    assert!(!rig.called("install-abandon") && !rig.called("install-write"));
    assert_eq!(session_id("Success: created install session [42]"), Some(42));
    assert_eq!(session_id("error: [42]"), None);
}

#[test]
fn a_failed_obb_copy_is_reported_as_such() {
    let rig = Rig::new("echo Success", "echo 'adb: error: no space'; exit 1");
    assert_eq!(rig.run(&xapk("com.ex", OBB))["error"], "obb-failed");
    assert_eq!(rig.leftovers(), 0);
}

#[test]
fn nothing_is_installed_when_the_bundle_lies_or_the_disk_is_full() {
    for (bundle, code) in [(xapk("com.ex", "Android/obb/com.other/main.obb"), "unsafe-bundle"), (xapk("com.other", OBB), "bad-bundle"), (b"junk".to_vec(), "bad-bundle")] {
        let rig = Rig::new("echo Success", "exit 0");
        assert_eq!(rig.run(&bundle)["error"], code);
        assert!(!rig.called("pm install") && !rig.called(" push "));
        assert_eq!(rig.leftovers(), 0);
    }
    let mut rig = Rig::new("echo Success", "exit 0");
    rig.config.quota.free = Some(10);
    assert_eq!(rig.run(&xapk("com.ex", OBB))["error"], "disk-full");
    rig.config.quota = Quota { total: 10, free: None };
    assert_eq!(rig.run(&xapk("com.ex", OBB))["error"], "too-large");
    assert!(!rig.called("pm install"));
}

#[test]
fn a_single_split_also_goes_through_a_session() {
    let rig = Rig::new("echo Success", "exit 0");
    let bundle = build_zip(&[("universal.apk", &base_apk("com.ex"), false)]);
    assert_eq!(rig.run(&bundle), json!({"ok": true}));
    assert!(rig.called("install-create") && rig.called("1234 split-0.apk -") && !rig.called("mkdir"));
}

#[test]
fn info_reads_the_base_manifest_before_anything_touches_a_device() {
    let rig = Rig::new("echo Success", "exit 0");
    let quota = rig.config.quota;
    let file = rig.file(&xapk("com.ex", OBB));
    let info = info_in(&file, &rig.temp(), quota);
    assert_eq!((info["ok"].clone(), info["pkg"].clone(), info["obb"].clone()), (json!(true), json!("com.ex"), json!(true)));
    assert_eq!(info["fileSize"], json!(std::fs::metadata(&file).unwrap().len()));
    assert!(rig.calls().is_empty());
    assert_eq!(rig.leftovers(), 0);
    let unreadable = rig.file(&build_zip(&[("base.apk", b"not an apk", false)]));
    assert_eq!(info_in(&unreadable, &rig.temp(), quota), json!({"ok": false, "error": "bad-bundle"}));
}

#[test]
fn bigger_payloads_get_more_time_up_to_the_max() {
    let pace = Pace { base_ms: 600_000, max_ms: MAX_INSTALL_MS };
    assert_eq!(pace.for_bytes(0), 600_000);
    assert_eq!(pace.for_bytes(100 * 1024 * 1024), 702_400);
    assert_eq!(pace.for_bytes(u64::MAX), MAX_INSTALL_MS);
}

#[test]
fn only_existing_absolute_apk_or_bundle_paths_are_accepted() {
    let dir = tmp_dir("pkgpath");
    for name in ["a.apk", "a.xapk", "a.apks", "a.apkm", "a.zip"] {
        std::fs::write(format!("{dir}/{name}"), b"x").unwrap();
    }
    for name in ["a.apk", "a.xapk", "a.apks", "a.apkm"] {
        assert!(clean_package(&json!(format!("{dir}/{name}"))).is_some(), "{name}");
    }
    assert_eq!(clean_package(&json!(format!("{dir}/a.zip"))), None);
    assert_eq!(clean_package(&json!(format!("{dir}/none.xapk"))), None);
    assert_eq!(clean_package(&json!("a.xapk")), None);
}
