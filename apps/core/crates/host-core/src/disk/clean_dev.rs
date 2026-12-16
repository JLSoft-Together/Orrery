use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::disk::clean::{is_link, lstat, mtime_ms, Ctx, Item};
use crate::disk::guard::{self as guard, GuardContext, Plat};
use crate::disk::moves::{is_tool, parse_proc_lines, ProcInfo};

mod runner;
pub use runner::*;
mod scan_js;
pub use scan_js::*;
mod sdk;
pub use sdk::*;
mod sdk_scan;
pub use sdk_scan::*;
mod docker;
pub use docker::*;

pub const WALK_DEPTH: usize = 6;
const MAX_DIRS: usize = 20_000;
const READ_MAX: u64 = 512 * 1024;
pub const ARCHIVE_KEEP_MS: f64 = 90.0 * 86_400_000.0;
const EXEC_MAX: usize = 4 * 1024 * 1024;
pub const DOCKER_PROBE: Duration = Duration::from_secs(3);
pub const DOCKER_DF: Duration = Duration::from_secs(20);

pub const MARKERS: [&str; 12] = ["package.json", "build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts", "gradlew", "pubspec.yaml", "cargo.toml", "pom.xml", "pyproject.toml", "setup.py", "requirements.txt"];
const JUNK_NAMES: [&str; 13] = ["node_modules", ".pnpm-store", "build", ".gradle", ".dart_tool", "dist", "out", "target", ".next", ".nuxt", ".turbo", ".parcel-cache", ".venv"];
const LOCKFILES: [&str; 6] = ["pnpm-lock.yaml", "yarn.lock", "package-lock.json", "bun.lockb", "bun.lock", "npm-shrinkwrap.json"];
const SKIP: [&str; 11] = [".git", ".hg", ".svn", ".idea", ".vscode", ".cxx", ".externalNativeBuild", "__pycache__", ".pytest_cache", "Pods", ".symlinks"];
const GRADLE: [&str; 5] = ["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts", "gradlew"];
const TRACK_CHECK: [&str; 4] = ["build", "dist", "out", "target"];
const BUILDER_FILES: [&str; 12] = [
    "electron-builder.yml",
    "electron-builder.yaml",
    "electron-builder.json",
    "electron-builder.json5",
    "electron-builder.toml",
    "electron-builder.js",
    "electron-builder.cjs",
    "electron-builder.mjs",
    "electron-builder.ts",
    "electron-builder.config.js",
    "electron-builder.config.cjs",
    "electron-builder.config.ts",
];

#[derive(Clone, Debug, PartialEq)]
pub struct JunkHit {
    pub path: String,
    pub name: String,
    pub kind: &'static str,
    pub owner: String,
    pub root: String,
}

fn has(s: &HashSet<String>, names: &[&str]) -> bool {
    names.iter().any(|n| s.contains(*n))
}

pub fn build_dir_kind(name: &str, siblings: &HashSet<String>, git: bool) -> Option<&'static str> {
    match name {
        "node_modules" => Some("node"),
        ".dart_tool" => Some("flutter"),
        ".next" | ".nuxt" | ".turbo" | ".parcel-cache" => Some("web"),
        "__pycache__" | ".pytest_cache" | ".venv" => Some("python"),
        ".gradle" => (git || has(siblings, &GRADLE)).then_some("gradle"),
        "build" => {
            if has(siblings, &GRADLE) {
                Some("gradle")
            } else if siblings.contains("pubspec.yaml") {
                Some("flutter")
            } else if siblings.contains("package.json") {
                Some("web")
            } else {
                git.then_some("other")
            }
        }
        "dist" | "out" => {
            if siblings.contains("package.json") {
                Some("web")
            } else {
                git.then_some("other")
            }
        }
        "target" => {
            if siblings.contains("cargo.toml") {
                Some("rust")
            } else if siblings.contains("pom.xml") {
                Some("maven")
            } else {
                git.then_some("other")
            }
        }
        _ => None,
    }
}

pub fn junk_kind(name: &str, siblings: &HashSet<String>) -> Option<&'static str> {
    if !has(siblings, &MARKERS) {
        return None;
    }
    match name {
        "node_modules" => siblings.contains("package.json").then_some("node"),
        ".pnpm-store" => has(siblings, &["package.json", "pnpm-lock.yaml"]).then_some("pnpm"),
        ".dart_tool" => siblings.contains("pubspec.yaml").then_some("flutter"),
        ".next" | ".nuxt" | ".turbo" | ".parcel-cache" => siblings.contains("package.json").then_some("web"),
        ".venv" => has(siblings, &["pyproject.toml", "setup.py", "requirements.txt"]).then_some("python"),
        "build" | ".gradle" | "dist" | "out" | "target" => build_dir_kind(name, siblings, false).filter(|k| matches!(*k, "gradle" | "flutter" | "rust" | "maven" | "web")),
        _ => None,
    }
}

