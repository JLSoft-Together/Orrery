use super::*;

pub(super) fn e2e_on() -> bool {
    cfg!(debug_assertions) || crate::config::e2e_isolated()
}

pub(super) fn auto_confirm() -> bool {
    std::env::var("CCM_E2E_DISKMAP_CONFIRM").is_ok_and(|v| v == "1") && e2e_on()
}

pub(super) fn fake_root() -> Option<PathBuf> {
    std::env::var("CCM_E2E_DISKMOVE").ok().filter(|v| !v.is_empty() && e2e_on()).map(PathBuf::from)
}

pub fn fake_suggestions(fake: &Path) -> Vec<Suggestion> {
    let h = fake.join("home");
    let p = |rel: &[&str]| rel.iter().fold(h.clone(), |acc, s| acc.join(s)).to_string_lossy().into_owned();
    vec![
        Suggestion { kind: "gradle", path: p(&[".gradle"]), guide: false },
        Suggestion { kind: "avd", path: p(&[".android", "avd"]), guide: false },
        Suggestion { kind: "npm", path: p(&["npm-cache"]), guide: false },
        Suggestion { kind: "docker", path: p(&["Docker"]), guide: true },
    ]
}

pub fn fake_volumes(fake: &Path) -> Vec<VolumeInfo> {
    let base = fake.join("vols");
    let mut names: Vec<String> = std::fs::read_dir(&base).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    names.sort();
    names
        .into_iter()
        .map(|n| {
            let mount = base.join(&n).to_string_lossy().into_owned();
            let (free, total) = tree::space_of(&mount).unwrap_or((0, 0));
            VolumeInfo { network: n.starts_with("net"), label: n, mount, total, free }
        })
        .collect()
}

pub fn fake_dev(fake: &Path, p: &str, plat: Plat) -> Option<String> {
    tree::lstat(Path::new(p))?;
    let base = fake.join("vols").to_string_lossy().to_lowercase();
    let lower = p.to_lowercase();
    if !guard::is_under(&lower, &base, plat) || guard::path_key(&guard::normalize(&lower, plat), plat) == guard::path_key(&guard::normalize(&base, plat), plat) {
        return Some("1".into());
    }
    let rest = guard::normalize(&lower, plat)[guard::normalize(&base, plat).len()..].trim_start_matches(['\\', '/']).to_owned();
    let first = rest.split(['\\', '/']).next().unwrap_or("");
    let mut h: u32 = 7;
    for c in first.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(u32::from(c));
    }
    Some((100 + h % 100_000).to_string())
}

pub struct AppDeps {
    pub(super) core: Weak<HostCore>,
    pub(super) fake: Option<PathBuf>,
}

impl AppDeps {
    pub(super) fn core(&self) -> Option<Arc<HostCore>> {
        self.core.upgrade()
    }

    pub(super) fn disk(&self) -> Option<Arc<crate::disk::map::DiskMap>> {
        self.core()?.disk_map()
    }
}

pub fn pick_folder(core: &HostCore) -> Option<String> {
    core.ui().pick(&crate::hosts::pick(None, true)).and_then(|v| v.into_iter().next()).map(|p| p.to_string_lossy().into_owned())
}

impl Deps for AppDeps {
    fn plat(&self) -> Plat {
        Plat::host()
    }

    fn home(&self) -> String {
        self.core().map(|c| crate::disk::map::home_of(&c)).unwrap_or_default()
    }

    fn data_dir(&self) -> PathBuf {
        self.core().map(|c| c.data_dir.clone()).unwrap_or_default()
    }

    fn keep(&self) -> Vec<String> {
        self.core().map(|c| crate::disk::map::keep_of(&c)).unwrap_or_default()
    }

    fn self_dirs(&self) -> Vec<String> {
        let mut out: Vec<PathBuf> = Vec::new();
        if let Some(c) = self.core() {
            out.extend(crate::disk::map::app_data_dirs(&c));
            out.push(c.data_dir.clone());
            out.push(crate::disk::map::webview_dir(&c));
        }
        out.extend(crate::disk::map::exe_dir());
        if cfg!(debug_assertions) {
            out.extend(crate::disk::clean::repo_dir());
        }
        out.into_iter().map(|d| d.to_string_lossy().into_owned()).filter(|s| !s.is_empty()).collect()
    }

    fn volumes(&self) -> Vec<VolumeInfo> {
        if let Some(f) = &self.fake {
            return fake_volumes(f);
        }
        let Some(m) = self.disk() else { return Vec::new() };
        m.volumes()
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|v| VolumeInfo {
                        mount: v["mount"].as_str().unwrap_or("").to_owned(),
                        label: v["label"].as_str().unwrap_or("").to_owned(),
                        network: v["network"] == json!(true),
                        total: num(v.get("total")),
                        free: num(v.get("free")),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn suggest(&self) -> Vec<Suggestion> {
        match &self.fake {
            Some(f) => fake_suggestions(f),
            None => move_suggestions(Plat::host(), &self.home(), &|k| std::env::var(k).ok()),
        }
    }

    fn holders(&self) -> Vec<ProcInfo> {
        if let Some(f) = &self.fake {
            return parse_proc_lines(&std::fs::read_to_string(f.join("procs.txt")).unwrap_or_default());
        }
        let Some(rows) = core_procs::table() else { return Vec::new() };
        let tools: Vec<(u32, String)> = rows.into_iter().filter(|r| is_tool(&r.name)).map(|r| (r.pid, r.name.to_lowercase())).collect();
        if tools.is_empty() {
            return Vec::new();
        }
        let pids: Vec<u32> = tools.iter().map(|t| t.0).collect();
        let cmds: HashMap<u32, String> = core_procs::cmdline(&pids).into_iter().map(|c| (c.pid, c.cmd)).collect();
        tools.into_iter().map(|(pid, name)| ProcInfo { name, cmd: cmds.get(&pid).cloned().unwrap_or_default() }).collect()
    }

    fn confirm(&self, ask: &MoveAsk) -> bool {
        if auto_confirm() {
            return true;
        }
        let Some(c) = self.core() else { return false };
        let b = move_box(ask, &c.locale());
        c.ask_ok(&b.message, &b.detail, &b.ok, &b.cancel)
    }

    fn trash(&self, p: &str) -> Result<(), String> {
        if tree::lstat(Path::new(p)).is_none() {
            return Err("ENOENT".into());
        }
        trash::delete(p).map_err(|e| e.to_string())
    }

    fn record(&self, e: Value) {
        if let Some(m) = self.disk() {
            m.history.append(&e);
        }
    }

    fn emit(&self, p: Value) {
        if let Some(c) = self.core() {
            c.emit(PROGRESS, p);
        }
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

    fn clean_known(&self, p: &str) -> Option<String> {
        crate::disk::clean::known_plain(&*self.core()?, p)
    }

    fn pick(&self) -> Option<String> {
        if let Some(f) = &self.fake {
            return std::fs::read_to_string(f.join("pick.txt")).ok().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        }
        pick_folder(&*self.core()?)
    }

    fn free_of(&self, p: &str) -> Option<u64> {
        tree::space_of(p).map(|s| s.0)
    }

    fn dev_of(&self, p: &str) -> Option<String> {
        match &self.fake {
            Some(f) => fake_dev(f, p, Plat::host()),
            None => tree::dev_of(p),
        }
    }

    fn now(&self) -> u64 {
        crate::disk::map::now_ms()
    }
}
