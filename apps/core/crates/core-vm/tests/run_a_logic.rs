use std::cell::RefCell;
use std::collections::HashMap;

use core_vm::run::apk::{apk_path_of, AutoApk, AUTO_APK_KEY};
use core_vm::run::apk_offer::{offer_toast, offer_toast_key, OfferApkResult, Offered};
use core_vm::run::auto_reload::{agents_finished, AgentStatusRow};
use core_vm::run::history::{format_bytes, format_duration, normalize_line};
use core_vm::run::multi::{
    pick_toggle, ratio_of, run_many, shot_file_name, stage_tone, variant_of, BuildInfo, BuildResult, Call, CaptureResult, MultiDeps, MultiRunOptions, MultiStage, Step, VariantId, VariantSpec,
};
use core_vm::run::multi_deps::{assemble_info, issue_text, open_spec, resolve_build, BuildOutcome, ManifestActivity};
use core_vm::run::ui::{agent_pane_for, env_rows, error_prompt, file_mention, handoff_pane_for, rows_to_env, BuildError, EnvIssue, EnvRow, PaneRef, RunSession};

fn row(id: &str, status: &str) -> AgentStatusRow {
    AgentStatusRow { id: id.into(), status: status.into() }
}

#[test]
fn agents_finished_updates_prev_and_forgets_gone_terminals() {
    let mut prev = HashMap::new();
    assert!(agents_finished(&mut prev, &[row("a", "working")]).is_empty());
    assert_eq!(agents_finished(&mut prev, &[row("a", "idle")]), vec!["a"]);
    assert!(agents_finished(&mut prev, &[row("a", "idle")]).is_empty());
    agents_finished(&mut prev, &[]);
    assert!(prev.is_empty());
}

#[test]
fn to_fixed_rounds_exact_ties_up_like_js() {
    assert_eq!(format_bytes(1280.0), "1.3 KB");
    assert_eq!(format_bytes(10_752.0), "11 KB");
    assert_eq!(format_bytes(512.0), "512 B");
    assert_eq!(format_bytes(3.0 * 1024.0 * 1024.0), "3.0 MB");
    assert_eq!(format_duration(Some(12_500.0)), "13 s");
    assert_eq!(format_duration(Some(1_150.0)), "1.1 s");
    assert_eq!(format_duration(Some(59_999.0)), "60 s");
    assert_eq!(format_duration(Some(420.4)), "420 ms");
    assert_eq!(format_duration(Some(-0.4)), "0 ms");
}

#[test]
fn normalize_covers_each_noise_rule() {
    assert_eq!(normalize_line("2026-11-23 09:20:11,5+07:00 x"), "<ts> x");
    assert_eq!(normalize_line("12:34:56.789x"), "<ts>.789x");
    assert_eq!(normalize_line("at C:\\Users\\me\\Temp\\a.txt and 'D:/x/TMP/b'"), "at <tmp> and '<tmp>'");
    assert_eq!(normalize_line("/var/folders/ab/cd/T/x end"), "<tmp> end");
    assert_eq!(normalize_line("process: 42 PID=7 pidx 3"), "process <pid> PID <pid> pidx 3");
    assert_eq!(normalize_line("[12] (7) [123] (4567)"), "[<pid>] (7) [<pid>] (<pid>)");
    assert_eq!(normalize_line("deadbeefcafe_ abcdef12 ab12"), "deadbeefcafe_ <hex> ab12");
    assert_eq!(normalize_line("took 3.5 s, 12ms, 5 min"), "took <dur>, <dur>, 5 min");
}

