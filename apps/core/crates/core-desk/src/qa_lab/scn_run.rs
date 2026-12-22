use super::scenario::{clean_result, is_flow_name, log_marks, parse_driver, prune, qa_md, scenario_files, summary, DRIVER, FLOWS_MAX, KEEP_RUNS, MARKER};
use super::{fail, qa_dir, Mask, EVENT};
use crate::devices::manager::DeviceManager;
use crate::qa_checklist::parse::is_stamp;
use crate::run::proc::{kill_pid, pump_lines, spawn, SpawnSpec};
use crate::run::types::Env;
use crate::util::write_atomic;
use crate::Emitter;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const FLOW_TIMEOUT: Duration = Duration::from_secs(600);
const OUT_MAX: usize = 4 * 1024 * 1024;
const FILE_MAX: u64 = 256 * 1024;
const IMAGE_MAX: u64 = 12 * 1024 * 1024;
const LOG_READ_MAX: u64 = 8 * 1024 * 1024;

struct Job {
    pid: Arc<Mutex<Option<u32>>>,
    stop: Arc<AtomicBool>,
}

pub struct Scenarios {
    m: Arc<DeviceManager>,
    emitter: Emitter,
    mask: Mask,
    jobs: Mutex<HashMap<String, Job>>,
}

fn script_path() -> Option<PathBuf> {
    let var = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    let base = var("CLAUDE_CONFIG_DIR").map(PathBuf::from).or_else(|| var("HOME").or_else(|| var("USERPROFILE")).map(|h| PathBuf::from(h).join(".claude")))?;
    let p = base.join("jin").join("scripts").join("qa-run.mjs");
    p.is_file().then_some(p)
}

fn node_path(env: &Env) -> Option<String> {
    let exe = if cfg!(windows) { "node.exe" } else { "node" };
    let sep = if cfg!(windows) { ';' } else { ':' };
    let path = env.get("PATH").or_else(|| env.get("Path")).cloned().unwrap_or_default();
    let mut dirs: Vec<PathBuf> = path.split(sep).filter(|d| !d.is_empty()).map(PathBuf::from).collect();
    if !cfg!(windows) {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    }
    dirs.into_iter().map(|d| d.join(exe)).find(|p| p.is_file()).map(|p| crate::util::path_str(&p))
}

fn read_small(p: &Path, max: u64) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    (m.is_file() && m.len() <= max).then(|| std::fs::read_to_string(p).ok()).flatten()
}

impl Scenarios {
    pub fn new(m: Arc<DeviceManager>, emitter: Emitter, mask: Mask) -> Arc<Self> {
        Arc::new(Scenarios { m, emitter, mask, jobs: Mutex::new(HashMap::new()) })
    }

