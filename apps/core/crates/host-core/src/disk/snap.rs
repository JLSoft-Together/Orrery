use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, Weak};
use std::time::Duration;

use serde_json::{json, Value};
use crate::core::HostCore;

use crate::disk::guard::{path_key, Plat};
use crate::disk::map::{now_ms, status_roots, to_status, DiskMap};
use crate::sync::lock;

mod codec;
pub use codec::*;
mod store;
pub use store::*;
mod compare;
pub use compare::*;
mod sched;
pub use sched::*;
mod runtime;
pub use runtime::*;

pub const SCHEDULE_EVENT: &str = "ccm:diskmap-schedule";
pub const SNAP_EVENT: &str = "ccm:diskmap-snap-new";
const DEPTH: usize = 4;
const KEEP: usize = 30;
const TOP: usize = 20;
const DIRS_MAX: usize = 60_000;
const ROOTS_MAX: usize = 64;
const PATH_MAX: usize = 2048;
const VOLUMES_MAX: usize = 64;
const FILE_MAX: u64 = 64 * 1024 * 1024;
const ROWS_MAX: usize = 2000;
const COMPARE_TTL_MS: u64 = 60_000;
const IDLE_START_S: f64 = 600.0;
const IDLE_PAUSE_S: f64 = 60.0;
const IDLE_RESUME_S: f64 = 300.0;
const RETRY_MS: u64 = 3_600_000;
const TICK_MS: u64 = 60_000;
const PREEMPT: Duration = Duration::from_secs(5);
const SKEW_MS: u64 = 60_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    pub path: String,
    pub size: u64,
    pub dirs: Vec<(String, u64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub at: u64,
    pub roots: Vec<Root>,
    pub volumes: Vec<Value>,
}

#[path = "snap_report.rs"]
mod report;

#[cfg(test)]
#[path = "snap_tests.rs"]
mod tests;
