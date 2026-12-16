use super::*;

impl<D: Deps> Service<D> {
    pub fn new(deps: D) -> Self {
        let journal = Journal::new(deps.data_dir().join("disk").join("moves.jsonl"));
        Service { deps, journal, inner: Mutex::new(Inner::default()) }
    }

    pub(super) fn plat(&self) -> Plat {
        self.deps.plat()
    }

    pub(super) fn key(&self, p: &str) -> String {
        guard::path_key(&guard::normalize(p, self.plat()), self.plat())
    }

    pub(super) fn emit(&self, id: &str, phase: &str, bytes: u64, total: u64, files: u64) {
        self.deps.emit(json!({ "id": id, "phase": phase, "bytes": bytes, "total": total, "files": files }));
    }

    pub(super) fn busy(&self) -> bool {
        let i = lock(&self.inner);
        i.running.is_some() || i.abort.is_some()
    }

    pub(super) fn ctx(&self, root: &str) -> GuardContext {
        GuardContext { home: self.deps.home(), keep: self.deps.keep(), roots: vec![root.to_owned()], volumes: Vec::new() }
    }

    pub(super) fn block(&self, p: &str) -> Option<&'static str> {
        let plat = self.plat();
        let Some(st) = tree::lstat(Path::new(p)) else { return Some("missing") };
        if st.file_type().is_symlink() {
            let moved = self.journal.entries().iter().any(|e| e.kind == "move" && (e.stage == "done" || e.stage == "cleaned") && self.key(&e.source) == self.key(p));
            return Some(if moved { "moved" } else { "link" });
        }
        if !st.is_dir() {
            return Some("notDir");
        }
        if guard::resolve_deletable(p, &self.ctx(p), plat, &RealIo).is_err() {
            return Some("guard");
        }
        let data = self.deps.data_dir().to_string_lossy().into_owned();
        let mine = self.deps.self_dirs().iter().any(|s| !s.is_empty() && (guard::is_under(p, s, plat) || guard::is_under(s, p, plat)));
        if mine || guard::is_under(p, &data, plat) || guard::is_under(&data, p, plat) {
            return Some("self");
        }
        if tree::lstat(Path::new(&format!("{p}{MOVE_SUFFIX}"))).is_some() || tree::lstat(Path::new(&format!("{p}{MOVE_BACK_SUFFIX}"))).is_some() {
            return Some("pending");
        }
        None
    }

    pub(super) fn add_candidate(&self, kind: &'static str, p: &str, guide: bool) -> Candidate {
        let abs = guard::normalize(p, self.plat());
        let existing = lock(&self.inner).candidates.iter().find(|c| self.key(&c.path) == self.key(&abs)).cloned();
        let block = if guide { None } else { self.block(&abs) };
        let size = if block.is_some() { None } else { self.deps.index_size(&abs) };
        let c = Candidate {
            id: existing.as_ref().map_or_else(|| self.deps.new_id(), |e| e.id.clone()),
            path: abs,
            kind: match &existing {
                Some(e) if e.kind != "picked" => e.kind,
                _ => kind,
            },
            size,
            guide,
            block,
        };
        let mut i = lock(&self.inner);
        match i.candidates.iter_mut().find(|x| x.id == c.id) {
            Some(slot) => *slot = c.clone(),
            None => i.candidates.push(c.clone()),
        }
        c
    }

    pub(super) fn view(c: &Candidate) -> Value {
        let mut v = json!({ "id": c.id, "path": c.path, "kind": c.kind });
        if c.guide {
            v["guide"] = json!(true);
        }
        if let Some(b) = c.block {
            v["block"] = json!(b);
        }
        if let Some(s) = c.size {
            v["size"] = json!(s);
        }
        v
    }

    pub(super) fn candidate(&self, id: &str) -> Option<Candidate> {
        lock(&self.inner).candidates.iter().find(|c| c.id == id).cloned()
    }

    pub fn list(&self) -> Value {
        for s in self.deps.suggest() {
            if !s.path.is_empty() {
                self.add_candidate(s.kind, &s.path, s.guide);
            }
        }
        let again: Vec<(&'static str, String)> = lock(&self.inner).candidates.iter().filter(|c| c.kind == "picked" || c.kind == "clean").map(|c| (c.kind, c.path.clone())).collect();
        for (kind, path) in again {
            self.add_candidate(kind, &path, false);
        }
        Value::Array(lock(&self.inner).candidates.iter().map(Self::view).collect())
    }

    pub fn pick(&self) -> Value {
        match self.deps.pick().filter(|p| guard::is_absolute(p, self.plat())) {
            Some(p) => Self::view(&self.add_candidate("picked", &p, false)),
            None => Value::Null,
        }
    }

    pub fn from_clean(&self, p: &str, open: bool) -> Value {
        let known = if open { guard::is_absolute(p, self.plat()).then(|| p.to_owned()) } else { self.deps.clean_known(p) };
        match known {
            Some(k) => Self::view(&self.add_candidate("clean", &k, false)),
            None => Value::Null,
        }
    }

    pub(super) fn volume_list(&self, c: &Candidate) -> Vec<(String, String, u64, u64, Option<&'static str>)> {
        let plat = self.plat();
        let src_dev = self.deps.dev_of(&guard::parent(&c.path, plat));
        let mut out = Vec::new();
        for v in self.deps.volumes() {
            if v.mount.is_empty() {
                continue;
            }
            let dev = self.deps.dev_of(&v.mount);
            let free = self.deps.free_of(&v.mount).unwrap_or(v.free);
            let same = dev.is_some() && dev == src_dev;
            let inside = guard::is_under(&v.mount, &c.path, plat);
            let reason = if dev.is_none() {
                Some("missing")
            } else if v.network {
                Some("network")
            } else if same || inside {
                Some("same")
            } else if c.size.is_some_and(|s| free < move_need(s)) {
                Some("space")
            } else {
                None
            };
            out.push((v.mount, v.label, free, v.total, reason));
        }
        out
    }

    pub fn volumes(&self, candidate: &str) -> Value {
        let Some(c) = self.candidate(candidate) else { return json!([]) };
        Value::Array(
            self.volume_list(&c)
                .into_iter()
                .map(|(mount, label, free, total, reason)| {
                    let mut v = json!({ "mount": mount, "label": label, "free": free, "total": total, "ok": reason.is_none() });
                    if let Some(r) = reason {
                        v["reason"] = json!(r);
                    }
                    v
                })
                .collect(),
        )
    }

    pub fn cancel(&self) -> bool {
        match &lock(&self.inner).abort {
            Some(a) => {
                a.store(true, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }

    pub(super) fn target_for(&self, source: &str, mount: &str) -> Option<String> {
        let plat = self.plat();
        let base = guard::join(mount, MOVE_DIR, plat);
        let name = guard::base_name(source, plat);
        (1..100).map(|i| guard::join(&base, &if i == 1 { name.clone() } else { format!("{name}-{i}") }, plat)).find(|t| tree::lstat(Path::new(t)).is_none())
    }

    pub fn lock_of(&self, source: &str) -> Option<String> {
        if let Some(h) = holder_of(source, &self.deps.holders(), self.plat()) {
            return Some(h);
        }
        let probe = format!("{source}.orrery-probe");
        if let Err(c) = tree::rename(Path::new(source), Path::new(&probe)) {
            return tree::lock_code(&c).then(|| "probe".to_owned());
        }
        let _ = tree::retry(|| tree::rename(Path::new(&probe), Path::new(source)));
        None
    }

    pub(super) fn begin_abort(&self) -> Option<Arc<AtomicBool>> {
        let mut i = lock(&self.inner);
        if i.running.is_some() || i.abort.is_some() {
            return None;
        }
        let a = Arc::new(AtomicBool::new(false));
        i.abort = Some(a.clone());
        Some(a)
    }

    pub(super) fn end_abort(&self) {
        lock(&self.inner).abort = None;
    }
}
