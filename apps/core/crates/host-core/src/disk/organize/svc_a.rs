use super::*;

impl Organize {
    pub fn new(cfg: Config) -> Arc<Organize> {
        let runs = RunStore::new(&cfg.data_dir.join("organize"));
        Arc::new_cyclic(|me| Organize { cfg, me: me.clone(), settings: Mutex::new(None), plans: Mutex::new(Vec::new()), serial: Mutex::new(()), slots: Mutex::new(HashMap::new()), timers: Mutex::new(Timers::default()), wake: Condvar::new(), disposed: AtomicBool::new(false), runs })
    }

    pub(super) fn now(&self) -> f64 {
        crate::disk::map::now_ms() as f64
    }

    pub(super) fn plat(&self) -> Plat {
        self.cfg.plat
    }

    pub(super) fn key(&self, p: &str) -> String {
        key_of(p, self.plat())
    }

    pub(super) fn same(&self, a: &str, b: &str) -> bool {
        self.key(a) == self.key(b)
    }

    pub(super) fn settings_file(&self) -> PathBuf {
        self.cfg.data_dir.join("organize").join("settings.json")
    }

    pub(super) fn ctx(&self, source: &str) -> GuardContext {
        GuardContext { home: self.cfg.home.clone(), keep: Vec::new(), roots: vec![source.to_owned()], volumes: Vec::new() }
    }

    pub(super) fn in_tree(&self, p: &str) -> bool {
        let plat = self.plat();
        let n = guard::normalize(p, plat);
        self.cfg.app_dirs.iter().filter(|d| !d.is_empty()).any(|d| guard::is_under(&n, d, plat) || guard::is_under(d, &n, plat))
    }

    pub(super) fn resolve(&self, p: &str, source: &str) -> Result<guard::Canonical, String> {
        if self.in_tree(p) {
            return Err("protected".into());
        }
        let c = guard::resolve_deletable(p, &self.ctx(source), self.plat(), &RealIo).map_err(str::to_owned)?;
        if self.in_tree(&c.path) {
            return Err("protected".into());
        }
        Ok(c)
    }

    pub fn load(&self) -> Stored {
        let mut slot = lock(&self.settings);
        if let Some(s) = slot.as_ref() {
            return s.clone();
        }
        let raw: Value = std::fs::read_to_string(self.settings_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!({}));
        let patch = clean_patch(&raw);
        let plat = self.plat();
        let sources: Vec<String> = match raw.get("sources").and_then(Value::as_array) {
            Some(a) => a.iter().filter_map(Value::as_str).filter(|s| guard::is_absolute(s, plat)).take(MAX_SOURCES).map(str::to_owned).collect(),
            None if !self.cfg.downloads.is_empty() => vec![self.cfg.downloads.clone()],
            None => Vec::new(),
        };
        let since: HashMap<String, f64> = raw.get("since").and_then(Value::as_object).map(|o| o.iter().filter_map(|(k, v)| v.as_f64().filter(|n| n.is_finite()).map(|n| (k.clone(), n))).collect()).unwrap_or_default();
        let source = match patch.source.as_ref() {
            Some(s) if sources.iter().any(|x| self.same(x, s)) => s.clone(),
            _ => sources.first().cloned().unwrap_or_default(),
        };
        let s = Stored { sources, source, mode: patch.mode.unwrap_or_else(|| "type".into()), kinds: patch.kinds.unwrap_or_else(|| rules::KINDS.iter().map(|k| (*k).to_owned()).collect()), rules: patch.rules.unwrap_or_default(), auto: patch.auto.unwrap_or(false), since };
        *slot = Some(s.clone());
        s
    }

    pub(super) fn store(&self, s: Stored) {
        let file = self.settings_file();
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = file.with_file_name(format!("settings.json.{}.tmp", hex(3)));
        if std::fs::write(&tmp, serde_json::to_string_pretty(&s.file_json()).unwrap_or_default()).is_ok() && std::fs::rename(&tmp, &file).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        *lock(&self.settings) = Some(s);
    }