    pub fn list(&self, root: &str) -> Value {
        let dir = qa_dir(root);
        let names: Vec<String> = std::fs::read_dir(&dir).map(|rd| rd.filter_map(|e| e.ok()).filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default();
        let list: Vec<Value> = scenario_files(names)
            .into_iter()
            .take(200)
            .map(|(flow, name)| {
                let file = dir.join(&name);
                let s = read_small(&file, FILE_MAX).map(|t| summary(&t, name.ends_with(".json"))).unwrap_or_else(|| super::scenario::Summary { error: Some("read".into()), ..Default::default() });
                json!({"flow": flow, "file": crate::util::path_str(&file), "name": s.name, "package": s.package, "ops": s.ops, "error": s.error})
            })
            .collect();
        let env = &self.m.adb.env;
        json!({"ok": true, "dir": crate::util::path_str(&dir), "scenarios": list, "runner": script_path().is_some(), "node": node_path(env).is_some(), "running": self.jobs.lock().unwrap().contains_key(root), "last": self.last(root)})
    }

    fn last(&self, root: &str) -> Value {
        let runs = qa_dir(root).join("runs");
        let mut marked: Vec<String> = std::fs::read_dir(&runs).map(|rd| rd.filter_map(|e| e.ok()).filter(|e| e.path().join(MARKER).is_file()).filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default();
        marked.sort();
        marked.last().and_then(|s| read_small(&runs.join(s).join(MARKER), 4 * 1024 * 1024)).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
    }

    pub fn run(self: &Arc<Self>, root: &str, req: &Value) -> Value {
        let Some(stamp) = req["stamp"].as_str().filter(|s| is_stamp(s)) else { return fail("invalid") };
        let Some(device) = req["device"].as_str().filter(|d| crate::devices::ipc::is_id(&json!(d))) else { return fail("device") };
        let label = super::clean_label(req["label"].as_str().unwrap_or(""));
        let flows: Vec<String> = req["flows"].as_array().map(|a| a.iter().filter_map(Value::as_str).filter(|f| is_flow_name(f)).take(FLOWS_MAX).map(str::to_string).collect()).unwrap_or_default();
        if flows.is_empty() {
            return fail("invalid");
        }
        let Some(script) = script_path() else { return fail("no-runner") };
        let Some(node) = node_path(&self.m.adb.env) else { return fail("no-node") };
        let Some(adb) = self.m.resolve_adb() else { return fail("adb-missing") };
        if !crate::devices::parse::is_ok(&self.m.ready_check(device)) {
            return fail("not-connected");
        }
        let job = Job { pid: Arc::new(Mutex::new(None)), stop: Arc::new(AtomicBool::new(false)) };
        let (pid, stop) = (job.pid.clone(), job.stop.clone());
        {
            let mut jobs = self.jobs.lock().unwrap();
            if jobs.contains_key(root) {
                return fail("busy");
            }
            jobs.insert(root.to_string(), job);
        }
        let threshold = req["threshold"].as_f64().filter(|t| (0.0..=1.0).contains(t)).unwrap_or(0.02);
        let ctx = RunCtx { root: root.to_string(), stamp: stamp.to_string(), device: device.to_string(), label, flows, script, node, adb, threshold, pid, stop };
        let me = self.clone();
        std::thread::spawn(move || me.work(ctx));
        json!({"ok": true, "stamp": stamp})
    }

    fn env_for(&self, adb: &str) -> Env {
        let mut env = self.m.adb.env.clone();
        let sep = if cfg!(windows) { ";" } else { ":" };
        if let Some(dir) = Path::new(adb).parent() {
            let key = if env.contains_key("Path") && !env.contains_key("PATH") { "Path" } else { "PATH" };
            let old = env.get(key).cloned().unwrap_or_default();
            env.insert(key.into(), format!("{}{sep}{old}", crate::util::path_str(dir)));
        }
        env
    }

    fn emit(&self, root: &str, v: Value) {
        let mut v = v;
        v["root"] = json!(root);
        v["kind"] = json!("scenario");
        self.emitter.emit(EVENT, v);
    }

    fn work(self: Arc<Self>, c: RunCtx) {
        let run_root = qa_dir(&c.root).join("runs").join(&c.stamp);
        let env = self.env_for(&c.adb);
        let mut results: Vec<Value> = Vec::new();
        for flow in &c.flows {
            if c.stop.load(Ordering::SeqCst) {
                break;
            }
            self.emit(&c.root, json!({"type": "flow-start", "flow": flow, "stamp": c.stamp}));
            let run_dir = run_root.join(flow);
            self.m.agent.release(&c.device);
            let args = vec!["--input-type=module".into(), "-e".into(), DRIVER.into(), "--".into(), c.node.clone(), crate::util::path_str(&c.script), c.root.clone(), flow.clone(), c.device.clone(), crate::util::path_str(&run_dir), c.threshold.to_string()];
            let out = run_node(&c.node, &args, &c.root, &env, &c.pid, &c.stop);
            let parsed = parse_driver(&out);
            let result = match parsed {
                Some(v) if v["ok"].as_bool() == Some(true) => {
                    let mut r = clean_result(&v["result"], &*self.mask);
                    let log = r["logFile"].as_str().and_then(|f| read_small(Path::new(f), LOG_READ_MAX)).unwrap_or_default();
                    r["logMarks"] = json!(log_marks(&log, &*self.mask));
                    r
                }
                Some(v) => json!({"flow": flow, "ok": false, "error": v["error"].as_str().unwrap_or("runner"), "failures": [super::scenario::clip(&(self.mask)(v["detail"].as_str().unwrap_or("")), 300)], "steps": [], "shots": [], "crashes": []}),
                None => json!({"flow": flow, "ok": false, "error": if c.stop.load(Ordering::SeqCst) { "stopped" } else { "runner" }, "failures": [], "steps": [], "shots": [], "crashes": []}),
            };
            self.emit(&c.root, json!({"type": "flow-done", "flow": flow, "stamp": c.stamp, "result": result}));
            results.push(result);
        }
        let summary = json!({"stamp": c.stamp, "device": c.label, "flows": results, "stopped": c.stop.load(Ordering::SeqCst)});
        if std::fs::create_dir_all(&run_root).is_ok() {
            let _ = write_atomic(&run_root.join(MARKER), &serde_json::to_string(&summary).unwrap_or_default());
        }
        self.prune(&c.root);
        self.jobs.lock().unwrap().remove(&c.root);
        self.emit(&c.root, json!({"type": "end", "stamp": c.stamp, "summary": summary}));
    }

    fn prune(&self, root: &str) {
        let runs = qa_dir(root).join("runs");
        let marked: Vec<String> = std::fs::read_dir(&runs).map(|rd| rd.filter_map(|e| e.ok()).filter(|e| e.path().join(MARKER).is_file()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| is_stamp(n)).collect()).unwrap_or_default();
        for name in prune(marked, KEEP_RUNS) {
            let _ = std::fs::remove_dir_all(runs.join(name));
        }
    }

    pub fn stop(&self, root: &str) -> Value {
        let jobs = self.jobs.lock().unwrap();
        let Some(job) = jobs.get(root) else { return fail("invalid") };
        job.stop.store(true, Ordering::SeqCst);
        if let Some(p) = *job.pid.lock().unwrap() {
            kill_pid(p, false);
        }
        json!({"ok": true})
    }

    pub fn dispose(&self) {
        for job in self.jobs.lock().unwrap().values() {
            job.stop.store(true, Ordering::SeqCst);
            if let Some(p) = *job.pid.lock().unwrap() {
                kill_pid(p, false);
            }
        }
    }

    pub fn image(&self, root: &str, path: &Value) -> Value {
        let Some(p) = path.as_str().filter(|p| p.len() <= 4096 && p.to_ascii_lowercase().ends_with(".png")) else { return fail("invalid") };
        let Some(real) = crate::preview::paths::real_or_null(p) else { return fail("missing") };
        let base = qa_dir(root);
        let Some(base) = crate::preview::paths::real_or_null(&crate::util::path_str(&base)) else { return fail("missing") };
        if !crate::preview::paths::is_within(&base, &real) {
            return fail("outside");
        }
        match std::fs::metadata(&real) {
            Ok(m) if m.is_file() && m.len() <= IMAGE_MAX => {}
            _ => return fail("too-big"),
        }
        match std::fs::read(&real) {
            Ok(b) => {
                use base64::Engine;
                json!({"ok": true, "png": format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b))})
            }
            Err(_) => fail("missing"),
        }
    }

