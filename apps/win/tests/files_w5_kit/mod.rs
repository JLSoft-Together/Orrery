#![allow(dead_code)]

use gpui::{Entity, EntityInputHandler, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::FilesView;
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, Reply, publish};
use orrery_win::vm::prefs_store;
use std::time::Duration;
use orrery_win::vm::files::LocalFileSource;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Default)]
pub struct Disk {
    pub files: Mutex<BTreeMap<String, (String, f64)>>,
    pub dirs: Mutex<Vec<String>>,
    pub log: Mutex<Vec<(String, Value)>>,
    pub clock: Mutex<f64>,
    pub deny_write: Mutex<bool>,
    pub flaky_reads: Mutex<u32>,
    pub http_reply: Mutex<Option<Value>>,
    pub preview_url: Mutex<Option<Value>>,
    pub busy_writes: Mutex<u32>,
    pub full: Mutex<Vec<(String, Vec<Value>)>>,
}

fn slashed(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::String(s.replace('\\', "/")),
        Value::Array(a) => Value::Array(a.iter().map(slashed).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), slashed(x))).collect()),
        other => other.clone(),
    }
}

pub fn parent(p: &str) -> String {
    p.rsplit_once('/').map(|(d, _)| d.to_owned()).unwrap_or_default()
}

impl Disk {
    pub fn put(&self, path: &str, text: &str) {
        let m = self.tick();
        self.files.lock().insert(path.to_owned(), (text.to_owned(), m));
    }

    pub fn tick(&self) -> f64 {
        let mut c = self.clock.lock();
        *c += 10.0;
        *c
    }

    pub fn text(&self, path: &str) -> Option<String> {
        self.files.lock().get(path).map(|f| f.0.clone())
    }

    pub fn calls(&self, channel: &str) -> Vec<Value> {
        self.log.lock().iter().filter(|(c, _)| c == channel).map(|(_, a)| a.clone()).collect()
    }
}

impl Channels for Disk {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let normal: Vec<Value> = args.iter().map(slashed).collect();
        let args = &normal[..];
        self.log.lock().push((channel.to_owned(), args.first().cloned().unwrap_or(Value::Null)));
        self.full.lock().push((channel.to_owned(), args.to_vec()));
        let a = args.first().cloned().unwrap_or(Value::Null);
        let s = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        match channel {
            "ccm:list-dir" => {
                let dir = s("dir");
                let mut rows: Vec<Value> = self.dirs.lock().iter().filter(|d| parent(d) == dir).map(|d| json!({"name": d.rsplit('/').next(), "directory": true, "outOfRoot": false})).collect();
                rows.extend(self.files.lock().keys().filter(|f| parent(f) == dir).map(|f| json!({"name": f.rsplit('/').next(), "directory": false, "outOfRoot": false})));
                Ok(Value::Array(rows))
            }
            "ccm:watch" | "ccm:unwatch" => Ok(json!(true)),
            "ccm:read-file" => {
                let p = a.as_str().unwrap_or_default();
                {
                    let mut f = self.flaky_reads.lock();
                    if *f > 0 {
                        *f -= 1;
                        return Ok(json!({"kind": "missing", "path": p, "size": 0, "mtimeMs": 0}));
                    }
                }
                Ok(match self.files.lock().get(p) {
                    Some((t, m)) if t.contains('\u{fffd}') => json!({"kind": "text", "path": p, "text": t, "size": t.len(), "mtimeMs": m, "invalidUtf8": true}),
                    Some((t, m)) => json!({"kind": "text", "path": p, "text": t, "size": t.len(), "mtimeMs": m}),
                    None => json!({"kind": "missing", "path": p, "size": 0, "mtimeMs": 0}),
                })
            }
            "ccm:file-write" => {
                {
                    let mut b = self.busy_writes.lock();
                    if *b > 0 {
                        *b -= 1;
                        return Ok(json!({"ok": false, "error": "busy"}));
                    }
                }
                if *self.deny_write.lock() {
                    return Ok(json!({"ok": false, "error": "denied"}));
                }
                let p = s("path");
                let files = self.files.lock();
                let Some(cur) = files.get(&p).cloned() else { return Ok(json!({"ok": false, "error": "missing"})) };
                if a["expectedMtime"].as_f64().is_some_and(|e| (cur.1 - e).abs() > 0.5) {
                    return Ok(json!({"ok": false, "error": "conflict"}));
                }
                drop(files);
                let m = self.tick();
                self.files.lock().insert(p.clone(), (s("text"), m));
                Ok(json!({"ok": true, "path": p, "mtimeMs": m, "size": s("text").len()}))
            }
            "ccm:create-entry" => {
                let path = format!("{}/{}", s("parent"), s("name"));
                if self.files.lock().contains_key(&path) || self.dirs.lock().contains(&path) {
                    return Ok(json!({"ok": false, "error": "exists"}));
                }
                if s("kind") == "directory" {
                    self.dirs.lock().push(path.clone());
                } else {
                    self.put(&path, "");
                }
                Ok(json!({"ok": true, "path": path}))
            }
            "ccm:rename-entry" => {
                let from = s("path");
                let to = format!("{}/{}", parent(&from), s("name"));
                let moved = self.files.lock().remove(&from);
                if let Some(f) = moved {
                    self.files.lock().insert(to, f);
                    return Ok(json!({"ok": true}));
                }
                Ok(json!({"ok": false, "error": "missing"}))
            }
            "ccm:trash-entry" => {
                let from = s("path");
                self.files.lock().remove(&from);
                self.dirs.lock().retain(|d| *d != from);
                Ok(json!({"ok": true}))
            }
            "ccm:http-send" => Ok(self.http_reply.lock().clone().unwrap_or(json!({"ok": false, "error": "declined"}))),
            "ccm:preview-url" => Ok(self.preview_url.lock().clone().unwrap_or(Value::Null)),
            "ccm:http-cancel" => Ok(json!(true)),
            _ => Err(ChannelError::NotPorted(channel.to_owned())),
        }
    }
}

