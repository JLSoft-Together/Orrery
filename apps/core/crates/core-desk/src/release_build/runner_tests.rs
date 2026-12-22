use super::*;
use crate::run::android::testutil::tmp_dir;
use crate::run::build_only::flutter_build_config;
use crate::run::types::{BuildError, Hooks, RunSettings};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;

#[derive(Default)]
struct Rec {
    states: Mutex<Vec<(String, SessionPatch)>>,
    logs: Mutex<Vec<String>>,
    fails: Mutex<Vec<EnvIssue>>,
}

impl Hooks for Rec {
    fn state(&self, state: &str, patch: SessionPatch) {
        self.states.lock().unwrap().push((state.into(), patch));
    }
    fn fail(&self, f: EnvIssue) {
        self.fails.lock().unwrap().push(f);
    }
    fn log(&self, _: &str, text: &str, _: Option<&str>, _: Option<&str>) {
        self.logs.lock().unwrap().push(text.into());
    }
    fn error(&self, _: BuildError) {}
    fn confirm(&self, _: &str, _: Option<&str>) -> bool {
        true
    }
}

const WRITES_APK: &str = r#"mkdir -p build/app/outputs/apk/debug
echo new > build/app/outputs/apk/debug/app-debug.apk"#;

fn build(flutter: &str, before: Value) -> (String, Arc<Rec>) {
    let root = tmp_dir("build-only");
    std::fs::create_dir_all(format!("{root}/sdk/bin")).unwrap();
    let tool = format!("{root}/sdk/bin/flutter");
    std::fs::write(&tool, format!("#!/bin/sh\necho \"$@\" >> '{root}/args'\nif [ \"$1\" = build ]; then\n{flutter}\nfi\n")).unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = format!("{root}/build/app/outputs/apk/debug");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(format!("{out}/app-debug.apk"), "old").unwrap();
    std::fs::write(format!("{out}/output-metadata.json"), r#"{"applicationId":"com.ex","variantName":"debug","elements":[{"outputFile":"app-debug.apk"}]}"#).unwrap();
    let cfg = json!({ "name": "main", "type": "flutter", "buildOnly": true, "cwd": root, "mode": "debug", "entrypoint": "lib/main.dart", "flavor": "",
        "args": "--dart-define=K=${env:KEY}", "env": { "KEY": "very-secret" }, "beforeLaunch": before });
    let env = crate::run::proc::process_env();
    let mut settings = RunSettings::new();
    settings.flutter_sdk = Some(format!("{root}/sdk"));
    let rec = Arc::new(Rec::default());
    let ctx = RunContext { root: root.clone(), config: flutter_build_config(&cfg, &root, &env), device: None, settings, env, win: false, home: root.clone(), hooks: rec.clone(), on_adb_use: None };
    create(ctx).start();
    (root, rec)
}

fn read(path: String) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn build_only_runs_before_launch_first_and_logs_a_masked_command() {
    let (root, rec) = build(WRITES_APK, json!(["flutter pub get"]));
    assert_eq!(read(format!("{root}/args")), "pub get\nbuild apk --debug -t lib/main.dart --dart-define=K=very-secret\n");
    let states: Vec<String> = rec.states.lock().unwrap().iter().map(|s| s.0.clone()).collect();
    assert_eq!(states, ["before-launch", "building", "stopped"]);
    let logs = rec.logs.lock().unwrap().join("\n");
    assert!(logs.contains("--dart-define=K=***") && !logs.contains("very-secret"), "{logs}");
    assert_eq!(read(format!("{root}/build/app/outputs/apk/debug/app-debug.apk")), "new\n");
    assert!(!std::path::Path::new(&format!("{root}/build/app/outputs/apk/debug/app-debug.apk.previous")).exists());
}

#[test]
fn a_failed_before_launch_step_never_builds() {
    let (root, rec) = build(WRITES_APK, json!(["false"]));
    assert_eq!(read(format!("{root}/args")), "");
    assert_eq!(rec.fails.lock().unwrap()[0].code, "before-launch");
}

#[test]
fn an_apk_left_from_an_earlier_build_is_never_reported_as_this_one() {
    for script in ["true", "exit 3"] {
        let (root, rec) = build(script, json!([]));
        assert_eq!(rec.fails.lock().unwrap().len(), 1, "{script}");
        assert!(rec.states.lock().unwrap().iter().all(|s| s.1.apk.is_none()));
        assert_eq!(read(format!("{root}/build/app/outputs/apk/debug/app-debug.apk")), "old");
    }
}
