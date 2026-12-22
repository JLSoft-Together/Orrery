use super::plan::{pick_output, Artifact, BUILD_TIMEOUT_MS};
use super::{file_sha256, list_outputs};
use crate::preview::format::Resolved;
use crate::run::android::apk::find_apk_in;
use crate::run::android::deps::FsEnvDeps;
use crate::run::android::env::{android_env_with, gradlew_spawn, AndroidEnvOpts};
use crate::run::before::{resolve_for, run_before_launch};
use crate::run::build_only::{build_vars, flutter_build_argv, is_flutter_build};
use crate::run::flutter::env::{find_flutter_sdk, flutter_spawn, sdk_settings, FlutterEnvOpts};
use crate::run::flutter::runner::sdk_tool;
use crate::run::proc::{kill_pid, pump_lines, spawn, SpawnSpec};
use crate::run::types::{ApkMeta, Env, EnvIssue, RunContext, Runner, SessionPatch};
use crate::util::{fmt_bytes, now_ms};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

const EXIT_GRACE_MS: u64 = 1_500;
const STOP_GRACE_MS: u64 = 3_000;
const FRESH_SLACK_MS: f64 = 2_000.0;
const BLOCKING: [&str; 5] = ["sdk-missing", "jdk-missing", "jdk-old", "gradlew-missing", "gradlew-not-executable"];

pub struct ReleaseRunner {
    ctx: RunContext,
    pid: AtomicU32,
    stopping: AtomicBool,
    timed_out: Arc<AtomicBool>,
    done: Arc<(Mutex<bool>, Condvar)>,
}

pub fn create(ctx: RunContext) -> Arc<dyn Runner> {
    Arc::new(ReleaseRunner { ctx, pid: AtomicU32::new(0), stopping: AtomicBool::new(false), timed_out: Arc::new(AtomicBool::new(false)), done: Arc::new((Mutex::new(false), Condvar::new())) })
}

fn timeout_ms(cfg: &serde_json::Value) -> u64 {
    cfg["timeoutMs"].as_u64().filter(|t| *t > 0 && *t <= BUILD_TIMEOUT_MS).unwrap_or(BUILD_TIMEOUT_MS)
}

struct SetAside {
    apk: PathBuf,
    kept: PathBuf,
}

impl SetAside {
    fn of(apk: &str) -> Option<SetAside> {
        let apk = PathBuf::from(apk);
        let mut name = apk.file_name()?.to_os_string();
        name.push(".previous");
        let kept = apk.with_file_name(name);
        std::fs::rename(&apk, &kept).ok()?;
        Some(SetAside { apk, kept })
    }
}

impl Drop for SetAside {
    fn drop(&mut self) {
        let _ = if self.apk.exists() { std::fs::remove_file(&self.kept) } else { std::fs::rename(&self.kept, &self.apk) };
    }
}

fn built_since(path: &str, started: f64) -> bool {
    let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    modified.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).is_some_and(|d| d.as_millis() as f64 + FRESH_SLACK_MS >= started)
}