pub fn join(base: &str, name: &str) -> String {
    guard::join(base, name, Plat::host())
}

pub fn builder_resources(owner: &str, siblings: &HashSet<String>) -> Option<String> {
    let pkg: Option<Value> = if siblings.contains("package.json") { std::fs::read_to_string(join(owner, "package.json")).ok().and_then(|t| serde_json::from_str(&t).ok()) } else { None };
    let in_deps = pkg.as_ref().is_some_and(|p| p["dependencies"].get("electron-builder").is_some() || p["devDependencies"].get("electron-builder").is_some());
    let build = pkg.as_ref().map(|p| &p["build"]).filter(|b| b.is_object());
    let uses = build.is_some() || in_deps || BUILDER_FILES.iter().any(|f| siblings.contains(*f));
    if !uses {
        return None;
    }
    let res = match build.and_then(|b| b["directories"]["buildResources"].as_str()) {
        Some(s) => {
            let t = s.strip_prefix("./").or_else(|| s.strip_prefix(".\\")).unwrap_or(s);
            t.trim_end_matches(['\\', '/']).to_owned()
        }
        None => "build".into(),
    };
    Some(if res.is_empty() { "build".into() } else { res })
}

pub fn repo_of(owner: &str, root: &str) -> Option<(String, String, bool)> {
    let plat = Plat::host();
    let mut dir = guard::normalize(owner, plat);
    let top = guard::normalize(root, plat);
    for _ in 0..12 {
        let git = join(&dir, ".git");
        if let Ok(m) = std::fs::metadata(&git) {
            return Some((dir, git, m.is_dir()));
        }
        if guard::path_key(&dir, plat) == guard::path_key(&top, plat) {
            break;
        }
        let up = guard::parent(&dir, plat);
        if up == dir {
            break;
        }
        dir = up;
    }
    None
}

pub fn junk_allowed(owner: &str, name: &str, siblings: &HashSet<String>, tracked: &dyn Fn(&str, &str) -> Option<bool>) -> bool {
    if !TRACK_CHECK.contains(&name) {
        return true;
    }
    if builder_resources(owner, siblings).is_some_and(|r| r.eq_ignore_ascii_case(name)) {
        return false;
    }
    let plat = Plat::host();
    if repo_of(owner, &guard::root_of(&guard::normalize(owner, plat), plat)).is_none() {
        return true;
    }
    tracked(owner, name) == Some(false)
}

pub fn find_junk(root: &str, abort: &AtomicBool, depth_max: usize, tracked: &dyn Fn(&str, &str) -> Option<bool>) -> Option<Vec<JunkHit>> {
    let mut out = Vec::new();
    let mut queue: VecDeque<(String, usize)> = VecDeque::from([(root.to_owned(), 0)]);
    let mut seen = 0;
    while let Some((dir, depth)) = queue.pop_front() {
        if seen >= MAX_DIRS {
            break;
        }
        if abort.load(Ordering::SeqCst) {
            return None;
        }
        seen += 1;
        let entries: Vec<(String, Option<std::fs::FileType>)> = match std::fs::read_dir(&dir) {
            Ok(rd) => rd.flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.file_type().ok())).collect(),
            Err(_) => Vec::new(),
        };
        let siblings: HashSet<String> = entries.iter().map(|(n, _)| n.to_lowercase()).collect();
        for (name, ft) in &entries {
            let Some(ft) = ft else { continue };
            if ft.is_symlink() || !ft.is_dir() {
                continue;
            }
            let child = join(&dir, name);
            if JUNK_NAMES.contains(&name.as_str()) {
                if let Some(kind) = junk_kind(name, &siblings) {
                    if junk_allowed(&dir, name, &siblings, tracked) {
                        out.push(JunkHit { path: child, name: name.clone(), kind, owner: dir.clone(), root: root.to_owned() });
                    }
                }
                continue;
            }
            if SKIP.contains(&name.as_str()) || depth + 1 >= depth_max {
                continue;
            }
            queue.push_back((child, depth + 1));
        }
    }
    Some(out)
}

