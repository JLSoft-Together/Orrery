use super::case_plan::{case_md, clean_args, clean_note, crash_items, logcat_args, seg_args, seg_remote, stop_args, timeline, version_of, LIVE_MAX, LOG_LINES_MAX, MARKS_MAX, SEGS_MAX, SEG_S};
use super::crash_sig::{crashes, row_of, Row};
use super::{clean_label, fail, qa_dir, Mask, EVENT};
use crate::devices::manager::DeviceManager;
use crate::devices::parse::is_ok;
use crate::devices::perf::{parse_gfxinfo, Parsed};
use crate::qa_checklist::parse::is_stamp;
use crate::run::proc::{kill_pid_only, pump_lines};
use crate::util::{now_ms, path_str, write_atomic};
use crate::Emitter;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const CMD_MS: u64 = 15_000;
const PULL_MS: u64 = 180_000;
const STOP_WAIT: Duration = Duration::from_secs(8);
const CASES_LIST_MAX: usize = 50;
const CASE_FILE_MAX: u64 = 4 * 1024 * 1024;

struct Live {
    root: String,
    package: String,
    stamp: String,
    label: String,
    ts: u64,
    started: i64,
    marks: Mutex<Vec<Value>>,
    log: Arc<Mutex<(VecDeque<Row>, bool)>>,
    log_pid: Option<u32>,
    stop: Arc<AtomicBool>,
    segs: Arc<AtomicUsize>,
    rec: Mutex<Option<std::thread::JoinHandle<()>>>,
}

pub struct Cases {
    m: Arc<DeviceManager>,
    emitter: Emitter,
    mask: Mask,
    live: Mutex<HashMap<String, Arc<Live>>>,
}

fn is_pkg(p: &str) -> bool {
    crate::devices::toggles::is_package(p)
}

impl Cases {
    pub fn new(m: Arc<DeviceManager>, emitter: Emitter, mask: Mask) -> Arc<Self> {
        Arc::new(Cases { m, emitter, mask, live: Mutex::new(HashMap::new()) })
    }

    fn shell(&self, id: &str, args: &[&str]) -> String {
        let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        self.m.adb.shell(id, &a, Some(CMD_MS)).map(|c| c.out).unwrap_or_default()
    }

    pub fn state(&self) -> Value {
        let live = self.live.lock().unwrap();
        let list: Vec<Value> = live.iter().map(|(dev, l)| json!({"device": dev, "root": l.root, "package": l.package, "stamp": l.stamp, "startedAt": l.started, "marks": l.marks.lock().unwrap().clone(), "segments": l.segs.load(Ordering::SeqCst)})).collect();
        json!({"ok": true, "live": list, "segMs": SEG_S * 1000, "segsMax": SEGS_MAX})
    }

    pub fn start(self: &Arc<Self>, root: &str, req: &Value) -> Value {
        let Some(device) = req["device"].as_str().filter(|d| crate::devices::ipc::is_id(&json!(d))).map(str::to_string) else { return fail("device") };
        let Some(package) = req["package"].as_str().filter(|p| is_pkg(p)).map(str::to_string) else { return fail("package") };
        let Some(stamp) = req["stamp"].as_str().filter(|s| is_stamp(s)).map(str::to_string) else { return fail("invalid") };
        let label = clean_label(req["label"].as_str().unwrap_or(""));
        {
            let live = self.live.lock().unwrap();
            if live.contains_key(&device) {
                return fail("busy");
            }
            if live.len() >= LIVE_MAX {
                return fail("limit");
            }
        }
        let ready = self.m.ready_check(&device);
        if !is_ok(&ready) {
            return ready;
        }
        let ts = now_ms() as u64;
        self.shell(&device, &["dumpsys", "gfxinfo", &package, "reset"]);
        let log: Arc<Mutex<(VecDeque<Row>, bool)>> = Arc::new(Mutex::new((VecDeque::new(), false)));
        let log_pid = self.m.adb.spawn_adb(&device, &logcat_args(), false).map(|mut child| {
            let pid = child.id();
            if let Some(out) = child.stdout.take() {
                let log = log.clone();
                pump_lines(out, move |line| {
                    let mut l = log.lock().unwrap();
                    l.0.push_back(row_of(line, now_ms() as i64));
                    if l.0.len() > LOG_LINES_MAX {
                        l.0.pop_front();
                        l.1 = true;
                    }
                });
            }
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            pid
        });
        let stop = Arc::new(AtomicBool::new(false));
        let segs = Arc::new(AtomicUsize::new(0));
        let live = Arc::new(Live { root: root.to_string(), package, stamp, label, ts, started: now_ms() as i64, marks: Mutex::new(Vec::new()), log, log_pid, stop: stop.clone(), segs: segs.clone(), rec: Mutex::new(None) });
        let (me, dev) = (self.clone(), device.clone());
        let handle = std::thread::spawn(move || me.record_loop(&dev, ts, &stop, &segs));
        *live.rec.lock().unwrap() = Some(handle);
        self.live.lock().unwrap().insert(device.clone(), live.clone());
        self.emit(json!({"type": "case-start", "device": device, "root": root, "startedAt": live.started}));
        json!({"ok": true, "startedAt": live.started, "segMs": SEG_S * 1000, "segsMax": SEGS_MAX})
    }