#[test]
fn auto_apk_round_trips_and_keeps_insertion_order() {
    let mut a = AutoApk::load(None);
    assert!(!a.on("C:/work/app"));
    let w = a.set("C:/work/app", true);
    assert_eq!(w.key, AUTO_APK_KEY);
    assert_eq!(w.value.as_deref(), Some(r#"{"c:\\work\\app":"C:/work/app"}"#));
    a.set("D:/x", true);
    assert!(a.on("c:\\work\\app\\"));
    let back = AutoApk::load(w.value.as_deref());
    assert_eq!(back.roots(), vec!["C:/work/app"]);
    assert_eq!(a.root_for("C:/work/app/sub").as_deref(), Some("C:/work/app"));
    assert_eq!(a.set("C:/work/app", false).value.as_deref(), Some(r#"{"d:\\x":"D:/x"}"#));
    assert_eq!(AutoApk::load(Some("[1]")), AutoApk::default());
    assert_eq!(AutoApk::load(Some("not json")), AutoApk::default());
    assert_eq!(AutoApk::load(Some(r#"{"a":1,"b":"B"}"#)).roots(), vec!["B"]);
}

#[test]
fn apk_path_needs_a_non_empty_string() {
    let s = |v: serde_json::Value| serde_json::from_value::<RunSession>(v).unwrap();
    assert_eq!(apk_path_of(Some(&s(serde_json::json!({ "apk": { "path": "x" } })))).as_deref(), Some("x"));
    assert_eq!(apk_path_of(Some(&s(serde_json::json!({ "apk": { "path": "" } })))), None);
    assert_eq!(apk_path_of(Some(&s(serde_json::json!({ "apk": "x" })))), None);
    assert_eq!(apk_path_of(None), None);
}

#[test]
fn offer_toasts_and_once_per_session() {
    let r = |ok: bool, sent: u32, error: &str| OfferApkResult { ok, sent, error: error.into() };
    assert_eq!(offer_toast_key(&r(true, 1, "")), "runApk.sent");
    assert_eq!(offer_toast_key(&r(true, 0, "")), "runApk.none");
    assert_eq!(offer_toast_key(&r(false, 0, "gone")), "runApk.gone");
    assert_eq!(offer_toast_key(&r(false, 0, "invalid")), "runApk.unavailable");
    assert_eq!(offer_toast(&r(true, 2, "")).kind, "info");
    assert_eq!(offer_toast(&r(false, 0, "outside")).kind, "warning");

    let sess = |v: serde_json::Value| serde_json::from_value::<RunSession>(v).unwrap();
    let plain = sess(serde_json::json!({ "id": "s1", "cwd": "C:/work/app", "state": "installing" }));
    let with = sess(serde_json::json!({ "id": "s1", "cwd": "C:/work/app", "state": "installing", "apk": { "path": "x", "size": 1, "applicationId": "a", "variant": "d" } }));
    let roots = vec!["C:/work/app".to_string()];
    let mut o = Offered::default();
    assert!(!o.maybe_auto_offer(None, &with, &roots, true));
    assert!(o.maybe_auto_offer(Some(&plain), &with, &roots, true));
    assert!(!o.maybe_auto_offer(Some(&plain), &with, &roots, true));
    o.forget("s1");
    assert!(!o.maybe_auto_offer(Some(&plain), &with, &roots, false));
    assert!(o.contains("s1"));
}

struct Fake {
    calls: RefCell<Vec<String>>,
    fail_install: Option<&'static str>,
    fail_capture: Option<&'static str>,
    fail_restore: Option<&'static str>,
    throw_open: Option<&'static str>,
    build: BuildResult,
    cancel_after_apply: bool,
    cancelled: RefCell<bool>,
}

fn info() -> BuildInfo {
    BuildInfo { apk: "C:/p/app.apk".into(), app_id: "dev.x".into(), activity: Some("dev.x.Main".into()) }
}

impl Fake {
    fn new() -> Fake {
        Fake { calls: RefCell::new(vec![]), fail_install: None, fail_capture: None, fail_restore: None, throw_open: None, build: BuildResult::Ok(info()), cancel_after_apply: false, cancelled: RefCell::new(false) }
    }

    fn log(&self, s: String) {
        self.calls.borrow_mut().push(s);
    }

    fn has(&self, s: &str) -> bool {
        self.calls.borrow().iter().any(|c| c == s)
    }
}

impl MultiDeps for Fake {
    fn build(&self, id: &str) -> Call<BuildResult> {
        self.log(format!("build {id}"));
        Ok(self.build.clone())
    }
    fn install(&self, id: &str, _apk: &str) -> Call<Step> {
        self.log(format!("install {id}"));
        Ok(if self.fail_install == Some(id) { Err("signature".into()) } else { Ok(()) })
    }
    fn open(&self, id: &str, _info: &BuildInfo) -> Call<Step> {
        self.log(format!("open {id}"));
        if self.throw_open == Some(id) {
            return Err("boom".into());
        }
        Ok(Ok(()))
    }
    fn apply(&self, id: &str, v: &VariantSpec) -> Call<Step> {
        self.log(format!("apply {id} {:?}", v.id));
        if self.cancel_after_apply {
            *self.cancelled.borrow_mut() = true;
        }
        Ok(Ok(()))
    }
    fn restore(&self, id: &str) -> Call<Step> {
        self.log(format!("restore {id}"));
        Ok(if self.fail_restore == Some(id) { Err("restore-failed".into()) } else { Ok(()) })
    }
    fn capture(&self, id: &str) -> Call<CaptureResult> {
        self.log(format!("capture {id}"));
        Ok(if self.fail_capture == Some(id) { CaptureResult::Fail("secure".into()) } else { CaptureResult::Ok { png: "p".into(), width: 10, height: 20 } })
    }
    fn wait(&self, _ms: u64) {}
}

fn run(deps: &Fake, devices: &[&str], stages: Option<&mut Vec<String>>) -> core_vm::run::multi::MultiOutcome {
    let devices: Vec<String> = devices.iter().map(|d| d.to_string()).collect();
    let variant = variant_of(VariantId::Dark);
    let cancelled = || *deps.cancelled.borrow();
    let mut seen: Vec<String> = Vec::new();
    let out = {
        let mut record = |id: &str, s: MultiStage, _e: Option<&str>| seen.push(format!("{id}:{}", serde_json::to_value(s).unwrap().as_str().unwrap()));
        run_many(MultiRunOptions { devices: &devices, variant: &variant, deps, is_cancelled: &cancelled, on_stage: Some(&mut record) })
    };
    if let Some(v) = stages {
        *v = seen;
    }
    out
}

fn stages(o: &core_vm::run::multi::MultiOutcome) -> Vec<MultiStage> {
    o.shots.iter().map(|s| s.stage).collect()
}

#[test]
fn run_many_builds_once_and_installs_on_the_others() {
    let f = Fake::new();
    let mut seen = Vec::new();
    let out = run(&f, &["a", "b", "c", "d"], Some(&mut seen));
    assert_eq!(out.shots.len(), 3);
    assert_eq!(stages(&out), vec![MultiStage::Done; 3]);
    assert_eq!(f.calls.borrow().iter().filter(|c| c.starts_with("build")).count(), 1);
    let b: Vec<String> = f.calls.borrow().iter().filter(|c| c.ends_with(" b") || c.contains(" b ")).cloned().collect();
    assert_eq!(b, vec!["install b", "apply b Dark", "open b", "capture b", "restore b"]);
    let on_b: Vec<&String> = seen.iter().filter(|s| s.starts_with("b:")).collect();
    assert_eq!(on_b, vec!["b:waiting", "b:installing", "b:variant", "b:launching", "b:capturing", "b:done"]);
    assert_eq!(&seen[..3], ["a:waiting", "b:waiting", "c:waiting"]);
}

#[test]
fn run_many_isolates_failures_and_restores() {
    let mut f = Fake::new();
    f.fail_install = Some("b");
    f.fail_capture = Some("a");
    let out = run(&f, &["a", "b", "c"], None);
    assert_eq!(stages(&out), vec![MultiStage::Failed, MultiStage::Failed, MultiStage::Done]);
    assert_eq!(out.shots[1].error.as_deref(), Some("signature"));
    assert!(!f.has("apply b Dark") && f.has("restore a") && f.has("restore c"));

    let mut g = Fake::new();
    g.throw_open = Some("b");
    g.fail_restore = Some("a");
    let out = run(&g, &["a", "b"], None);
    assert_eq!(out.shots[1].error.as_deref(), Some("boom"));
    assert!(g.has("restore b"));
    assert_eq!(out.restore_failed, vec!["a"]);
}

#[test]
fn run_many_build_outcomes_and_cancel() {
    let mut f = Fake::new();
    f.build = BuildResult::Fail { error: "build".into(), built: None };
    let out = run(&f, &["a", "b"], None);
    assert_eq!(stages(&out), vec![MultiStage::Failed; 2]);
    assert!(!f.has("install b") && !f.has("apply a Dark"));

    let mut g = Fake::new();
    g.build = BuildResult::Fail { error: "install".into(), built: Some(info()) };
    let out = run(&g, &["a", "b"], None);
    assert_eq!(stages(&out), vec![MultiStage::Failed, MultiStage::Done]);
    assert_eq!(out.shots[0].error.as_deref(), Some("install"));
    assert!(g.has("install b") && !g.has("apply a Dark"));

    let mut h = Fake::new();
    h.cancel_after_apply = true;
    let out = run(&h, &["a", "b"], None);
    assert!(out.shots.iter().all(|s| s.stage == MultiStage::Cancelled));
    assert!(h.has("restore a") && !h.has("capture a"));

    let none = run(&Fake::new(), &[], None);
    assert!(none.shots.is_empty() && none.restore_failed.is_empty());
}

#[test]
fn multi_ui_helpers() {
    assert_eq!(shot_file_name("emulator 5554/x", "dark"), "emulator-5554-x-dark.png");
    assert_eq!(shot_file_name("", "font"), "device-font.png");
    assert_eq!(ratio_of(Some(1080.0), Some(2400.0)), "1080 / 2400");
    assert_eq!(ratio_of(Some(0.0), Some(1.0)), "9 / 19.5");
    assert_eq!(stage_tone(MultiStage::Capturing), "busy");
    assert_eq!(stage_tone(MultiStage::Waiting), "wait");
    assert_eq!(stage_tone(MultiStage::Cancelled), "muted");
    let sel: Vec<String> = vec!["a".into(), "b".into()];
    assert_eq!(pick_toggle(&sel, "a", 3), vec!["b"]);
    assert_eq!(pick_toggle(&sel, "c", 3), vec!["a", "b", "c"]);
    assert_eq!(pick_toggle(&sel, "c", 2), vec!["a", "b"]);
}

#[test]
fn multi_deps_pure_parts() {
    let issue = |code: &str, detail: Option<&str>| EnvIssue { code: code.into(), detail: detail.map(String::from) };
    assert_eq!(issue_text(None), "build");
    assert_eq!(issue_text(Some(&issue("install", Some("signature")))), "install-signature");
    assert_eq!(issue_text(Some(&issue("build", Some("x")))), "build");

    let found = || Ok(info());
    let fail = |i: EnvIssue| BuildOutcome { ok: false, failure: Some(i) };
    assert_eq!(resolve_build(&BuildOutcome { ok: true, failure: None }, found), BuildResult::Ok(info()));
    assert_eq!(resolve_build(&fail(issue("build", None)), || panic!("no lookup")), BuildResult::Fail { error: "build".into(), built: None });
    assert_eq!(resolve_build(&fail(issue("install", Some("signature"))), found), BuildResult::Fail { error: "install-signature".into(), built: Some(info()) });
    assert_eq!(resolve_build(&fail(issue("install", Some("apk-missing"))), || panic!("no lookup")), BuildResult::Fail { error: "install-apk-missing".into(), built: None });
    assert_eq!(resolve_build(&BuildOutcome { ok: true, failure: None }, || Err("apk-gone".into())), BuildResult::Fail { error: "apk-gone".into(), built: None });

    let acts = [ManifestActivity { activity: "dev.x.Other".into(), launcher: false }, ManifestActivity { activity: "dev.x.Main".into(), launcher: true }];
    assert_eq!(assemble_info(Ok(("/p/app.apk".into(), "dev.x".into())), Some(&acts)).unwrap().activity.as_deref(), Some("dev.x.Main"));
    assert_eq!(assemble_info(Ok(("a".into(), "b".into())), None).unwrap().activity, None);
    assert_eq!(assemble_info(Err("e".into()), None), Err("e".into()));
    assert_eq!(open_spec(&BuildInfo { apk: "x".into(), app_id: "dev.x".into(), activity: None }), Err("no-launcher".into()));
    assert_eq!(open_spec(&info()).unwrap().activity, "dev.x.Main");
}

#[test]
fn panes_and_prompts() {
    let pane = |preset: &str, state: &str, cwd: &str, focused: f64| PaneRef { kind: None, preset: preset.into(), agent: None, state: state.into(), cwd: Some(cwd.into()), focused_at: Some(focused) };
    let panes = vec![pane("claude", "running", "C:\\app\\sub", 1.0), pane("codex", "running", "c:/app", 5.0), pane("shell", "running", "C:\\app", 9.0), pane("claude", "starting", "C:\\app", 7.0), pane("claude", "running", "D:\\other", 8.0)];
    assert_eq!(agent_pane_for(&panes, "C:\\app").map(|p| p.preset.as_str()), Some("codex"));
    assert_eq!(handoff_pane_for(&panes, Some("E:\\none")).map(|p| p.focused_at), Some(Some(8.0)));
    assert!(agent_pane_for(&panes, "E:\\none").is_none());

    assert_eq!(file_mention("C:\\app\\lib\\a b.dart", Some("C:\\APP"), true), "@\"lib/a b.dart\"");
    assert_eq!(file_mention("/x/y.kt", Some("/x"), false), "@y.kt");
    assert_eq!(file_mention("/other/y.kt", Some("/x"), false), "@/other/y.kt");
    let e = BuildError { file: "/x/lib/main.dart".into(), line: 5.0, col: 3.0, message: " Expected ';'\n  here ".into() };
    assert_eq!(error_prompt(&e, Some("/x"), false), "@lib/main.dart:5:3 Expected ';' here");
}

#[test]
fn env_rows_round_trip() {
    let env = rows_to_env(&[EnvRow { key: " A ".into(), value: "1".into() }, EnvRow { key: " ".into(), value: "x".into() }]);
    assert_eq!(env.get("A").map(String::as_str), Some("1"));
    assert_eq!(env_rows(&env), vec![EnvRow { key: "A".into(), value: "1".into() }]);
}