impl ReleaseRunner {
    fn argv(&self, masked: bool) -> Vec<String> {
        let ctx = &self.ctx;
        if is_flutter_build(&ctx.config) {
            return flutter_build_argv(&ctx.config, &build_vars(&ctx.config, &ctx.root, &ctx.env, masked));
        }
        ctx.config["argv"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
    }

    fn before_build(&self) -> bool {
        let ctx = &self.ctx;
        if !is_flutter_build(&ctx.config) || ctx.cfg_before().is_empty() {
            return true;
        }
        ctx.hooks.state("before-launch", SessionPatch::default());
        let dir = ctx.cfg_str("cwd");
        let (project_setting, setting) = sdk_settings(&ctx.settings, &dir, ctx.win);
        let opts = FlutterEnvOpts { project_setting, setting, env: ctx.env.clone(), win: ctx.win, home: ctx.home.clone(), ..Default::default() };
        let sdk = find_flutter_sdk(&dir, &opts).sdk;
        let resolve = |head: &str| sdk.as_deref().and_then(|s| sdk_tool(s, head, ctx.win, &ctx.env)).or_else(|| resolve_for(ctx, head));
        run_before_launch(ctx, &resolve, &|p| self.pid.store(p.unwrap_or(0), Ordering::SeqCst), &|| self.stopping.load(Ordering::SeqCst))
    }

    fn spec(&self) -> Result<(Resolved, String, Env), EnvIssue> {
        let ctx = &self.ctx;
        let args = self.argv(false);
        let mut env = Env::new();
        if ctx.cfg_str("projectKind") == "flutter" {
            let dir = ctx.cfg_str("cwd");
            let (project_setting, setting) = sdk_settings(&ctx.settings, &dir, ctx.win);
            let opts = FlutterEnvOpts { project_setting, setting, env: ctx.env.clone(), win: ctx.win, home: ctx.home.clone(), ..Default::default() };
            let found = find_flutter_sdk(&dir, &opts);
            let Some(sdk) = found.sdk else { return Err(EnvIssue::with("spawn", found.issues.first().map(|i| i.code.clone()).unwrap_or_else(|| "flutter-missing".into()))) };
            let spec = flutter_spawn(&sdk, &args, ctx.win, &ctx.env).ok_or_else(|| EnvIssue::new("bad-arg"))?;
            env.extend(ctx.cfg_env());
            return Ok((spec, dir, env));
        }
        let root = ctx.cfg_str("gradleRoot");
        let opts = AndroidEnvOpts { sdk_setting: ctx.settings.android_sdk.clone(), jdk_setting: ctx.settings.jdk.clone(), env: ctx.env.clone(), win: ctx.win, home: ctx.home.clone(), trusted: true, repo_root: None };
        let info = android_env_with(&root, &opts, &FsEnvDeps);
        if let Some(issue) = info.issues.iter().find(|i| BLOCKING.contains(&i.code.as_str())) {
            return Err(issue.clone());
        }
        if let Some(j) = &info.jdk {
            env.insert("JAVA_HOME".into(), j.clone());
        }
        if let Some(s) = &info.sdk {
            env.insert("ANDROID_HOME".into(), s.clone());
        }
        if let Some(note) = &info.jdk_note {
            ctx.hooks.log("build", note, None, None);
        }
        let spec = gradlew_spawn(&root, &args, ctx.win, &ctx.env).ok_or_else(|| EnvIssue::new("bad-arg"))?;
        Ok((spec, root, env))
    }

    fn watch_timeout(&self, pid: u32, limit: u64) {
        let done = self.done.clone();
        let timed_out = self.timed_out.clone();
        std::thread::spawn(move || {
            let (lock, cv) = &*done;
            let start = Instant::now();
            let mut finished = lock.lock().unwrap_or_else(|e| e.into_inner());
            while !*finished {
                let left = Duration::from_millis(limit).saturating_sub(start.elapsed());
                if left.is_zero() {
                    timed_out.store(true, Ordering::SeqCst);
                    kill_pid(pid, false);
                    return;
                }
                finished = cv.wait_timeout(finished, left).unwrap_or_else(|e| e.into_inner()).0;
            }
        });
    }

    fn finish(&self) {
        let (lock, cv) = &*self.done;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
        cv.notify_all();
    }

    fn exec(&self, spec: &Resolved, cwd: &str, extra: Env) -> Option<i32> {
        let ctx = &self.ctx;
        let s = SpawnSpec { file: spec.file.clone(), args: spec.args.clone(), cwd: cwd.to_string(), env: extra, verbatim: spec.verbatim, ..Default::default() };
        let Ok(mut child) = spawn(&s, &ctx.env) else { return None };
        let pid = child.id();
        self.pid.store(pid, Ordering::SeqCst);
        if self.stopping.load(Ordering::SeqCst) {
            kill_pid(pid, false);
        }
        self.watch_timeout(pid, timeout_ms(&ctx.config));
        let (tx, rx) = mpsc::channel::<()>();
        for pipe in [child.stdout.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>), child.stderr.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>)].into_iter().flatten() {
            let hooks = ctx.hooks.clone();
            let tx = tx.clone();
            let h = pump_lines(pipe, move |text| hooks.log("build", text, None, None));
            std::thread::spawn(move || {
                let _ = h.join();
                let _ = tx.send(());
            });
        }
        drop(tx);
        let code = child.wait().ok().and_then(|s| s.code());
        for _ in 0..2 {
            if rx.recv_timeout(Duration::from_millis(EXIT_GRACE_MS)).is_err() {
                break;
            }
        }
        self.finish();
        self.pid.store(0, Ordering::SeqCst);
        code
    }

    fn run(&self) {
        let ctx = &self.ctx;
        let hooks = &ctx.hooks;
        let Some(artifact) = Artifact::parse(&ctx.cfg_str("artifact")) else { return hooks.fail(EnvIssue::new("bad-arg")) };
        let passed = self.before_build();
        if self.stopping.load(Ordering::SeqCst) {
            return hooks.state("cancelled", SessionPatch::default());
        }
        if !passed {
            return hooks.fail(EnvIssue::new("before-launch"));
        }
        hooks.state("building", SessionPatch { progress: Some(Some(ctx.cfg_str("name"))), ..Default::default() });
        let (spec, cwd, extra) = match self.spec() {
            Ok(x) => x,
            Err(e) => return hooks.fail(e),
        };
        let shown = self.argv(true).join(" ");
        let head = if ctx.cfg_str("projectKind") == "flutter" { "flutter" } else { "gradlew" };
        hooks.log("build", &format!("> {head} {shown}"), None, None);
        let _aside = ctx.config["buildDir"].as_str().and_then(|dir| find_apk_in(dir, &ctx.cfg_str("variant"))).and_then(|old| SetAside::of(&old.apk));
        let started = now_ms();
        let code = self.exec(&spec, &cwd, extra);
        if self.timed_out.load(Ordering::SeqCst) {
            return hooks.fail(EnvIssue::with("timeout", (timeout_ms(&ctx.config) / 60_000).to_string()));
        }
        if self.stopping.load(Ordering::SeqCst) {
            return hooks.state("cancelled", SessionPatch::default());
        }
        match code {
            None => return hooks.fail(EnvIssue::new("spawn")),
            Some(0) => {}
            Some(c) => return hooks.fail(EnvIssue::with("build", c.to_string())),
        }
        if let Some(build_dir) = ctx.config["buildDir"].as_str() {
            let variant = ctx.cfg_str("variant");
            let Some(found) = find_apk_in(build_dir, &variant).filter(|f| built_since(&f.apk, started)) else { return hooks.fail(EnvIssue::with("build", "output-missing")) };
            let size = std::fs::metadata(&found.apk).map_or(0, |m| m.len());
            let apk = ApkMeta { path: found.apk, size, application_id: found.application_id, variant };
            return hooks.state("stopped", SessionPatch { apk: Some(apk), progress: Some(None), ..Default::default() });
        }
        let dirs: Vec<String> = ctx.config["outDirs"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
        let flavor = ctx.config["flavor"].as_str();
        let Some(out) = pick_output(&list_outputs(&dirs), artifact, started, flavor) else { return hooks.fail(EnvIssue::with("build", "output-missing")) };
        let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
        hooks.log("build", &format!("Output: {out}"), None, None);
        hooks.log("build", &format!("Size: {}", fmt_bytes(size as f64)), None, None);
        if let Some(sha) = file_sha256(&out) {
            hooks.log("build", &format!("SHA-256: {sha}"), None, None);
        }
        let apk = ApkMeta { path: out, size, application_id: ctx.cfg_str("appId"), variant: ctx.cfg_str("variant") };
        hooks.state("stopped", SessionPatch { apk: Some(apk), progress: Some(None), ..Default::default() });
    }
}

impl Runner for ReleaseRunner {
    fn start(&self) {
        self.run();
        self.finish();
    }

    fn stop(&self) {
        if self.stopping.swap(true, Ordering::SeqCst) {
            return;
        }
        let pid = self.pid.load(Ordering::SeqCst);
        if pid == 0 {
            return;
        }
        self.ctx.hooks.state("stopping", SessionPatch::default());
        kill_pid(pid, false);
        let start = Instant::now();
        while self.pid.load(Ordering::SeqCst) == pid && start.elapsed() < Duration::from_millis(STOP_GRACE_MS) {
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn kill(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        let pid = self.pid.load(Ordering::SeqCst);
        if pid != 0 {
            kill_pid(pid, true);
        }
    }
}

#[cfg(all(test, unix))]
#[path = "runner_tests.rs"]
mod tests;
