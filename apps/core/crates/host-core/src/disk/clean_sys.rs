use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::disk::clean::{is_link, lstat, mtime_ms, Ctx, Item, Member};
use crate::disk::clean_dev::run;
use crate::disk::guard::{self as guard, Plat};

mod scan_a;
pub use scan_a::*;
mod scan_misc;
pub use scan_misc::*;
mod real;
pub use real::*;

pub const HOUR_MS: f64 = 3_600_000.0;
pub const DAY_MS: f64 = 24.0 * HOUR_MS;
pub const TEMP_AGE_MS: f64 = DAY_MS;
pub const LOG_AGE_MS: f64 = 7.0 * DAY_MS;
pub const INSTALLER_AGE_MS: f64 = 30.0 * DAY_MS;
pub const MEMBERS_MAX: usize = 20_000;

#[derive(Clone, Debug, PartialEq)]
pub struct SysRoots {
    pub plat: Plat,
    pub home: String,
    pub local: String,
    pub temp: String,
    pub windir: String,
    pub program_data: String,
    pub downloads: String,
    pub mac_tmp: String,
    pub bin: Option<String>,
}

pub trait SysIo: Send + Sync {
    fn procs(&self) -> Vec<String>;
    fn apps(&self) -> Vec<String> {
        Vec::new()
    }
    fn bin_size(&self) -> Option<(u64, u64)>;
    fn bin_empty(&self) -> Result<(), String>;
    fn busy(&self, file: &str) -> bool;
}

pub struct SysDeps {
    pub roots: SysRoots,
    pub io: Box<dyn SysIo>,
}

fn j(r: &SysRoots, parts: &[&str]) -> String {
    parts.iter().skip(1).fold(parts[0].to_owned(), |acc, p| guard::join(&acc, p, r.plat))
}

pub fn sys_roots(plat: Plat, home: &str, env: &dyn Fn(&str) -> Option<String>, downloads: Option<String>, tmpdir: &str, fake: Option<&str>) -> SysRoots {
    let jn = |parts: &[&str]| parts.iter().skip(1).fold(parts[0].to_owned(), |acc, p| guard::join(&acc, p, plat));
    if let Some(f) = fake {
        let h = jn(&[f, "home"]);
        return SysRoots {
            plat,
            home: h.clone(),
            local: jn(&[&h, "AppData", "Local"]),
            temp: jn(&[f, "Temp"]),
            windir: jn(&[f, "Windows"]),
            program_data: jn(&[f, "ProgramData"]),
            downloads: jn(&[&h, "Downloads"]),
            mac_tmp: jn(&[f, "var", "T"]),
            bin: Some(jn(&[f, "Bin"])),
        };
    }
    let get = |k: &str| env(k).filter(|v| !v.is_empty());
    let local = get("LOCALAPPDATA").unwrap_or_else(|| jn(&[home, "AppData", "Local"]));
    SysRoots {
        plat,
        home: home.to_owned(),
        temp: get("TEMP").or_else(|| get("TMP")).unwrap_or_else(|| jn(&[&local, "Temp"])),
        local,
        windir: get("SystemRoot").or_else(|| get("windir")).unwrap_or_else(|| "C:\\Windows".into()),
        program_data: get("ProgramData").unwrap_or_else(|| "C:\\ProgramData".into()),
        downloads: downloads.filter(|d| !d.is_empty()).unwrap_or_else(|| jn(&[home, "Downloads"])),
        mac_tmp: get("TMPDIR").unwrap_or_else(|| tmpdir.to_owned()),
        bin: None,
    }
}

const WIN_FORBIDDEN: [&str; 4] = ["C:\\Windows", "C:\\Program Files", "C:\\Program Files (x86)", "C:\\ProgramData"];
const MAC_FORBIDDEN: [&str; 8] = ["/System", "/Library", "/usr", "/bin", "/sbin", "/Applications", "/private/etc", "/etc"];
const HOME_FORBIDDEN: [&str; 11] = ["Documents", "Desktop", "Pictures", "Music", "Videos", "Movies", ".ssh", ".config", ".gnupg", "OneDrive", "iCloudDrive"];
const MAC_HOME_FORBIDDEN: [&[&str]; 4] = [&["Library", "Keychains"], &["Library", "Mobile Documents"], &["Library", "CloudStorage"], &["Library", "Application Support", "MobileSync"]];

pub fn forbidden_bases(r: &SysRoots) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if r.plat == Plat::Win {
        out.extend(WIN_FORBIDDEN.iter().map(|s| s.to_string()));
        out.push(r.windir.clone());
        out.push(r.program_data.clone());
    } else {
        out.extend(MAC_FORBIDDEN.iter().map(|s| s.to_string()));
        for parts in MAC_HOME_FORBIDDEN {
            let mut all = vec![r.home.as_str()];
            all.extend_from_slice(parts);
            out.push(j(r, &all));
        }
    }
    for n in HOME_FORBIDDEN {
        out.push(j(r, &[&r.home, n]));
    }
    out.into_iter().filter(|s| !s.is_empty()).collect()
}

pub fn is_forbidden(p: &str, r: &SysRoots, extra: &[String]) -> bool {
    if guard::is_under(&r.home, p, r.plat) {
        return true;
    }
    forbidden_bases(r).iter().chain(extra.iter()).any(|b| !b.is_empty() && guard::is_under(p, b, r.plat))
}

pub fn tree_info(root: &str, abort: &AtomicBool, stop_above: f64) -> Option<(u64, f64, bool)> {
    let mut bytes = 0u64;
    let mut newest = 0f64;
    let mut readable = true;
    let mut first = true;
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        if abort.load(Ordering::SeqCst) {
            return None;
        }
        let rd = match std::fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(_) => {
                if first {
                    readable = false;
                }
                first = false;
                continue;
            }
        };
        first = false;
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if is_link(&m) {
                continue;
            }
            newest = newest.max(mtime_ms(&m));
            if m.is_dir() {
                stack.push(guard::join(&dir, &e.file_name().to_string_lossy(), Plat::host()));
            } else if m.is_file() {
                bytes += m.len();
            }
        }
        if newest > stop_above {
            return Some((bytes, newest, readable));
        }
    }
    Some((bytes, newest, readable))
}


