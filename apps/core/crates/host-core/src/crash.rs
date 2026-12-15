use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use crate::core::HostCore;

pub const DIR: &str = "crashes";
pub const PREFIX: &str = "panic-";
pub const DEADLINE: Duration = Duration::from_millis(200);
pub const KEEP: usize = 10;
const TRACE_MAX: usize = 8192;

pub struct Armed {
    pub dir: PathBuf,
    pub version: String,
    pub prefs: Option<Arc<core_prefs::Prefs>>,
}

static ARMED: OnceLock<Armed> = OnceLock::new();
static SEQ: AtomicU32 = AtomicU32::new(0);

pub fn file_name(unix_secs: u64, seq: u32) -> String {
    format!("{PREFIX}{unix_secs}-{seq}.txt")
}

pub fn is_crash_file(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|rest| rest.ends_with(".txt") && rest.len() > 4)
}

pub fn render(version: &str, unix_secs: u64, thread: &str, location: &str, message: &str, trace: &str) -> String {
    let trace: String = trace.chars().take(TRACE_MAX).collect();
    format!("Orrery {version}\npanic at {unix_secs}\nthread {thread}\n{location}\n{message}\n\n{trace}\n")
}

pub fn write(dir: &Path, name: &str, body: &str) -> std::io::Result<PathBuf> {
    let crashes = dir.join(DIR);
    std::fs::create_dir_all(&crashes)?;
    let path = crashes.join(name);
    std::fs::write(&path, body)?;
    prune(&crashes, KEEP);
    Ok(path)
}

pub fn prune(crashes: &Path, keep: usize) {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(crashes)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_str().is_some_and(is_crash_file))
                .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let extra = files.len().saturating_sub(keep);
    for (_, p) in files.into_iter().take(extra) {
        let _ = std::fs::remove_file(p);
    }
}

pub fn list(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir.join(DIR))
        .map(|rd| rd.filter_map(|e| e.ok()).filter(|e| e.file_name().to_str().is_some_and(is_crash_file)).map(|e| e.path()).collect())
        .unwrap_or_default();
    out.sort();
    out
}

pub fn record(armed: &Armed, thread: &str, location: &str, message: &str) -> Option<PathBuf> {
    if let Some(p) = &armed.prefs {
        if let Err(e) = p.flush_on_panic(DEADLINE) {
            eprintln!("[crash] prefs flush: {e}");
        }
    }
    let secs = core_prefs::now_ms() / 1000;
    let trace = std::backtrace::Backtrace::force_capture().to_string();
    let body = render(&armed.version, secs, thread, location, message, &trace);
    let seq = SEQ.fetch_add(1, Ordering::SeqCst);
    match write(&armed.dir, &file_name(secs, seq), &body) {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("[crash] write: {e}");
            None
        }
    }
}

fn on_panic(armed: &Armed, info: &std::panic::PanicHookInfo<'_>) {
    let thread = std::thread::current();
    let location = info.location().map_or_else(|| "unknown".to_owned(), |l| format!("{}:{}", l.file(), l.line()));
    let message = info.payload().downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
    record(armed, thread.name().unwrap_or("unnamed"), &location, &message);
}

pub fn install(core: &HostCore) -> bool {
    let armed = Armed { dir: core.data_dir.clone(), version: core.version.clone(), prefs: core.prefs() };
    if ARMED.set(armed).is_err() {
        return false;
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(armed) = ARMED.get() {
            on_panic(armed, info);
        }
        previous(info);
    }));
    true
}

#[cfg(test)]
mod tests;
