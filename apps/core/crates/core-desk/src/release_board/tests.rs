use super::board::{compose, parse_qa_result, steps, version_label, Sources};
use super::bump::{bump_gradle, bump_pubspec, next_name, same_from};
use super::commits::{group, kind_of};
use super::*;
use crate::{DeskError, DeskIo};
use std::sync::Mutex;

struct Io {
    root: String,
    answer: bool,
    asked: Mutex<Vec<Value>>,
}

impl DeskIo for Io {
    fn emit(&self, _: &str, _: Value) {}
    fn host(&self, _: u64, method: &str, params: Value) -> Result<Value, DeskError> {
        match method {
            "gate.dir" => Ok(if params["dir"].as_str() == Some(self.root.as_str()) { json!(self.root) } else { Value::Null }),
            CONFIRM => {
                self.asked.lock().unwrap().push(params);
                Ok(json!(self.answer))
            }
            _ => Ok(Value::Null),
        }
    }
}

fn tmp(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ccm-rboard-{tag}-{}", crate::util::uuid()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn flutter_app(dir: &std::path::Path, version: &str) {
    std::fs::write(dir.join("pubspec.yaml"), format!("name: demo\r\nversion: {version}\r\ndependencies:\r\n  flutter:\r\n    sdk: flutter\r\n")).unwrap();
    std::fs::create_dir_all(dir.join("android/app")).unwrap();
    std::fs::write(dir.join("android/app/build.gradle"), "android {\n  defaultConfig {\n    versionCode flutter.versionCode\n  }\n}\n").unwrap();
}

#[test]
fn patch_names_bump_only_the_last_number() {
    assert_eq!(next_name("1.4.2").as_deref(), Some("1.4.3"));
    assert_eq!(next_name("2.9").as_deref(), Some("2.10"));
    assert_eq!(next_name("7").as_deref(), Some("8"));
    for bad in ["1.4.2-beta", "", "1..2", "v1.2", "1.2.3.4.5"] {
        assert_eq!(next_name(bad), None, "{bad}");
    }
}

#[test]
fn pubspec_bump_keeps_line_endings_and_other_lines() {
    let text = "name: demo\r\nversion: 1.4.2+37 # store\r\nflutter:\r\n";
    let b = bump_pubspec("/p/pubspec.yaml", text).unwrap();
    assert_eq!(b.text, "name: demo\r\nversion: 1.4.3+38 # store\r\nflutter:\r\n");
    assert_eq!(b.lines, vec![(2, "version: 1.4.2+37 # store".to_string(), "version: 1.4.3+38 # store".to_string())]);
    assert_eq!((b.from.name.as_deref(), b.from.code, b.to.name.as_deref(), b.to.code), (Some("1.4.2"), Some(37), Some("1.4.3"), Some(38)));
    let plain = bump_pubspec("/p/pubspec.yaml", "version: \"2.0.0\"\n").unwrap();
    assert_eq!((plain.text.as_str(), plain.to.code), ("version: \"2.0.1\"\n", None));
    assert_eq!(bump_pubspec("/p", "version: 1.0.0-rc+3\n").unwrap_err(), "not-semver");
    assert_eq!(bump_pubspec("/p", "name: x\n").unwrap_err(), "no-version");
}

#[test]
fn gradle_bump_handles_groovy_kts_and_refuses_expressions() {
    let groovy = "android {\n  defaultConfig {\n    versionCode 41\n    versionName \"3.1.9\"\n  }\n}\n";
    let b = bump_gradle("/p/build.gradle", groovy).unwrap();
    assert!(b.text.contains("versionCode 42\n") && b.text.contains("versionName \"3.1.10\"\n"));
    assert_eq!(b.lines.iter().map(|l| l.0).collect::<Vec<_>>(), vec![3, 4]);
    let kts = "android {\n    defaultConfig {\n        versionCode = 5\n        versionName = \"1.0\"\n    }\n}\n";
    let k = bump_gradle("/p/build.gradle.kts", kts).unwrap();
    assert!(k.text.contains("versionCode = 6\n") && k.text.contains("versionName = \"1.1\"\n"));
    let expr = "android { defaultConfig { versionCode flutter.versionCode } }\n";
    assert_eq!(bump_gradle("/p", expr).unwrap_err(), "not-literal");
    let name_var = "android {\n defaultConfig {\n  versionCode 2\n  versionName appVersion\n }\n}\n";
    assert_eq!(bump_gradle("/p", name_var).unwrap_err(), "not-literal");
    assert_eq!(bump_gradle("/p", "android { }\n").unwrap_err(), "no-version");
}