    fn record_loop(&self, id: &str, ts: u64, stop: &AtomicBool, segs: &AtomicUsize) {
        for n in 0..SEGS_MAX {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            let Some(mut child) = self.m.adb.spawn_shell(id, &seg_args(ts, n)) else { return };
            segs.store(n + 1, Ordering::SeqCst);
            let began = std::time::Instant::now();
            let _ = child.wait();
            if began.elapsed() < Duration::from_secs(2) && !stop.load(Ordering::SeqCst) {
                segs.store(n, Ordering::SeqCst);
                self.emit(json!({"type": "case-video-lost", "device": id}));
                return;
            }
        }
        self.emit(json!({"type": "case-video-full", "device": id}));
    }

    fn emit(&self, v: Value) {
        let mut v = v;
        v["kind"] = json!("case");
        self.emitter.emit(EVENT, v);
    }

    pub fn mark(&self, device: &str, note: &str) -> Value {
        let live = self.live.lock().unwrap().get(device).cloned();
        let Some(l) = live else { return fail("invalid") };
        let mut marks = l.marks.lock().unwrap();
        if marks.len() >= MARKS_MAX {
            return fail("limit");
        }
        let ms = now_ms() as i64 - l.started;
        marks.push(json!({"ms": ms, "note": (self.mask)(&clean_note(note).chars().take(200).collect::<String>())}));
        json!({"ok": true, "ms": ms, "count": marks.len()})
    }

