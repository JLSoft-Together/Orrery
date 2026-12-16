use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::{json, Value};

use crate::disk::guard::{self as guard, GuardContext, Plat, RealIo};
use crate::disk::organize_fs as ofs;
use crate::disk::organize_log::{hex, new_run_id, RunHeader, RunStore, RunWriter};
use crate::disk::organize_rules::{self as rules, clean_folder, clean_patch, Rule};
use crate::sync::lock;
use crate::core::HostCore;
use crate::ui::UserDir;

mod plan;
pub use plan::*;
mod svc_a;
mod exec;
mod watch;
mod runtime;
pub use runtime::*;

pub const CHANGED: &str = "ccm:organize-changed";

pub const CHANNELS: [&str; 8] = [
    "ccm:organize-state",
    "ccm:organize-settings",
    "ccm:organize-add-source",
    "ccm:organize-remove-source",
    "ccm:organize-plan",
    "ccm:organize-run",
    "ccm:organize-undo",
    "ccm:organize-junk",
];

const PLAN_TTL: f64 = 30.0 * 60_000.0;
const MAX_PLANS: usize = 5;
const MAX_SOURCES: usize = 12;
const MAX_PLAN_MOVES: usize = 5000;
const RETRY_MS: u64 = 30_000;
const LOCKED: [&str; 3] = ["EBUSY", "EPERM", "EACCES"];

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

pub struct Config {
    pub data_dir: PathBuf,
    pub plat: Plat,
    pub home: String,
    pub downloads: String,
    pub desktop: String,
    pub app_dirs: Vec<String>,
    pub stable_ms: u64,
    pub locale: Box<dyn Fn() -> String + Send + Sync>,
    pub broadcast: Box<dyn Fn(Value) + Send + Sync>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    pub sources: Vec<String>,
    pub source: String,
    pub mode: String,
    pub kinds: Vec<String>,
    pub rules: Vec<Rule>,
    pub auto: bool,
    pub since: HashMap<String, f64>,
}

impl Stored {
    fn settings_json(&self) -> Value {
        json!({ "sources": self.sources, "source": self.source, "mode": self.mode, "kinds": self.kinds, "rules": self.rules.iter().map(Rule::to_json).collect::<Vec<_>>(), "auto": self.auto })
    }

    fn file_json(&self) -> Value {
        let mut v = self.settings_json();
        v["since"] = json!(self.since);
        v
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedMove {
    pub name: String,
    pub folder: String,
    pub target: String,
    pub size: u64,
    pub mtime: f64,
    pub kind: &'static str,
    pub touched: f64,
    pub rule: Option<usize>,
}

#[derive(Debug, Default)]
pub struct PlanOutcome {
    pub moves: Vec<PlannedMove>,
    pub skipped: Vec<(String, String)>,
    pub wait_until: Option<f64>,
    pub pending_min: Option<f64>,
}

pub struct PlanOpts<'a> {
    pub mode: &'a str,
    pub kinds: &'a [String],
    pub rules: &'a [Rule],
    pub locale: &'a str,
    pub plat: Plat,
    pub now: f64,
    pub stable_ms: f64,
    pub since: Option<f64>,
    pub max: usize,
}

struct PlanEntry {
    id: String,
    source: String,
    mode: String,
    moves: Vec<(String, PlannedMove)>,
    at: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Act {
    Pass,
    Open,
}

struct Slot {
    source: String,
    watcher: Option<RecommendedWatcher>,
}

#[derive(Default)]
struct Timers {
    due: HashMap<(String, Act), (String, Instant)>,
    running: bool,
}

struct Executed {
    run: Option<String>,
    moved: usize,
    bytes: u64,
    failed: Vec<(String, String)>,
    retry_at: Option<f64>,
}

pub struct Organize {
    cfg: Config,
    me: Weak<Organize>,
    settings: Mutex<Option<Stored>>,
    plans: Mutex<Vec<PlanEntry>>,
    serial: Mutex<()>,
    slots: Mutex<HashMap<String, Slot>>,
    timers: Mutex<Timers>,
    wake: Condvar,
    disposed: AtomicBool,
    runs: RunStore,
}

#[cfg(test)]
#[path = "organize_tests.rs"]
mod tests;