#[test]
fn commits_group_by_conventional_type() {
    for (s, k) in [("feat: add", "feat"), ("feat(ui)!: big", "feat"), ("fix: typo", "fix"), ("Fix bug: x", "other"), ("chore: deps", "other"), ("no colon", "other")] {
        assert_eq!(kind_of(s), k, "{s}");
    }
    let log = "a1\u{1f}feat: one\nb2\u{1f}fix(core): two\nc3\u{1f}docs: three\n\nd4\u{1f}feat: four\u{7}\n";
    let g = group(Some("v1.4.2"), log, Some(12));
    assert_eq!((g["tag"].as_str(), g["total"].as_u64(), g["feat"].as_u64(), g["fix"].as_u64(), g["other"].as_u64()), (Some("v1.4.2"), Some(12), Some(2), Some(1), Some(1)));
    assert_eq!(g["commits"][3]["subject"], "feat: four");
    assert_eq!(group(None, log, None)["total"], 4);
}

#[test]
fn commits_read_a_real_repo_from_the_last_tag() {
    let d = tmp("git");
    let t = std::time::Duration::from_secs(10);
    let git = |args: &[&str]| crate::git::run_git(&d, args, t);
    if !git(&["init", "-q"]).ok {
        return;
    }
    let commit = |m: &str| git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", m]);
    commit("chore: base");
    git(&["tag", "v1.0.0"]);
    commit("feat: a");
    commit("fix: b");
    let g = commits::read(&d.to_string_lossy());
    assert_eq!((g["available"].as_bool(), g["tag"].as_str(), g["total"].as_u64(), g["feat"].as_u64(), g["fix"].as_u64()), (Some(true), Some("v1.0.0"), Some(2), Some(1), Some(1)));
    let none = tmp("nogit");
    assert_eq!(commits::read(&none.to_string_lossy())["available"], false);
    let _ = std::fs::remove_dir_all(d);
    let _ = std::fs::remove_dir_all(none);
}

#[test]
fn qa_result_line_is_read_from_the_report() {
    let md = "# QA b\n\n- Build: b\n- Time: t\n- Result: 2 fail, 7/9 checked\n";
    assert_eq!(parse_qa_result(md), Some(json!({"fails": 2, "checked": 7, "total": 9})));
    assert_eq!(parse_qa_result("# nothing"), None);
}

