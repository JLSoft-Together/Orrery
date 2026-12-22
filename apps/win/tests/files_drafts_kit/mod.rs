#![allow(dead_code)]

use crate::files_w5_kit::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::features::files::FilesView;
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, Reply};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const SEED: &str = "00000000000000aa";

pub struct Drafts {
    pub disk: Arc<Disk>,
    pub drafts: Mutex<BTreeMap<(String, String), Value>>,
    pub log: Mutex<Vec<String>>,
    pub slow: AtomicBool,
    pub refuse: AtomicBool,
    pub offline: AtomicBool,
}

impl Drafts {
    pub fn texts(&self) -> Vec<String> {
        self.drafts.lock().values().map(|d| d["text"].as_str().unwrap_or_default().to_owned()).collect()
    }

    pub fn owners(&self) -> Vec<String> {
        self.drafts.lock().keys().map(|k| k.1.clone()).collect()
    }

    pub fn count(&self, channel: &str) -> usize {
        self.log.lock().iter().filter(|c| *c == channel).count()
    }
}

impl Channels for Drafts {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        if channel.starts_with("ccm:editor-") {
            self.log.lock().push(channel.to_owned());
            if channel == "ccm:editor-dirty" && self.offline.load(Ordering::SeqCst) {
                return Err(ChannelError::Offline);
            }
            return Ok(Value::Null);
        }
        if !channel.starts_with("ccm:draft-") {
            return self.disk.call(channel, args);
        }
        self.log.lock().push(channel.to_owned());
        if self.slow.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_secs(2));
        }
        let a = args.first().cloned().unwrap_or(Value::Null);
        let s = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let key = (s("path"), s("owner"));
        if channel == "ccm:draft-list" && self.offline.load(Ordering::SeqCst) {
            return Err(ChannelError::Offline);
        }
        Ok(match channel {
            "ccm:draft-write" if self.refuse.load(Ordering::SeqCst) => json!({"ok": false, "error": "failed"}),
            "ccm:draft-write" => {
                let mut row = a.clone();
                row["time"] = json!(1_700_000_000_000u64);
                row["base"] = json!(self.disk.text(&key.0));
                self.drafts.lock().insert(key, row);
                json!({"ok": true})
            }
            "ccm:draft-delete" => {
                self.drafts.lock().remove(&key);
                json!({"ok": true})
            }
            "ccm:draft-read" => match self.drafts.lock().get(&key) {
                Some(d) => json!({"ok": true, "text": d["text"], "time": d["time"]}),
                None => json!({"ok": false, "error": "missing"}),
            },
            _ => {
                let only = a.get("path").and_then(Value::as_str);
                let rows: Vec<Value> = self
                    .drafts
                    .lock()
                    .iter()
                    .filter(|(k, _)| only.is_none_or(|p| k.0 == p))
                    .map(|(k, d)| json!({"path": k.0, "root": d["root"], "owner": k.1, "time": d["time"], "seq": d["seq"], "changed": d["base"] != json!(self.disk.text(&k.0))}))
                    .collect();
                json!({"ok": true, "drafts": rows})
            }
        })
    }
}

fn wrap(disk: &Arc<Disk>, cx: &mut VisualTestContext) -> Arc<Drafts> {
    let store = Arc::new(Drafts { disk: disk.clone(), drafts: Mutex::default(), log: Mutex::default(), slow: AtomicBool::new(false), refuse: AtomicBool::new(false), offline: AtomicBool::new(false) });
    let hub: Arc<dyn Channels> = store.clone();
    cx.update(|_, cx| cx.set_global(ChannelHub(hub)));
    store
}

pub fn drafting<'a>(auto: &'static str, cx: &'a mut TestAppContext) -> (Arc<Disk>, Arc<Drafts>, Entity<FilesView>, &'a mut VisualTestContext) {
    let (disk, view, cx) = world(cx);
    let store = wrap(&disk, cx);
    mode(auto, cx);
    start_edit(&view, cx);
    (disk, store, view, cx)
}

pub fn seeded<'a>(base: &str, text: &str, cx: &'a mut TestAppContext) -> (Arc<Disk>, Arc<Drafts>, Entity<FilesView>, &'a mut VisualTestContext) {
    let (disk, view, cx) = world(cx);
    let store = wrap(&disk, cx);
    let row = json!({"path": "/r/a.rs", "root": "/r", "owner": SEED, "text": text, "base": base, "time": 1_700_000_000_000u64});
    store.drafts.lock().insert(("/r/a.rs".into(), SEED.into()), row);
    view.update(cx, |v, cx| v.open_file("/r/b.txt", None, cx));
    paint(cx);
    view.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    paint(cx);
    (disk, store, view, cx)
}
