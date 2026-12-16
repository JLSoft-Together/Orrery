use super::*;

pub(super) fn e2e_on() -> bool {
    cfg!(debug_assertions) || crate::config::e2e_isolated()
}

pub fn e2e_env(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty() && e2e_on())
}

pub(super) fn auto_confirm() -> bool {
    e2e_env("CCM_E2E_DISKMAP_CONFIRM").is_some_and(|v| v == "1")
}

pub struct AppDeps {
    pub(super) core: Weak<HostCore>,
}

impl AppDeps {
    pub(super) fn core(&self) -> Option<Arc<HostCore>> {
        self.core.upgrade()
    }

    pub(super) fn disk(&self) -> Option<Arc<crate::disk::map::DiskMap>> {
        self.core()?.disk_map()
    }

    pub(super) fn locale(&self) -> String {
        self.core().map(|c| c.locale()).unwrap_or_default()
    }

    pub(super) fn ask_n(&self, b: &BoxN) -> usize {
        match self.core() {
            Some(c) => crate::disk::clean_text::ask_buttons(&c, b),
            None => b.buttons.len().saturating_sub(1),
        }
    }
}

pub(super) fn desk_runs(core: &HostCore) -> Vec<Value> {
    match core.desk() {
        Some(d) => d.dispatch("desk:run-sessions", Value::Null).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default(),
        None => Vec::new(),
    }
}

pub fn repo_dir() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(4).map(Path::to_path_buf)
}

impl Deps for AppDeps {
    fn plat(&self) -> Plat {
        Plat::host()
    }

    fn home(&self) -> String {
        self.core().map(|c| crate::disk::map::home_of(&c)).unwrap_or_default()
    }

    fn env(&self, k: &str) -> Option<String> {
        std::env::var(k).ok()
    }

    fn keep(&self) -> Vec<String> {
        self.core().map(|c| crate::disk::map::keep_of(&c)).unwrap_or_default()
    }

    fn self_dirs(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if let Some(dir) = crate::disk::map::exe_dir() {
            out.push(dir.to_string_lossy().into_owned());
        }
        if let Some(c) = self.core() {
            out.push(c.data_dir.to_string_lossy().into_owned());
        }
        if cfg!(debug_assertions) {
            if let Some(repo) = repo_dir() {
                out.push(repo.to_string_lossy().into_owned());
            }
        }
        out
    }

    fn running(&self) -> Vec<Holder> {
        let mut out = Vec::new();
        let runs = self.core().map(|c| desk_runs(&c)).unwrap_or_default();
        for r in runs {
            let live = core_desk::run::sessions::is_live(r["state"].as_str().unwrap_or(""));
            if let Some(cwd) = r["cwd"].as_str().filter(|c| live && !c.is_empty()) {
                out.push(Holder { cwd: cwd.to_owned(), lock: "run" });
            }
        }
        let report = core_serve::sampler::latest_resources().unwrap_or(Value::Null);
        for s in report["servers"].as_array().into_iter().flatten() {
            if let Some(cwd) = s["cwd"].as_str().filter(|c| !c.is_empty() && s["kind"] != json!("daemon")) {
                out.push(Holder { cwd: cwd.to_owned(), lock: "server" });
            }
        }
        out
    }

    fn emit(&self, p: Value) {
        if let Some(c) = self.core() {
            c.emit(PROGRESS, p);
        }
    }

    fn confirm(&self, ask: &Ask, second: bool) -> bool {
        if auto_confirm() {
            return true;
        }
        let Some(c) = self.core() else { return false };
        let b = delete_box(ask, second, &c.locale(), cfg!(target_os = "macos"));
        c.ask_ok(&b.message, &b.detail, &b.ok, &b.cancel)
    }

    fn ask_one_tap(&self, ask: &OneTapAsk) -> OneTap {
        if auto_confirm() {
            return OneTap::Clean;
        }
        let b = one_tap_box(ask, &self.locale(), cfg!(target_os = "macos"));
        match self.ask_n(&b) {
            0 => OneTap::Clean,
            1 if ask.perm_count > 0 => OneTap::Trash,
            _ => OneTap::Cancel,
        }
    }

    fn ask_bin(&self, bytes: u64, count: u64) -> bool {
        if auto_confirm() {
            return true;
        }
        self.ask_n(&bin_box(bytes, count, &self.locale(), cfg!(target_os = "macos"))) == 0
    }

    fn ask_command(&self, ask: &CommandAsk) -> bool {
        if auto_confirm() {
            return true;
        }
        self.ask_n(&command_box(ask, &self.locale())) == 0
    }

    fn trash(&self, p: &str) -> Result<(), String> {
        crate::disk::map::trash_path(p)
    }

    fn remove(&self, p: &str) -> Result<(), String> {
        crate::disk::map::remove_path(p)
    }

    fn measure(&self, p: &str) -> Option<u64> {
        crate::disk::map::measure_rest(p)
    }

    fn record(&self, e: Value) {
        if let Some(m) = self.disk() {
            m.history.append(&e);
        }
    }

    fn forget(&self, paths: &[String]) {
        let Some(m) = self.disk() else { return };
        if !m.host.running() {
            return;
        }
        let _ = m.host.call("disk.forget", json!({ "paths": paths }));
        let host = m.host.clone();
        std::thread::spawn(move || {
            let _ = host.call("disk.save", json!({}));
        });
    }

    fn index_size(&self, p: &str) -> Option<u64> {
        let m = self.disk()?;
        if !m.host.running() {
            return None;
        }
        let st = crate::disk::map::to_status(&m.host.call("disk.status", json!({})).ok()?);
        if st["indexed"] != json!(true) || st["scanning"] == json!(true) {
            return None;
        }
        if !crate::disk::map::status_roots(&st).iter().any(|r| guard::is_under(p, r, Plat::host())) {
            return None;
        }
        m.size_of(p)
    }

    fn now(&self) -> f64 {
        crate::disk::map::now_ms() as f64
    }
}