    pub fn check_source(&self, p: &str) -> Result<String, String> {
        let c = self.resolve(p, p)?;
        if c.missing {
            return Err("missing".into());
        }
        if c.link {
            return Err("link".into());
        }
        match std::fs::metadata(&c.path) {
            Ok(m) if m.is_dir() => Ok(c.path),
            Ok(_) => Err("notdir".into()),
            Err(_) => Err("missing".into()),
        }
    }

    pub(super) fn label_of(&self, p: &str) -> &'static str {
        if !self.cfg.downloads.is_empty() && self.same(p, &self.cfg.downloads) {
            "downloads"
        } else if !self.cfg.desktop.is_empty() && self.same(p, &self.cfg.desktop) {
            "desktop"
        } else {
            "custom"
        }
    }

    pub fn state(&self) -> Value {
        let s = self.load();
        let sources: Vec<Value> = s
            .sources
            .iter()
            .map(|p| match self.check_source(p) {
                Ok(_) => json!({ "path": p, "label": self.label_of(p), "ok": true }),
                Err(reason) => json!({ "path": p, "label": self.label_of(p), "ok": false, "reason": reason }),
            })
            .collect();
        let watching: Vec<String> = lock(&self.slots).values().filter(|w| w.watcher.is_some()).map(|w| w.source.clone()).collect();
        json!({ "settings": s.settings_json(), "sources": sources, "runs": self.runs.list(50), "watching": watching, "stableMs": self.cfg.stable_ms })
    }

    pub fn patch(&self, v: &Value) -> Value {
        let mut s = self.load();
        let p = clean_patch(v);
        if let Some(src) = &p.source {
            if let Some(hit) = s.sources.iter().find(|x| self.same(x, src)).cloned() {
                s.source = hit;
            }
        }
        if let Some(m) = p.mode {
            s.mode = m;
        }
        if let Some(k) = p.kinds {
            s.kinds = k;
        }
        if let Some(r) = p.rules {
            s.rules = r;
        }
        if let Some(auto) = p.auto.filter(|a| *a != s.auto) {
            s.auto = auto;
            if auto {
                let now = self.now();
                for src in s.sources.clone() {
                    s.since.insert(self.key(&src), now);
                }
            }
        }
        self.store(s);
        self.sync_watchers();
        self.state()
    }

    pub fn add_source(&self, p: Option<String>) -> Value {
        let Some(p) = p.filter(|p| !p.is_empty()) else { return json!({ "state": self.state() }) };
        let checked = match self.check_source(&p) {
            Ok(c) => c,
            Err(reason) => return json!({ "state": self.state(), "reason": reason }),
        };
        let mut s = self.load();
        if !s.sources.iter().any(|x| self.same(x, &checked)) {
            if s.sources.len() >= MAX_SOURCES {
                return json!({ "state": self.state(), "reason": "limit" });
            }
            s.sources.push(checked.clone());
            s.since.insert(self.key(&checked), self.now());
        }
        if let Some(hit) = s.sources.iter().find(|x| self.same(x, &checked)).cloned() {
            s.source = hit;
        }
        self.store(s);
        self.sync_watchers();
        json!({ "state": self.state() })
    }

    pub fn remove_source(&self, v: &Value) -> Value {
        if let Some(p) = v.as_str() {
            let mut s = self.load();
            s.sources.retain(|x| !self.same(x, p));
            s.since.remove(&self.key(p));
            if !s.sources.iter().any(|x| self.same(x, &s.source)) {
                s.source = s.sources.first().cloned().unwrap_or_default();
            }
            self.store(s);
            self.sync_watchers();
        }
        self.state()
    }

    pub(super) fn opts<'a>(&self, s: &'a Stored, locale: &'a str, now: f64, since: Option<f64>) -> PlanOpts<'a> {
        PlanOpts { mode: &s.mode, kinds: &s.kinds, rules: &s.rules, locale, plat: self.plat(), now, stable_ms: self.cfg.stable_ms as f64, since, max: MAX_PLAN_MOVES }
    }

    pub fn plan(&self, v: &Value) -> Value {
        let s = self.load();
        let want = v.get("source").and_then(Value::as_str).map(str::to_owned).unwrap_or_else(|| s.source.clone());
        let id = hex(8);
        let empty = |source: &str, error: &str| json!({ "id": id, "source": source, "mode": s.mode, "items": [], "skipped": [], "error": error });
        let Some(listed) = s.sources.iter().find(|x| self.same(x, &want)).cloned() else { return empty(&want, "unknown") };
        let path = match self.check_source(&listed) {
            Ok(p) => p,
            Err(reason) => return empty(&listed, &reason),
        };
        let locale = (self.cfg.locale)();
        let Ok(outcome) = build_plan(&path, &self.opts(&s, &locale, self.now(), None)) else { return empty(&listed, "unreadable") };
        let mut moves = Vec::new();
        let items: Vec<Value> = outcome
            .moves
            .into_iter()
            .enumerate()
            .map(|(i, m)| {
                let mut item = json!({ "id": i.to_string(), "name": m.name, "folder": m.folder, "target": m.target, "size": m.size, "mtime": m.mtime, "kind": m.kind });
                if let Some(r) = m.rule {
                    item["rule"] = json!(r);
                }
                moves.push((i.to_string(), m));
                item
            })
            .collect();
        let plan = json!({ "id": id, "source": path, "mode": s.mode, "items": items, "skipped": skips(&outcome.skipped) });
        let mut plans = lock(&self.plans);
        let now = self.now();
        plans.retain(|e| now - e.at <= PLAN_TTL);
        plans.push(PlanEntry { id: id.clone(), source: path, mode: s.mode.clone(), moves, at: now });
        while plans.len() > MAX_PLANS {
            plans.remove(0);
        }
        plan
    }

    pub fn run(&self, v: &Value) -> Value {
        let fail = |error: &str| json!({ "run": null, "moved": 0, "bytes": 0, "failed": [], "error": error });
        let Some(plan_id) = v.get("plan").and_then(Value::as_str) else { return fail("unknown") };
        let entry = {
            let mut plans = lock(&self.plans);
            match plans.iter().position(|e| e.id == plan_id) {
                Some(i) => plans.remove(i),
                None => return fail("expired"),
            }
        };
        let exclude: HashSet<String> = v.get("exclude").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
        let moves: Vec<PlannedMove> = entry.moves.into_iter().filter(|(id, _)| !exclude.contains(id)).map(|(_, m)| m).collect();
        if moves.is_empty() {
            return fail("empty");
        }
        let _serial = lock(&self.serial);
        match self.check_source(&entry.source) {
            Ok(c) if self.same(&c, &entry.source) => {
                let r = self.execute(&c, &moves, &entry.mode, false);
                json!({ "run": r.run, "moved": r.moved, "bytes": r.bytes, "failed": skips(&r.failed) })
            }
            Ok(_) => fail("changed"),
            Err(reason) => fail(&reason),
        }
    }

    pub(super) fn dir_ok(&self, source: &str, dir: &str) -> &'static str {
        match std::fs::symlink_metadata(dir) {
            Err(e) if ofs::code_of(&e) == "ENOENT" => return "missing",
            Err(_) => return "blocked",
            Ok(m) if m.file_type().is_symlink() || !m.is_dir() => return "blocked",
            Ok(_) => {}
        }
        let plat = self.plat();
        match guard::canonical_of(dir, plat, &RealIo) {
            Some(c) if !c.link && !c.missing && self.same(&guard::parent(&c.path, plat), source) && !self.in_tree(&c.path) => "ok",
            _ => "blocked",
        }
    }

    pub(super) fn source_allows(&self, source: &str, from: &str) -> bool {
        self.resolve(from, source).is_ok_and(|c| !c.link && !c.missing && self.same(&guard::parent(&c.path, self.plat()), source))
    }
}
