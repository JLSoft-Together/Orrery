use super::*;

pub struct DiskMap {
    pub host: DiskHost,
    pub history: History,
    pub(super) data_dir: PathBuf,
    pub(super) picked: Picked,
    pub(super) loaded: Mutex<bool>,
    pub(super) deleting: AtomicBool,
    pub dupes_running: AtomicBool,
    pub snap: DiskSnap,
}

pub(super) fn e2e_auto_confirm() -> bool {
    std::env::var("CCM_E2E_DISKMAP_CONFIRM").is_ok_and(|v| v == "1") && (cfg!(debug_assertions) || crate::config::e2e_isolated())
}

pub(super) fn idle_status() -> Value {
    json!({ "scanning": false, "paused": false, "indexed": false, "roots": [] })
}

pub(super) fn empty_search() -> Value {
    json!({ "total": 0, "ms": 0, "items": [] })
}

pub(super) fn cancelled_delete(permanent: bool) -> Value {
    json!({ "done": [], "failed": [], "freed": 0, "permanent": permanent, "cancelled": true })
}

impl DiskMap {
    pub(super) fn ensure_loaded(&self) -> Result<(), String> {
        let mut loaded = lock(&self.loaded);
        if *loaded {
            return Ok(());
        }
        let st = to_status(&self.host.call("disk.status", json!({}))?);
        if st["indexed"] != json!(true) && st["scanning"] != json!(true) {
            let _ = self.host.call("disk.load", json!({}));
        }
        *loaded = true;
        Ok(())
    }

    pub fn on_exit(&self) {
        *lock(&self.loaded) = false;
    }

    pub fn volumes(&self) -> Value {
        to_volumes(&self.host.call("disk.volumes", json!({})).unwrap_or(json!([])))
    }

    pub fn scheduled_roots(&self, indexed: &[String]) -> Vec<String> {
        restrict(indexed, self.picked.load().as_deref(), Plat::host())
    }

    pub fn status(&self) -> Result<Value, String> {
        self.ensure_loaded()?;
        Ok(to_status(&self.host.call("disk.status", json!({}))?))
    }

