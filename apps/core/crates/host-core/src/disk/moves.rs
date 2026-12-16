use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;

use serde_json::{json, Map, Value};
use crate::core::HostCore;

use crate::disk::guard::{self as guard, GuardContext, Plat, RealIo};
use crate::text::disk_move::{move_box, MoveAsk};
use crate::disk::move_tree as tree;
use crate::sync::lock;

mod wire;
pub use wire::*;
mod journal;
pub use journal::*;
mod svc;
mod plan_run;
mod back;
mod app_deps;
pub use app_deps::*;

pub const PROGRESS: &str = "ccm:diskmove-progress";
pub const MOVE_SUFFIX: &str = ".orrery-moving";
pub const MOVE_BACK_SUFFIX: &str = ".orrery-back";
pub const MOVE_DIR: &str = "OrreryMoved";

pub const CHANNELS: [&str; 10] = [
    "ccm:diskmove-list",
    "ccm:diskmove-pick",
    "ccm:diskmove-from-clean",
    "ccm:diskmove-volumes",
    "ccm:diskmove-plan",
    "ccm:diskmove-run",
    "ccm:diskmove-back",
    "ccm:diskmove-cancel",
    "ccm:diskmove-state",
    "ccm:diskmove-recover",
];

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProcInfo {
    pub name: String,
    pub cmd: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VolumeInfo {
    pub mount: String,
    pub label: String,
    pub network: bool,
    pub total: u64,
    pub free: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub kind: &'static str,
    pub path: String,
    pub guide: bool,
}

pub trait Deps: Send + Sync {
    fn plat(&self) -> Plat;
    fn home(&self) -> String;
    fn data_dir(&self) -> PathBuf;
    fn keep(&self) -> Vec<String>;
    fn self_dirs(&self) -> Vec<String>;
    fn volumes(&self) -> Vec<VolumeInfo>;
    fn suggest(&self) -> Vec<Suggestion>;
    fn holders(&self) -> Vec<ProcInfo>;
    fn confirm(&self, ask: &MoveAsk) -> bool;
    fn trash(&self, p: &str) -> Result<(), String>;
    fn record(&self, e: Value);
    fn emit(&self, p: Value);
    fn index_size(&self, p: &str) -> Option<u64>;
    fn clean_known(&self, p: &str) -> Option<String>;
    fn pick(&self) -> Option<String>;
    fn free_of(&self, p: &str) -> Option<u64>;
    fn dev_of(&self, p: &str) -> Option<String>;
    fn now(&self) -> u64;
    fn new_id(&self) -> String {
        crate::config::uuid()
    }
}

#[derive(Clone, Debug)]
struct Candidate {
    id: String,
    path: String,
    kind: &'static str,
    size: Option<u64>,
    guide: bool,
    block: Option<&'static str>,
}

#[derive(Clone, Debug)]
struct Plan {
    id: String,
    candidate: String,
    source: String,
    target: String,
    bytes: u64,
    files: u64,
    volume: String,
    need: u64,
    free: u64,
}

#[derive(Default)]
struct Inner {
    candidates: Vec<Candidate>,
    plans: HashMap<String, Plan>,
    abort: Option<Arc<AtomicBool>>,
    running: Option<String>,
}

pub struct Service<D: Deps> {
    pub deps: D,
    pub journal: Journal,
    inner: Mutex<Inner>,
}

fn fail(error: &str) -> Value {
    json!({ "ok": false, "error": error })
}

fn failed_with(error: &str, rolled_back: bool) -> Value {
    let mut v = json!({ "ok": false, "error": error, "rolledBack": rolled_back });
    if error == tree::CANCELLED {
        v["cancelled"] = json!(true);
    }
    v
}

struct Throttle {
    last: Option<Instant>,
}

impl Throttle {
    fn ready(&mut self) -> bool {
        let now = Instant::now();
        if self.last.is_some_and(|l| now.duration_since(l).as_millis() < 200) {
            return false;
        }
        self.last = Some(now);
        true
    }
}

impl<D: Deps> Service<D> {

}

pub type MoveService = Service<AppDeps>;

fn service(core: &HostCore) -> Arc<MoveService> {
    core.disk.moves.get_or_init(|| Arc::new(Service::new(AppDeps { core: core.weak(), fake: fake_root() }))).clone()
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    if !handles(channel) {
        return Err(format!("not ported: {channel}"));
    }
    let a = args.first().cloned().unwrap_or(Value::Null);
    Ok(service(core).handle(channel, &a))
}

#[cfg(test)]
#[path = "moves_tests.rs"]
mod tests;