pub fn setup<'a>(disk: &Arc<Disk>, cx: &'a mut TestAppContext) -> (Entity<FilesView>, &'a mut VisualTestContext) {
    let hub: Arc<dyn Channels> = disk.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(800.0)));
    vcx.run_until_parked();
    (view, vcx)
}

pub fn world(cx: &mut TestAppContext) -> (Arc<Disk>, Entity<FilesView>, &mut VisualTestContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/a.rs", "pub struct A;\nfn main() {}\n");
    disk.put("/r/b.txt", "bee\n");
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    cx.run_until_parked();
    (disk, view, cx)
}

pub fn paint(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        let drawn = window.draw(cx);
        drawn.clear(cx);
    });
}

pub fn start_edit(view: &Entity<FilesView>, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| v.begin_edit(cx));
    paint(cx);
}

pub fn type_text(view: &Entity<FilesView>, s: &str, cx: &mut VisualTestContext) {
    let ed = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| ed.update(app, |e, cx| e.replace_text_in_range(None, s, window, cx)));
    cx.run_until_parked();
}


pub fn mode(value: &'static str, cx: &mut VisualTestContext) {
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_choice("autoSave", value)));
}

pub fn wait(ms: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    paint(cx);
}

pub fn writes(disk: &Disk) -> usize {
    disk.calls("ccm:file-write").len()
}

pub fn editing<'a>(value: &'static str, cx: &'a mut TestAppContext) -> (Arc<Disk>, gpui::Entity<FilesView>, &'a mut VisualTestContext) {
    let (disk, view, cx) = world(cx);
    mode(value, cx);
    start_edit(&view, cx);
    (disk, view, cx)
}

pub fn run(payload: Value, cx: &mut VisualTestContext) {
    cx.update(|_, cx| publish("ccm:run-event", payload, cx));
    paint(cx);
}

pub fn session(id: &str, kind: &str, at: u32, cx: &mut VisualTestContext) {
    run(json!({"type": "session", "session": {"id": id, "configId": "dbg", "configName": "debug", "type": kind, "cwd": "/r", "startedAt": at, "state": "building"}}), cx);
}

pub fn fail(id: &str, file: &str, line: u32, severity: &str, cx: &mut VisualTestContext) {
    run(json!({"type": "error", "sessionId": id, "error": {"file": file, "line": line, "col": 1, "message": "bad", "severity": severity}}), cx);
}
