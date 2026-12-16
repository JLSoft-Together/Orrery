use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

use serde_json::{json, Map, Value};
use crate::core::HostCore;
use crate::ui::UserDir;

use crate::disk::guard::{self as guard, GuardContext, Plat, RealIo};
use crate::disk::host::DiskHost;
use crate::disk::pick::{restrict, Picked};
use crate::disk::snap::DiskSnap;
use crate::text::disk::{delete_box, Ask};
use crate::sync::lock;

mod wire;
pub use wire::*;
mod history;
pub use history::*;
mod dm;
pub use dm::*;
mod fsops;
pub use fsops::*;
mod manage;
pub use manage::*;

pub const PROGRESS: &str = "ccm:diskmap-progress";
pub const DONE: &str = "ccm:diskmap-done";
pub const DUPES_PROGRESS: &str = "ccm:diskmap-dupes-progress";
pub const DUPES_DONE: &str = "ccm:diskmap-dupes-done";

pub const CHANNELS: [&str; 19] = [
    "ccm:diskmap-volumes",
    "ccm:diskmap-status",
    "ccm:diskmap-scan",
    "ccm:diskmap-pause",
    "ccm:diskmap-resume",
    "ccm:diskmap-cancel",
    "ccm:diskmap-children",
    "ccm:diskmap-search",
    "ccm:diskmap-delete",
    "ccm:diskmap-reveal",
    "ccm:diskmap-history",
    "ccm:diskmap-fastscan",
    "ccm:diskmap-sizes",
    "ccm:diskmap-dupes",
    "ccm:diskmap-dupes-cancel",
    "ccm:diskmap-snap-list",
    "ccm:diskmap-snap-compare",
    "ccm:diskmap-schedule-get",
    "ccm:diskmap-schedule-set",
];

const MAX_ROOTS: usize = 32;
const MAX_EXCLUDES: usize = 500;
const MAX_LIMIT: u64 = 10_000;
pub const MAX_DELETE: usize = 5_000;
const MAX_SIZES: usize = 2_000;
const MIN_DUPES_SIZE: f64 = 1024.0;
const MAX_DUPE_GROUPS: usize = 5_000;
const MAX_DUPE_FILES: usize = 60_000;
const HISTORY_FILE: &str = "history.jsonl";
const HISTORY_PATHS: usize = 50;
const HISTORY_MAX_BYTES: u64 = 1024 * 1024;
const HISTORY_KEEP: usize = 1000;
const LEVELS: [&str; 3] = ["light", "balanced", "max"];
const SORTS: [&str; 3] = ["size", "name", "mtime"];
const KINDS: [&str; 7] = ["image", "video", "audio", "doc", "archive", "installer", "code"];

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

impl DiskMap {
}

#[cfg(test)]
#[path = "map_tests.rs"]
mod tests;