    pub fn export(&self, root: &str, req: &Value) -> Value {
        let (Some(stamp), Some(day)) = (req["stamp"].as_str().filter(|s| is_stamp(s)), req["day"].as_str().filter(|d| super::scenario::is_day(d))) else { return fail("invalid") };
        let Some(sum) = read_small(&qa_dir(root).join("runs").join(stamp).join(MARKER), 4 * 1024 * 1024).and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return fail("missing") };
        let flows = sum["flows"].as_array().cloned().unwrap_or_default();
        let md = qa_md(stamp, sum["device"].as_str().unwrap_or(""), &flows);
        let dir = Path::new(root).join(".planning").join("qa").join(day);
        if std::fs::create_dir_all(&dir).is_err() {
            return fail("write-failed");
        }
        let mut file = dir.join("QA.md");
        if file.exists() {
            file = dir.join(format!("QA-{stamp}.md"));
        }
        match write_atomic(&file, &md) {
            Ok(()) => json!({"ok": true, "file": crate::util::path_str(&file)}),
            Err(_) => fail("write-failed"),
        }
    }
}

struct RunCtx {
    root: String,
    stamp: String,
    device: String,
    label: String,
    flows: Vec<String>,
    script: PathBuf,
    node: String,
    adb: String,
    threshold: f64,
    pid: Arc<Mutex<Option<u32>>>,
    stop: Arc<AtomicBool>,
}

fn run_node(node: &str, args: &[String], cwd: &str, env: &Env, pid: &Arc<Mutex<Option<u32>>>, stop: &Arc<AtomicBool>) -> String {
    let spec = SpawnSpec { file: node.to_string(), args: args.to_vec(), cwd: cwd.to_string(), ..Default::default() };
    let Ok(mut child) = spawn(&spec, env) else { return String::new() };
    *pid.lock().unwrap() = Some(child.id());
    let out = Arc::new(Mutex::new(String::new()));
    let pumps: Vec<_> = [child.stdout.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>), child.stderr.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>)]
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, p)| {
            let out = out.clone();
            pump_lines(p, move |line| {
                if i == 0 {
                    let mut o = out.lock().unwrap();
                    if o.len() + line.len() < OUT_MAX {
                        o.push_str(line);
                        o.push('\n');
                    }
                }
            })
        })
        .collect();
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => break,
            Ok(None) => {}
        }
        if stop.load(Ordering::SeqCst) || started.elapsed() > FLOW_TIMEOUT {
            kill_pid(child.id(), false);
            let _ = child.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    for p in pumps {
        let _ = p.join();
    }
    *pid.lock().unwrap() = None;
    let text = out.lock().unwrap().clone();
    text
}
