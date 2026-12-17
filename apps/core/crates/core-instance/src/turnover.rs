use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use crate::ctl::Shared;
use crate::info::now_ms;
use crate::paths::canonical;

pub const CLOSED_FILE: &str = "instance.closed";

type Live = Vec<(PathBuf, Weak<Shared>)>;

static LIVE: Mutex<Live> = Mutex::new(Vec::new());

fn live() -> MutexGuard<'static, Live> {
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn track(dir: &Path, shared: &Arc<Shared>) {
    let mut all = live();
    all.retain(|(_, s)| s.strong_count() > 0);
    all.push((dir.to_path_buf(), Arc::downgrade(shared)));
}

pub(crate) fn stamp(dir: &Path) {
    let _ = std::fs::write(dir.join(CLOSED_FILE), now_ms().to_string());
}

pub fn begin_close(data_dir: &Path) {
    let dir = canonical(data_dir);
    for shared in live().iter().filter(|(d, _)| *d == dir).filter_map(|(_, s)| s.upgrade()) {
        shared.closing.store(true, Ordering::SeqCst);
    }
    stamp(&dir);
}

pub fn closed_within(data_dir: &Path, window: Duration) -> bool {
    let at = std::fs::read_to_string(canonical(data_dir).join(CLOSED_FILE)).ok().and_then(|t| t.trim().parse::<u64>().ok());
    at.and_then(|at| now_ms().checked_sub(at)).is_some_and(|ago| u128::from(ago) <= window.as_millis())
}

pub fn turning(e: &io::Error) -> bool {
    use io::ErrorKind::{BrokenPipe, ConnectionRefused, ConnectionReset, NotConnected, NotFound};
    matches!(e.kind(), NotFound | ConnectionRefused | ConnectionReset | NotConnected | BrokenPipe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_close_is_recent_only_inside_the_window() {
        let dir = crate::testdir::TempDir::new("turnover");
        let long = Duration::from_secs(15);
        assert!(!closed_within(dir.path(), long));
        stamp(dir.path());
        assert!(closed_within(dir.path(), long));
        std::fs::write(dir.path().join(CLOSED_FILE), (now_ms() - 60_000).to_string()).unwrap();
        assert!(!closed_within(dir.path(), long));
        std::fs::write(dir.path().join(CLOSED_FILE), (now_ms() + 60_000).to_string()).unwrap();
        assert!(!closed_within(dir.path(), long));
        std::fs::write(dir.path().join(CLOSED_FILE), "junk").unwrap();
        assert!(!closed_within(dir.path(), long));
    }
}