    fn halt(&self, device: &str, l: &Live) {
        l.stop.store(true, Ordering::SeqCst);
        self.shell(device, &stop_args(l.ts).iter().map(String::as_str).collect::<Vec<_>>());
        let handle = l.rec.lock().unwrap().take();
        if let Some(h) = handle {
            let deadline = std::time::Instant::now() + STOP_WAIT;
            while !h.is_finished() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(150));
            }
        }
        if let Some(p) = l.log_pid {
            kill_pid_only(p);
        }
    }

    pub fn cancel(&self, device: &str) -> Value {
        let live = self.live.lock().unwrap().remove(device);
        let Some(l) = live else { return fail("invalid") };
        self.halt(device, &l);
        self.shell(device, &clean_args(l.ts).iter().map(String::as_str).collect::<Vec<_>>());
        self.emit(json!({"type": "case-end", "device": device, "cancelled": true}));
        json!({"ok": true})
    }

    pub fn stop(&self, device: &str, note: &str) -> Value {
        let live = self.live.lock().unwrap().remove(device);
        let Some(l) = live else { return fail("invalid") };
        self.halt(device, &l);
        let ended = now_ms() as i64;
        let dir = qa_dir(&l.root).join("cases").join(&l.stamp);
        if std::fs::create_dir_all(&dir).is_err() {
            self.shell(device, &clean_args(l.ts).iter().map(String::as_str).collect::<Vec<_>>());
            return fail("write-failed");
        }
        let mut videos = Vec::new();
        for n in 0..l.segs.load(Ordering::SeqCst) {
            let local = dir.join(format!("video-{}.mp4", n + 1));
            let ok = self.m.adb.pull(device, &seg_remote(l.ts, n), &path_str(&local), PULL_MS).is_some_and(|c| c.code == Some(0) && !c.timed_out) && crate::devices::recorder::file_complete(&local);
            if ok {
                videos.push(local.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default());
            } else {
                let _ = std::fs::remove_file(&local);
            }
        }
        self.shell(device, &clean_args(l.ts).iter().map(String::as_str).collect::<Vec<_>>());
        let jank = match parse_gfxinfo(&self.shell(device, &["dumpsys", "gfxinfo", &l.package]), &l.package) {
            Parsed::Got(v) => v,
            _ => Value::Null,
        };
        let (version_name, version_code) = version_of(&self.shell(device, &["dumpsys", "package", &l.package]));
        let model = self.shell(device, &["getprop", "ro.product.model"]).trim().to_string();
        let android = self.shell(device, &["getprop", "ro.build.version.release"]).trim().to_string();
        let (rows, truncated): (Vec<Row>, bool) = {
            let g = l.log.lock().unwrap();
            (g.0.iter().cloned().collect(), g.1)
        };
        let found = crashes(&rows);
        let crash_list = crash_items(&found, &l.package, l.started, &*self.mask);
        let log_text: String = rows.iter().map(|r| {
            let lvl = r.level.map(|c| format!("{c} ")).unwrap_or_default();
            let tag = r.tag.as_deref().map(|t| format!("{t}: ")).unwrap_or_default();
            format!("+{:>8} {lvl}{tag}{}\n", r.at - l.started, (self.mask)(&r.text))
        }).collect();
        let _ = write_atomic(&dir.join("log.txt"), &log_text);
        let marks = l.marks.lock().unwrap().clone();
        let duration = ended - l.started;
        let tl = timeline(duration, &marks, &crash_list);
        let mut case = json!({
            "v": 1, "stamp": l.stamp, "package": l.package, "startedAt": l.started, "endedAt": ended, "durationMs": duration,
            "device": {"label": l.label, "model": Some(model).filter(|s| !s.is_empty()), "android": Some(android).filter(|s| !s.is_empty())},
            "build": {"versionName": version_name, "versionCode": version_code},
            "videos": videos, "segMs": SEG_S * 1000, "marks": marks, "crashes": crash_list, "timeline": tl, "jank": jank,
            "note": (self.mask)(&clean_note(note)), "logFile": "log.txt", "logLines": rows.len(), "logTruncated": truncated,
        });
        let _ = write_atomic(&dir.join("case.md"), &case_md(&case));
        let _ = write_atomic(&dir.join("case.json"), &serde_json::to_string_pretty(&case).unwrap_or_default());
        case["dir"] = json!(path_str(&dir));
        self.emit(json!({"type": "case-end", "device": device}));
        json!({"ok": true, "case": case})
    }

    pub fn list(&self, root: &str) -> Value {
        let base = qa_dir(root).join("cases");
        let mut names: Vec<String> = std::fs::read_dir(&base).map(|rd| rd.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| is_stamp(n)).collect()).unwrap_or_default();
        names.sort();
        names.reverse();
        let list: Vec<Value> = names
            .into_iter()
            .take(CASES_LIST_MAX)
            .filter_map(|n| {
                let c = read_case(&base.join(&n))?;
                Some(json!({"stamp": n, "package": c["package"], "startedAt": c["startedAt"], "durationMs": c["durationMs"], "crashes": c["crashes"].as_array().map(|a| a.len()).unwrap_or(0), "marks": c["marks"].as_array().map(|a| a.len()).unwrap_or(0), "device": c["device"]["label"]}))
            })
            .collect();
        json!({"ok": true, "dir": path_str(&base), "cases": list})
    }

    pub fn read(&self, root: &str, stamp: &Value) -> Value {
        let Some(stamp) = stamp.as_str().filter(|s| is_stamp(s)) else { return fail("invalid") };
        let dir = qa_dir(root).join("cases").join(stamp);
        match read_case(&dir) {
            Some(mut c) => {
                c["dir"] = json!(path_str(&dir));
                json!({"ok": true, "case": c})
            }
            None => fail("missing"),
        }
    }

    pub fn case_file(&self, root: &str, stamp: &Value) -> Option<PathBuf> {
        let stamp = stamp.as_str().filter(|s| is_stamp(s))?;
        let f = qa_dir(root).join("cases").join(stamp).join("case.md");
        f.is_file().then_some(f)
    }

    pub fn dispose(&self) {
        let all: Vec<(String, Arc<Live>)> = self.live.lock().unwrap().drain().collect();
        for (dev, l) in all {
            l.stop.store(true, Ordering::SeqCst);
            self.shell(&dev, &stop_args(l.ts).iter().map(String::as_str).collect::<Vec<_>>());
            if let Some(p) = l.log_pid {
                kill_pid_only(p);
            }
        }
    }
}

fn read_case(dir: &Path) -> Option<Value> {
    let f = dir.join("case.json");
    let m = std::fs::metadata(&f).ok()?;
    if !m.is_file() || m.len() > CASE_FILE_MAX {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(f).ok()?).ok()
}
