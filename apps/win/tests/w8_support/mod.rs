#![allow(dead_code)]

use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::channels::{ChannelHub, Channels, Reply};
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;

type Rule = Box<dyn Fn(&str, &Value) -> Option<Value> + Send + Sync>;

#[derive(Default)]
pub struct Script {
    calls: Mutex<Vec<(String, Value)>>,
    rules: Mutex<Vec<Rule>>,
}

impl Script {
    pub fn new() -> Arc<Script> {
        Arc::new(Script::default())
    }

    pub fn when(&self, rule: impl Fn(&str, &Value) -> Option<Value> + Send + Sync + 'static) {
        self.rules.lock().push(Box::new(rule));
    }

    pub fn of(&self, channel: &str) -> Vec<Value> {
        self.calls.lock().iter().filter(|(c, _)| c == channel).map(|(_, a)| a.clone()).collect()
    }

    pub fn ops(&self, channel: &str) -> Vec<String> {
        self.of(channel).iter().map(|a| a["op"].as_str().or(a["phase"].as_str()).unwrap_or_default().to_owned()).collect()
    }

    pub fn clear(&self) {
        self.calls.lock().clear();
    }
}

impl Channels for Script {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let arg = args.first().cloned().unwrap_or(Value::Null);
        self.calls.lock().push((channel.to_owned(), arg.clone()));
        let hit = self.rules.lock().iter().rev().find_map(|r| r(channel, &arg));
        Ok(hit.unwrap_or_else(|| json!({ "ok": false, "error": "unavailable" })))
    }
}

pub fn install(cx: &mut TestAppContext, hub: Arc<Script>) {
    let shared: Arc<dyn Channels> = hub;
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
        cx.set_global(ChannelHub(shared));
    });
}