#[test]
fn steps_follow_preflight_release_and_last_build() {
    let v = json!({"name": "1.4.2", "code": 37});
    let state = |s: &Value| s.as_array().unwrap().iter().map(|x| x["state"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let clean = json!({"fail": 0, "warn": 0});
    assert_eq!(state(&steps(&clean, &v, &Value::Null, &Value::Null)), ["done", "ready", "ready", "wait"]);
    let built = json!({"versionName": "1.4.2", "versionCode": "37", "status": "ok", "skipped": false});
    assert_eq!(state(&steps(&clean, &v, &json!({"code": 36}), &built)), ["done", "done", "done", "ready"]);
    let failed = json!({"versionName": "1.4.2", "versionCode": "37", "status": "fail", "skipped": false});
    assert_eq!(state(&steps(&json!({"fail": 1, "warn": 2}), &v, &json!({"code": 37}), &failed)), ["fail", "ready", "fail", "wait"]);
    let old = json!({"versionName": "1.4.1", "versionCode": "36", "status": "ok", "skipped": false});
    assert_eq!(state(&steps(&json!({"fail": 1, "warn": 0}), &v, &Value::Null, &old)), ["fail", "ready", "wait", "wait"]);
    assert_eq!(version_label(&v), "1.4.2 (37)");
    assert_eq!(version_label(&json!({"name": null, "code": 3})), "");
}

fn sources(plan: Value) -> Sources {
    Sources {
        root: "/p".into(),
        at: 5,
        plan,
        released: BTreeMap::new(),
        history: Value::Null,
        reviews: Value::Null,
        git: commits::unavailable(),
        checklist: Value::Null,
        qa_run: None,
        scenarios: Value::Null,
        cases: Value::Null,
        watch: Value::Null,
    }
}

#[test]
fn compose_joins_every_source_and_leaves_missing_ones_null() {
    let plan = json!({"ok": true, "apps": [{"kind": "flutter", "dir": "/p/app", "name": "demo", "version": {"name": "1.4.2", "code": 37}, "variants": ["release"], "rows": [{"status": "warn"}, {"status": "ok"}], "green": true}]});
    let mut s = sources(plan.clone());
    s.history = json!({"ok": true, "entries": [
        {"path": "/q/other.apk", "status": "fail"},
        {"path": "/p/app/build/app-release.apk", "name": "app-release.apk", "kind": "apk", "status": "warn", "versionName": "1.4.2", "versionCode": "37", "fileSize": 2048, "at": 9, "skipped": false},
    ]});
    s.reviews = json!({"ok": true, "items": [{"app": "/p", "version": "1.4.2 (37)", "status": "inReview", "since": 3, "at": 4}]});
    s.checklist = json!({"ok": true, "exists": true, "source": "json", "items": [{}, {}, {}]});
    s.qa_run = Some(("20261215-101010".into(), json!({"fails": 1, "checked": 2, "total": 3})));
    s.scenarios = json!({"ok": true, "scenarios": [{"error": null}, {"error": "read"}], "running": false, "last": {"stamp": "s1", "flows": [{"ok": true}, {"ok": false}], "stopped": false}});
    s.cases = json!({"ok": true, "cases": [{"stamp": "c2", "crashes": 1, "marks": 3}, {"stamp": "c1"}]});
    s.watch = json!({"ok": true, "live": [{}], "sigs": [{"count": 3, "last": 77, "exception": "java.lang.NullPointerException"}, {"count": 2}]});
    let b = compose(&s);
    let app = &b["apps"][0];
    assert_eq!((app["label"].as_str(), app["preflight"]["warn"].as_u64(), app["lastBuild"]["name"].as_str(), app["review"]["status"].as_str()), (Some("1.4.2 (37)"), Some(1), Some("app-release.apk"), Some("inReview")));
    assert_eq!(app["steps"][2]["state"], "done");
    assert_eq!(b["qa"]["checklist"], json!({"exists": true, "source": "json", "items": 3, "lastRun": {"fails": 1, "checked": 2, "total": 3, "stamp": "20261215-101010"}}));
    assert_eq!(b["qa"]["scenarios"], json!({"count": 2, "broken": 1, "running": false, "last": {"stamp": "s1", "passed": 1, "failed": 1, "stopped": false}}));
    assert_eq!(b["qa"]["cases"], json!({"count": 2, "latest": {"stamp": "c2", "crashes": 1, "marks": 3}}));
    assert_eq!(b["crash"], json!({"live": 1, "sigs": 2, "total": 5, "last": 77.0, "top": "java.lang.NullPointerException"}));

    let bare = compose(&sources(plan));
    assert_eq!((bare["apps"][0]["lastBuild"].clone(), bare["apps"][0]["review"].clone(), bare["qa"]["checklist"].clone(), bare["crash"].clone()), (Value::Null, Value::Null, Value::Null, Value::Null));
    assert_eq!(compose(&sources(json!({"ok": false, "error": "denied"}))), json!({"ok": false, "error": "denied"}));
}

#[test]
fn bump_apply_asks_first_and_refuses_a_stale_plan() {
    let d = tmp("bump");
    let root = d.to_string_lossy().to_string();
    flutter_app(&d, "1.4.2+37");
    let io = Io { root: root.clone(), answer: false, asked: Mutex::new(Vec::new()) };
    let ctx = Ctx::new(&io, 1);
    let plan = bump_plan(&ctx, &json!({"root": root, "app": root}));
    assert_eq!((plan["ok"].as_bool(), plan["to"]["name"].as_str(), plan["to"]["code"].as_i64()), (Some(true), Some("1.4.3"), Some(38)));
    assert!(plan.get("text").is_none());
    let from = plan["from"].clone();
    assert_eq!(bump_apply(&ctx, &json!({"root": root, "app": root, "from": from})), fail("cancelled"));
    assert_eq!(io.asked.lock().unwrap()[0]["name"], "demo");
    assert!(std::fs::read_to_string(d.join("pubspec.yaml")).unwrap().contains("1.4.2+37"));
    assert_eq!(bump_apply(&ctx, &json!({"root": root, "app": root, "from": {"name": "1.4.1", "code": 36}})), fail("changed"));

    let yes = Io { root: root.clone(), answer: true, asked: Mutex::new(Vec::new()) };
    let ctx = Ctx::new(&yes, 1);
    let done = bump_apply(&ctx, &json!({"root": root, "app": root, "from": from}));
    assert_eq!(done["written"], true);
    assert!(std::fs::read_to_string(d.join("pubspec.yaml")).unwrap().contains("version: 1.4.3+38\r\n"));
    assert_eq!(bump_apply(&ctx, &json!({"root": root, "app": root, "from": from})), fail("changed"));
    assert_eq!(bump_plan(&ctx, &json!({"root": "/elsewhere", "app": root})), fail("denied"));
    assert_eq!(bump_plan(&ctx, &json!({"root": root, "app": "/nope"})), fail("no-app"));
    assert!(same_from(&bump::plan_for(&find_apps(&root)[0]).unwrap(), &json!({"name": "1.4.3", "code": 38})));
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn board_channel_reads_the_desk_sources() {
    let d = tmp("desk");
    let root = d.to_string_lossy().to_string();
    flutter_app(&d, "2.0.0+4");
    let data = tmp("data");
    let desk = Desk::standard(&DeskEnv { data_dir: data.clone(), ..DeskEnv::default() });
    let io = Io { root: root.clone(), answer: false, asked: Mutex::new(Vec::new()) };
    let b = desk.dispatch_with(&Ctx::new(&io, 1), "ccm:release-board", json!([{"root": root}])).unwrap();
    assert_eq!(b["ok"], true, "{b}");
    assert_eq!((b["apps"][0]["label"].as_str(), b["apps"][0]["lastBuild"].clone()), (Some("2.0.0 (4)"), Value::Null));
    assert_eq!(b["qa"]["checklist"]["exists"], false);
    assert_eq!(b["qa"]["cases"]["count"], 0);
    assert_eq!(b["crash"]["sigs"], 0);
    desk.close();
    let _ = std::fs::remove_dir_all(d);
    let _ = std::fs::remove_dir_all(data);
}
