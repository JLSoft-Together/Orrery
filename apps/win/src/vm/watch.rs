use notify::{RecursiveMode, Watcher};
use parking_lot::Mutex;
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const DEBOUNCE: Duration = Duration::from_millis(400);
pub const MAX_DELAY: Duration = Duration::from_secs(2);
const SKIP_DIRS: [&str; 8] = ["target", "node_modules", "build", "dist", ".gradle", ".next", ".idea", "DerivedData"];

pub struct WatchHandle {
    pub ticks: async_channel::Receiver<()>,
    _guard: Box<dyn Send>,
}

impl WatchHandle {
    pub async fn tick(&self) -> bool {
        self.ticks.recv().await.is_ok()
    }
}

pub trait RepoWatcher: Send + Sync {
    fn watch(&self, root: &str) -> Option<WatchHandle>;
}

pub struct NoWatcher;

impl RepoWatcher for NoWatcher {
    fn watch(&self, _: &str) -> Option<WatchHandle> {
        None
    }
}

#[derive(Default)]
pub struct ManualWatcher {
    senders: Mutex<Vec<async_channel::Sender<()>>>,
}

impl ManualWatcher {
    pub fn fire(&self) {
        self.senders.lock().retain(|s| s.try_send(()).is_ok() || !s.is_closed());
    }
}

impl RepoWatcher for ManualWatcher {
    fn watch(&self, _: &str) -> Option<WatchHandle> {
        let (tx, rx) = async_channel::bounded(1);
        self.senders.lock().push(tx);
        Some(WatchHandle { ticks: rx, _guard: Box::new(()) })
    }
}

pub fn relevant(path: &Path, root: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(root) else { return false };
    let parts: Vec<String> = rel.components().filter_map(|c| if let Component::Normal(s) = c { Some(s.to_string_lossy().into_owned()) } else { None }).collect();
    match parts.first().map(String::as_str) {
        None => false,
        Some(".git") => matches!(parts.get(1).map(String::as_str), Some("index" | "HEAD" | "refs")),
        Some(_) => !parts.iter().any(|p| SKIP_DIRS.contains(&p.as_str())),
    }
}

pub struct FsWatcher;

fn debounce(raw: mpsc::Receiver<Vec<PathBuf>>, root: PathBuf, tx: async_channel::Sender<()>) {
    while let Ok(first) = raw.recv() {
        let mut hit = first.iter().any(|p| relevant(p, &root));
        let start = Instant::now();
        loop {
            let left = MAX_DELAY.saturating_sub(start.elapsed());
            match raw.recv_timeout(DEBOUNCE.min(left)) {
                Ok(paths) => hit |= paths.iter().any(|p| relevant(p, &root)),
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
            if start.elapsed() >= MAX_DELAY {
                break;
            }
        }
        if hit && tx.try_send(()).is_err() && tx.is_closed() {
            return;
        }
    }
}

impl RepoWatcher for FsWatcher {
    fn watch(&self, root: &str) -> Option<WatchHandle> {
        let root = std::fs::canonicalize(root).ok()?;
        let (raw_tx, raw_rx) = mpsc::channel::<Vec<PathBuf>>();
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(ev) = res {
                let _ = raw_tx.send(ev.paths);
            }
        })
        .ok()?;
        watcher.watch(&root, RecursiveMode::Recursive).ok()?;
        let (tx, rx) = async_channel::bounded(1);
        std::thread::Builder::new().name("orrery-watch".into()).spawn(move || debounce(raw_rx, root, tx)).ok()?;
        Some(WatchHandle { ticks: rx, _guard: Box::new(watcher) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_noise() {
        let root = Path::new("/r");
        assert!(relevant(Path::new("/r/src/a.rs"), root));
        assert!(relevant(Path::new("/r/.git/index"), root));
        assert!(relevant(Path::new("/r/.git/refs/heads/main"), root));
        assert!(!relevant(Path::new("/r/.git/objects/ab/cd"), root));
        assert!(!relevant(Path::new("/r/.git/index.lock"), root));
        assert!(!relevant(Path::new("/r/apps/win/target/debug/x"), root));
        assert!(!relevant(Path::new("/r/web/node_modules/a/b.js"), root));
        assert!(!relevant(Path::new("/other/a.rs"), root));
    }

    #[test]
    fn debounces_bursts_into_one_tick() {
        let (raw_tx, raw_rx) = mpsc::channel();
        let (tx, rx) = async_channel::bounded(1);
        let t = std::thread::spawn(move || debounce(raw_rx, PathBuf::from("/r"), tx));
        for i in 0..20 {
            raw_tx.send(vec![PathBuf::from(format!("/r/src/{i}.rs"))]).expect("send");
        }
        raw_tx.send(vec![PathBuf::from("/r/target/x")]).expect("send");
        std::thread::sleep(DEBOUNCE * 2);
        assert!(rx.try_recv().is_ok());
        assert!(rx.try_recv().is_err());
        raw_tx.send(vec![PathBuf::from("/r/.git/objects/x")]).expect("send");
        std::thread::sleep(DEBOUNCE * 2);
        assert!(rx.try_recv().is_err());
        drop(raw_tx);
        t.join().expect("join");
    }

    #[test]
    fn fs_watcher_ticks_on_real_change() {
        let dir = std::env::temp_dir().join(format!("orrery-win-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let Some(h) = FsWatcher.watch(&dir.to_string_lossy()) else { return };
        std::thread::sleep(Duration::from_millis(200));
        std::fs::write(dir.join("a.txt"), "x").expect("write");
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut got = false;
        while Instant::now() < deadline && !got {
            got = h.ticks.try_recv().is_ok();
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(got);
    }
}
