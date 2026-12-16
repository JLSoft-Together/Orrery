use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, TryLockError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const DIR: &str = "crashes";
pub const LOG_FILE: &str = "shell.log";
pub const DEADLINE: Duration = Duration::from_millis(200);
pub const KEEP: usize = 10;
const TRACE_MAX: usize = 8192;
const POLL: Duration = Duration::from_millis(5);

pub type Flush = Box<dyn Fn(Duration) + Send + Sync>;

struct Armed {
    dir: PathBuf,
    version: String,
}

static ARMED: OnceLock<Armed> = OnceLock::new();
static FLUSH: OnceLock<Flush> = OnceLock::new();
static SEQ: AtomicU32 = AtomicU32::new(0);

pub fn file_name(unix_secs: u64, seq: u32) -> String {
    if seq == 0 { format!("crash-{unix_secs}.txt") } else { format!("crash-{unix_secs}-{seq}.txt") }
}

pub fn is_crash_file(name: &str) -> bool {
    name.strip_prefix("crash-").is_some_and(|rest| rest.ends_with(".txt") && rest.len() > 4)
}

pub fn render(version: &str, unix_secs: u64, thread: &str, location: &str, message: &str, trace: &str) -> String {
    let trace: String = trace.chars().take(TRACE_MAX).collect();
    format!("Orrery {version}\npanic at {unix_secs}\nthread {thread}\n{location}\n{message}\n\n{trace}\n")
}

pub fn try_lock_until<T>(m: &Mutex<T>, deadline: Duration) -> Option<MutexGuard<'_, T>> {
    let until = Instant::now() + deadline;
    loop {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(TryLockError::WouldBlock) => {
                if Instant::now() >= until {
                    return None;
                }
                std::thread::sleep(POLL);
            }
        }
    }
}

pub fn append_log(dir: &Path, line: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut f = OpenOptions::new().create(true).append(true).open(dir.join(LOG_FILE))?;
    writeln!(f, "{line}")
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
    let mut files: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(crashes)
        .map(|rd| {
            rd.filter_map(Result::ok)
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

fn unix_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn record(dir: &Path, version: &str, thread: &str, location: &str, message: &str, flush: Option<&Flush>) -> Option<PathBuf> {
    let secs = unix_secs();
    let _ = append_log(dir, &format!("[win] panic at {secs} thread {thread} {location}: {message}"));
    if let Some(f) = flush {
        f(DEADLINE);
    }
    let trace = std::backtrace::Backtrace::force_capture().to_string();
    let body = render(version, secs, thread, location, message, &trace);
    let seq = SEQ.fetch_add(1, Ordering::SeqCst);
    match write(dir, &file_name(secs, seq), &body) {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("[win] crash write: {e}");
            None
        }
    }
}

pub fn set_flush(flush: Flush) -> bool {
    FLUSH.set(flush).is_ok()
}

fn describe(info: &std::panic::PanicHookInfo<'_>) -> (String, String, String) {
    let thread = std::thread::current().name().unwrap_or("unnamed").to_owned();
    let location = info.location().map_or_else(|| "unknown".to_owned(), |l| format!("{}:{}", l.file(), l.line()));
    let payload = info.payload();
    let message = payload.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| payload.downcast_ref::<String>().cloned()).unwrap_or_default();
    (thread, location, message)
}

pub fn install(dir: &Path, version: &str) -> bool {
    if ARMED.set(Armed { dir: dir.to_path_buf(), version: version.to_owned() }).is_err() {
        return false;
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        if let Some(armed) = ARMED.get() {
            let (thread, location, message) = describe(info);
            record(&armed.dir, &armed.version, &thread, &location, &message, FLUSH.get());
        }
        std::process::abort();
    }));
    true
}
