use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use regex::Regex;
use serde_json::{json, Value};

use crate::disk::apps_reg::{hidden, wait_with_timeout, App};
use crate::disk::guard::{self as guard, Plat};

mod find;
pub use find::*;
mod roots;
pub use roots::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    pub base: &'static str,
    pub dir: String,
    pub files: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeftApp {
    pub name: String,
    pub publisher: Option<String>,
    pub bundle_id: Option<String>,
    pub location: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub path: String,
    pub base: &'static str,
    pub exact: bool,
    pub file: bool,
    pub size: Option<f64>,
}

impl Hit {
    pub fn to_json(&self) -> Value {
        json!({ "path": self.path, "base": self.base, "match": if self.exact { "exact" } else { "loose" }, "size": self.size, "file": self.file })
    }
}

pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub link: bool,
}

const GENERIC: &[&str] = &[
    "microsoft", "microsoftcorporation", "google", "googlellc", "apple", "appleinc", "adobe", "mozilla", "intel", "nvidia", "nvidiacorporation", "amd", "oracle", "packages", "programs", "temp", "tmp", "cache", "caches", "commonfiles", "windows", "system",
    "crashdumps", "crashreports", "logs", "log", "data", "config", "settings", "publishers", "squirreltemp", "electron", "node", "npm", "pip", "python", "java", "app", "apps", "application", "applications", "updater", "update", "updates", "installer",
    "setup", "uninstall", "default", "user", "users", "shared", "common", "local", "roaming", "cloud", "sync", "helper", "tools", "software", "virtualstore", "connecteddevicesplatform", "d3dscache", "diagnostics", "documents", "downloads", "desktop",
    "pictures", "music", "videos", "library", "preferences", "containers", "groupcontainers", "savedapplicationstate", "applicationsupport", "comapple", "orrery", "agentmonitor", "ccm",
];

fn generic(k: &str) -> bool {
    !k.is_empty() && GENERIC.contains(&k)
}

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("regex"))
}

pub fn norm(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

pub fn app_key(name: &str) -> String {
    static A: OnceLock<Regex> = OnceLock::new();
    static B: OnceLock<Regex> = OnceLock::new();
    static C: OnceLock<Regex> = OnceLock::new();
    static D: OnceLock<Regex> = OnceLock::new();
    static E: OnceLock<Regex> = OnceLock::new();
    static F: OnceLock<Regex> = OnceLock::new();
    let s = re(&A, r"(?i)\.app$").replace(name, "");
    let s = re(&B, r"\([^)]*\)").replace_all(&s, " ");
    let s = re(&C, r"(?i)(?-u:\b)(x64|x86|amd64|arm64|64-bit|32-bit|64 bit|32 bit)(?-u:\b)").replace_all(&s, " ");
    let s = re(&D, r"(?i)\s+(v(ersion)?|phiên bản)\s*[0-9][A-Za-z0-9_.\-]*").replace_all(&s, " ");
    let s = re(&E, r"\s+v?[0-9]+(\.[0-9]+)+[A-Za-z0-9_.\-]*").replace_all(&s, " ");
    let s = re(&F, r"\s+[0-9]+$").replace_all(&s, " ");
    norm(&s)
}

pub fn publisher_key(p: Option<&str>) -> String {
    static A: OnceLock<Regex> = OnceLock::new();
    static B: OnceLock<Regex> = OnceLock::new();
    let Some(p) = p else { return String::new() };
    let s = re(&A, r"(?i)^công ty (tnhh|cổ phần)\s*").replace(p, "");
    let s = re(&B, r"(?i)(?-u:\b)(incorporated|inc|llc|ltd|limited|corp|corporation|co|company|gmbh|ag|sa|srl|bv|oy|ab|pty|plc|kk)(?-u:\b)\.?").replace_all(&s, " ");
    norm(&s)
}

fn lexical_under(child: &str, base: &str, plat: Plat) -> bool {
    let c = guard::normalize(child, plat).to_lowercase();
    let b = guard::normalize(base, plat).to_lowercase();
    let b = b.trim_end_matches(['\\', '/']);
    let sep = if plat == Plat::Win { '\\' } else { '/' };
    c == b || c.starts_with(&format!("{b}{sep}"))
}

