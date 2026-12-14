use std::collections::VecDeque;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::config::{now_secs, write_json};
use super::dashboard::Phone;
use super::guard_ip::parse_ip;
use crate::state::lock;

pub const ACCESS_FILE: &str = "access.json";
pub const ACCESS_VERSION: u32 = 1;
pub const ACCESS_MAX: usize = 500;
pub const NOISE_MAX: usize = 300;
pub const MERGE_SECS: u64 = 600;
pub const SAVE_GAP: u64 = 30;
pub const MINE_MAX: usize = 20;

fn one() -> u32 {
    1
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub at: u64,
    pub ip: String,
    pub via: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev: Option<String>,
    pub result: String,
    pub why: String,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub n: u32,
}

impl Entry {
    pub fn row(at: u64, ip: String, via: &str, result: &str, why: &str) -> Entry {
        Entry { at, ip, via: via.to_owned(), country: None, device: None, dev: None, result: result.to_owned(), why: why.to_owned(), n: 1 }
    }

    fn who(&self) -> &str {
        self.dev.as_deref().unwrap_or(&self.ip)
    }

    fn noise(&self) -> bool {
        self.dev.is_none()
    }

    fn same(&self, other: &Entry) -> bool {
        self.who() == other.who() && self.result == other.result && self.why == other.why && self.via == other.via
    }
}

pub fn mask_ip(text: &str) -> String {
    match parse_ip(text) {
        Some(IpAddr::V4(v4)) => {
            let o = v4.octets();
            format!("{}.{}.x.x", o[0], o[1])
        }
        Some(IpAddr::V6(v6)) => {
            let s = v6.segments();
            format!("{:x}:{:x}::x", s[0], s[1])
        }
        None => "?".to_owned(),
    }
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    v: u32,
    #[serde(default)]
    rows: Vec<Entry>,
}

#[derive(Default)]
struct Rows {
    rows: VecDeque<Entry>,
    saved: u64,
}

pub struct AccessLog {
    path: PathBuf,
    state: Mutex<Rows>,
}

impl AccessLog {
    pub fn load(dir: &Path) -> AccessLog {
        let path = dir.join(ACCESS_FILE);
        let file = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<File>(&t).ok()).filter(|f| f.v == ACCESS_VERSION).unwrap_or_default();
        let mut rows: VecDeque<Entry> = file.rows.into_iter().collect();
        rows.truncate(ACCESS_MAX);
        AccessLog { path, state: Mutex::new(Rows { rows, saved: 0 }) }
    }

    pub fn push(&self, mut entry: Entry) {
        let mut st = lock(&self.state);
        let now = entry.at;
        let hit = st.rows.iter().take_while(|r| r.at + MERGE_SECS >= now).position(|r| r.same(&entry));
        let fresh = match hit.and_then(|i| st.rows.remove(i)) {
            Some(old) => {
                entry.n = old.n.saturating_add(1);
                false
            }
            None => true,
        };
        let incoming_noise = entry.noise();
        st.rows.push_front(entry);
        loop {
            let noise = st.rows.iter().filter(|r| r.noise()).count();
            let over = st.rows.len() > ACCESS_MAX;
            if !over && noise <= NOISE_MAX {
                break;
            }
            let pick = if noise > NOISE_MAX || incoming_noise { st.rows.iter().rposition(Entry::noise) } else { None };
            match pick {
                Some(i) => st.rows.remove(i),
                None => st.rows.pop_back(),
            };
        }
        if fresh || now.saturating_sub(st.saved) >= SAVE_GAP {
            st.saved = now;
            self.save(&st);
        }
    }

    fn save(&self, st: &Rows) {
        write_json(&self.path, &File { v: ACCESS_VERSION, rows: st.rows.iter().cloned().collect() });
    }

    pub fn rows(&self) -> Vec<Entry> {
        lock(&self.state).rows.iter().cloned().collect()
    }

    pub fn mine(&self, dev: &str, max: usize) -> Vec<Value> {
        lock(&self.state)
            .rows
            .iter()
            .filter(|r| r.dev.as_deref() == Some(dev))
            .take(max)
            .map(|r| json!({ "at": r.at, "ip": mask_ip(&r.ip), "via": r.via, "country": r.country, "result": r.result, "why": r.why, "n": r.n }))
            .collect()
    }
}

impl Phone {
    pub(super) async fn access_mine(&mut self, id: &str) -> bool {
        let rows = self.ctx.guard.access.mine(&self.device, MINE_MAX);
        self.sec.json(&json!({ "re": id, "ok": true, "rows": rows, "at": now_secs() })).await
    }
}