    pub fn scan(&self, req: &Value) -> Value {
        let Some(clean) = clean_scan(req) else { return json!({ "started": false }) };
        self.snap.before_scan(self);
        if self.ensure_loaded().is_err() {
            return json!({ "started": false });
        }
        let picked: Vec<String> = clean["roots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        let mut args = clean;
        args["save"] = json!(true);
        match self.host.call("disk.scan", args) {
            Ok(_) => {
                self.picked.save(&picked);
                self.host.mark_scanning(true);
                json!({ "started": true })
            }
            Err(_) => json!({ "started": false }),
        }
    }

    pub(super) fn fast_scan(&self, req: &Value) -> Value {
        let Some(drive) = clean_fast_scan(req) else { return json!({ "started": false, "error": "unsupported" }) };
        self.snap.before_scan(self);
        if self.ensure_loaded().is_err() {
            return json!({ "started": false, "error": "failed" });
        }
        match self.host.call("disk.mft", json!({ "drive": drive, "save": true })) {
            Ok(_) => {
                self.picked.save(&[format!("{}:\\", drive.chars().next().unwrap_or('C').to_ascii_uppercase())]);
                self.host.mark_scanning(true);
                json!({ "started": true })
            }
            Err(e) => json!({ "started": false, "error": if e == "unsupported" || e == "busy" { e.as_str() } else { "failed" } }),
        }
    }

    pub(super) fn dupes(&self, req: &Value, home: &str) -> Value {
        let Some(clean) = clean_dupes(req) else { return json!({ "started": false, "error": "invalid" }) };
        if self.ensure_loaded().is_err() {
            return json!({ "started": false, "error": "failed" });
        }
        let base = json!({ "minSize": clean.get("minSize").cloned().unwrap_or(Value::Null), "excludes": clean.get("excludes").cloned().unwrap_or(json!([])), "level": clean.get("level").cloned().unwrap_or(Value::Null) });
        let attempt = |under: Value| {
            let mut a = base.clone();
            if a["minSize"].is_null() {
                a.as_object_mut().map(|m| m.remove("minSize"));
            }
            if a["level"].is_null() {
                a.as_object_mut().map(|m| m.remove("level"));
            }
            a["under"] = under;
            self.host.call("disk.dupes", a).map(|_| ())
        };
        self.dupes_running.store(true, Ordering::SeqCst);
        self.host.mark_scanning(true);
        let r = match clean.get("under") {
            Some(under) => attempt(under.clone()),
            None => match attempt(json!([home])) {
                Err(e) if e.starts_with("not in index") => {
                    let roots = self.host.call("disk.status", json!({})).map(|s| status_roots(&to_status(&s))).unwrap_or_default();
                    if roots.is_empty() {
                        Err(e)
                    } else {
                        attempt(json!(roots))
                    }
                }
                other => other,
            },
        };
        match r {
            Ok(()) => json!({ "started": true }),
            Err(e) => {
                self.dupes_running.store(false, Ordering::SeqCst);
                if e != "busy" {
                    self.host.mark_scanning(false);
                }
                let error = if e.starts_with("not in index") {
                    "not-indexed"
                } else if e == "busy" {
                    "busy"
                } else {
                    "failed"
                };
                json!({ "started": false, "error": error })
            }
        }
    }

    pub fn control(&self, op: &str) -> bool {
        if !self.host.running() {
            return false;
        }
        self.host.call(&format!("disk.{op}"), json!({})).is_ok_and(|v| v["ok"] == json!(true))
    }

    pub(super) fn children(&self, req: &Value) -> Value {
        let Some(clean) = clean_children(req) else { return Value::Null };
        if self.ensure_loaded().is_err() {
            return Value::Null;
        }
        self.host.call("disk.children", clean).ok().and_then(|v| to_children(&v)).unwrap_or(Value::Null)
    }

    pub(super) fn sizes(&self, req: &Value) -> Value {
        let Some(paths) = clean_sizes(req) else { return Value::Null };
        if !self.host.running() && !self.data_dir.join("disk").join("index.bin").exists() {
            return Value::Null;
        }
        if self.ensure_loaded().is_err() {
            return Value::Null;
        }
        self.host.call("disk.sizes", json!({ "paths": paths })).ok().and_then(|v| to_sizes(&v)).unwrap_or(Value::Null)
    }

    pub(super) fn search(&self, req: &Value) -> Value {
        let Some(q) = clean_search(req) else { return empty_search() };
        if self.ensure_loaded().is_err() {
            return empty_search();
        }
        self.host.call("disk.search", q).map(|v| to_search(&v)).unwrap_or_else(|_| empty_search())
    }

    pub fn size_of(&self, p: &str) -> Option<u64> {
        let v = self.host.call("disk.children", json!({ "path": p, "limit": 0 })).ok()?;
        to_children(&v).and_then(|c| c["size"].as_f64()).map(|f| f as u64)
    }

    pub(super) fn known(&self, p: &str) -> bool {
        self.host.call("disk.children", json!({ "path": p, "limit": 0 })).ok().and_then(|v| to_children(&v)).is_some()
    }

    pub(super) fn remove(&self, core: &HostCore, req: &Value) -> Value {
        let permanent = req.get("permanent") == Some(&Value::Bool(true));
        let paths: Vec<Value> = req.get("paths").and_then(Value::as_array).cloned().unwrap_or_default();
        self.remove_with(core, &paths, permanent, &|ask, second| confirm_delete(core, ask, second), 3)
    }

    pub fn is_deleting(&self) -> bool {
        self.deleting.load(Ordering::SeqCst)
    }

    pub fn remove_with(&self, core: &HostCore, paths: &[Value], permanent: bool, confirm: &dyn Fn(&Ask, bool) -> bool, first_count: usize) -> Value {
        if paths.is_empty() || paths.len() > MAX_DELETE {
            return cancelled_delete(permanent);
        }
        if self.deleting.swap(true, Ordering::SeqCst) {
            let failed: Vec<Value> = paths.iter().map(|p| json!({ "path": p.as_str().unwrap_or(""), "reason": "busy" })).collect();
            return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent });
        }
        let out = if self.ensure_loaded().is_ok() { self.run_delete(core, paths, permanent, confirm, first_count) } else { cancelled_delete(permanent) };
        self.deleting.store(false, Ordering::SeqCst);
        out
    }

    pub(super) fn guard_context(&self, core: &HostCore) -> GuardContext {
        let roots = self.host.call("disk.status", json!({})).map(|s| status_roots(&to_status(&s))).unwrap_or_default();
        let volumes = self.volumes().as_array().map(|a| a.iter().filter_map(|v| v["mount"].as_str()).filter(|m| !m.is_empty()).map(str::to_owned).collect()).unwrap_or_default();
        GuardContext { home: home_of(core), keep: keep_of(core), roots, volumes }
    }

    pub(super) fn run_delete(&self, core: &HostCore, paths: &[Value], permanent: bool, confirm: &dyn Fn(&Ask, bool) -> bool, first_count: usize) -> Value {
        let plat = Plat::host();
        let ctx = self.guard_context(core);
        let io = RealIo;
        let mut failed: Vec<Value> = Vec::new();
        let mut done: Vec<Value> = Vec::new();
        let mut freed: u64 = 0;
        let mut allowed: Vec<String> = Vec::new();
        let mut canon: Vec<(String, guard::Canonical)> = Vec::new();
        let key = |p: &str| guard::normalize(p, plat).to_lowercase();
        for raw in paths {
            let p = raw.as_str().unwrap_or("");
            match guard::resolve_deletable(p, &ctx, plat, &io) {
                Err(reason) => failed.push(json!({ "path": p, "reason": reason })),
                Ok(c) => {
                    if !self.known(p) {
                        failed.push(json!({ "path": p, "reason": "outside" }));
                        continue;
                    }
                    allowed.push(p.to_owned());
                    canon.push((key(p), c));
                }
            }
        }
        let targets = guard::top_level(&allowed, plat);
        if targets.is_empty() {
            return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent });
        }
        let sizes: Vec<Option<u64>> = targets.iter().map(|p| self.size_of(p)).collect();
        let first: Vec<String> = targets.iter().take(first_count).cloned().collect();
        let ask = Ask { count: targets.len(), bytes: sizes.iter().map(|s| s.unwrap_or(0)).sum(), first: &first, permanent };
        if !confirm(&ask, false) || (permanent && !confirm(&ask, true)) {
            return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent, "cancelled": true });
        }
        let mut gone: Vec<String> = Vec::new();
        let mut partial: Vec<String> = Vec::new();
        for (i, p) in targets.iter().enumerate() {
            let before = canon.iter().find(|(k, _)| *k == key(p)).map(|(_, c)| c.clone());
            let again = guard::resolve_deletable(p, &ctx, plat, &io);
            let target = match (&before, &again) {
                (Some(b), Ok(a)) if guard::same_canonical(b, a, plat) => a.path.clone(),
                (_, Err(reason)) => {
                    failed.push(json!({ "path": p, "reason": reason }));
                    continue;
                }
                _ => {
                    failed.push(json!({ "path": p, "reason": "changed" }));
                    continue;
                }
            };
            let size = sizes[i].unwrap_or(0);
            let r = if permanent { remove_path(&target) } else { trash_path(&target) };
            match r {
                Ok(()) => {
                    done.push(json!({ "path": p, "size": size }));
                    freed += size;
                    gone.push(p.clone());
                }
                Err(reason) => {
                    failed.push(json!({ "path": p, "reason": reason }));
                    if reason == "ENOENT" {
                        gone.push(p.clone());
                    } else if permanent && reason != "EACCES" && reason != "EPERM" {
                        gone.push(p.clone());
                        if let Some(rest) = measure_rest(&target) {
                            if size > rest {
                                freed += size - rest;
                                partial.push(p.clone());
                            }
                        }
                    }
                }
            }
        }
        if !gone.is_empty() {
            let _ = self.host.call("disk.forget", json!({ "paths": gone }));
            let host = self.host.clone();
            std::thread::spawn(move || {
                let _ = host.call("disk.save", json!({}));
            });
        }
        if !done.is_empty() || !failed.is_empty() {
            let mut list: Vec<Value> = done.iter().map(|d| d["path"].clone()).collect();
            list.extend(partial.iter().map(|p| json!(p)));
            self.history.append(&json!({ "at": now_ms(), "action": if permanent { "delete" } else { "trash" }, "count": done.len(), "freed": freed, "paths": list, "failed": failed.len() }));
        }
        json!({ "done": done, "failed": failed, "freed": freed, "permanent": permanent })
    }
}
