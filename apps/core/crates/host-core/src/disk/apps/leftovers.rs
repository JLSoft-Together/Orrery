use super::*;

impl DiskApps {
    pub fn scan_leftovers(&self, id: &Value) -> Value {
        let Some(id) = id.as_str() else { return Value::Null };
        let (app, installed, others) = {
            let st = lock(&self.store);
            let installed = st.apps.iter().any(|a| a.id == id);
            let Some(app) = st.apps.iter().find(|a| a.id == id).or_else(|| st.seen.iter().find(|a| a.id == id)).cloned() else { return Value::Null };
            let others: Vec<LeftApp> = st.apps.iter().filter(|a| a.id != id).map(|a| LeftApp { name: a.name.clone(), publisher: a.publisher.clone(), bundle_id: a.bundle_id.clone(), location: a.location.clone() }).collect();
            (app, installed, others)
        };
        if app.blocked.is_some() {
            return Value::Null;
        }
        let me = LeftApp { name: app.name.clone(), publisher: app.publisher.clone(), bundle_id: app.bundle_id.clone(), location: app.location.clone() };
        let q = Query { app: &me, installed, others: &others };
        let mut hits = left::find_leftovers(&q, &self.roots, self.plat, &left::read_entries, &|p| std::fs::symlink_metadata(p).is_ok());
        for h in &mut hits {
            h.size = if h.file { std::fs::symlink_metadata(&h.path).ok().map(|m| m.len() as f64) } else { left::dir_size(Path::new(&h.path), Instant::now() + Duration::from_secs(30)).map(|n| n as f64) };
        }
        hits.sort_by(|a, b| match (a.exact, b.exact) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => b.size.unwrap_or(0.0).total_cmp(&a.size.unwrap_or(0.0)),
        });
        let items: Vec<Value> = hits.iter().map(Hit::to_json).collect();
        lock(&self.store).leftovers.insert(id.to_owned(), hits);
        json!({ "id": id, "installed": installed, "items": items })
    }

    pub(super) fn in_tree(&self, p: &str, tree: &[String]) -> bool {
        let n = guard::normalize(p, self.plat);
        tree.iter().filter(|d| !d.is_empty()).any(|d| guard::is_under(&n, d, self.plat) || guard::is_under(d, &n, self.plat))
    }

    pub(super) fn resolve(&self, p: &str, ctx: &GuardContext, tree: &[String]) -> Result<guard::Canonical, String> {
        if self.in_tree(p, tree) {
            return Err("protected".into());
        }
        let c = guard::resolve_deletable(p, ctx, self.plat, &RealIo).map_err(str::to_owned)?;
        if self.in_tree(&c.path, tree) {
            return Err("protected".into());
        }
        Ok(c)
    }

    pub(super) fn confirm_delete(&self, ask: &Ask, second: bool) -> bool {
        if self.auto_confirm {
            return true;
        }
        let b = delete_box(ask, second, &self.locale(), cfg!(target_os = "macos"));
        self.ask_ok(&b.message, &b.detail, &b.ok, &b.cancel)
    }

    pub fn delete_leftovers(&self, req: &Value) -> Value {
        let permanent = req.get("permanent") == Some(&Value::Bool(true));
        let id = req.get("id").and_then(Value::as_str);
        let paths = req.get("paths").and_then(Value::as_array);
        let (Some(id), Some(paths)) = (id, paths) else { return delete_fail(permanent, "invalid") };
        if paths.is_empty() || paths.len() > MAX_LEFTOVER_DELETE {
            return delete_fail(permanent, "invalid");
        }
        let Some(list) = lock(&self.store).leftovers.get(id).cloned() else { return delete_fail(permanent, "expired") };
        let mut picked: Vec<Hit> = Vec::new();
        for p in paths {
            let Some(hit) = p.as_str().and_then(|p| list.iter().find(|l| l.path.to_lowercase() == p.to_lowercase())) else { return delete_fail(permanent, "unknown") };
            picked.push(hit.clone());
        }
        if self.busy.swap(true, Ordering::SeqCst) {
            return delete_fail(permanent, "busy");
        }
        let result = self.run_delete(&picked, permanent);
        self.busy.store(false, Ordering::SeqCst);
        let gone: Vec<String> = result["done"].as_array().map(|a| a.iter().filter_map(|d| d["path"].as_str()).map(str::to_lowercase).collect()).unwrap_or_default();
        if let Some(l) = lock(&self.store).leftovers.get_mut(id) {
            l.retain(|h| !gone.contains(&h.path.to_lowercase()));
        }
        result
    }

    pub(super) fn run_delete(&self, picked: &[Hit], permanent: bool) -> Value {
        let plat = self.plat;
        let paths: Vec<String> = picked.iter().map(|h| h.path.clone()).collect();
        let core = self.core();
        let home = core.as_deref().map(crate::disk::map::home_of).unwrap_or_default();
        let keep = core.as_deref().map(crate::disk::map::keep_of).unwrap_or_default();
        let ctx = GuardContext { home, keep, roots: paths.clone(), volumes: Vec::new() };
        let tree = core.as_deref().map(crate::disk::map::app_dirs).unwrap_or_default();
        let mut failed: Vec<Value> = Vec::new();
        let mut done: Vec<Value> = Vec::new();
        let mut freed: f64 = 0.0;
        let mut allowed: Vec<String> = Vec::new();
        let mut canon: Vec<(String, guard::Canonical)> = Vec::new();
        let key = |p: &str| guard::normalize(p, plat).to_lowercase();
        for p in &paths {
            match self.resolve(p, &ctx, &tree) {
                Err(reason) => failed.push(json!({ "path": p, "reason": reason })),
                Ok(c) => {
                    allowed.push(p.clone());
                    canon.push((key(p), c));
                }
            }
        }
        let targets = guard::top_level(&allowed, plat);
        if targets.is_empty() {
            return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent });
        }
        let size_of = |p: &str| picked.iter().find(|h| h.path.to_lowercase() == p.to_lowercase()).and_then(|h| h.size);
        let sizes: Vec<Option<f64>> = targets.iter().map(|p| size_of(p)).collect();
        let first: Vec<String> = targets.iter().take(3).cloned().collect();
        let ask = Ask { count: targets.len(), bytes: sizes.iter().map(|s| s.unwrap_or(0.0) as u64).sum(), first: &first, permanent };
        if !self.confirm_delete(&ask, false) || (permanent && !self.confirm_delete(&ask, true)) {
            return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent, "cancelled": true });
        }
        let mut partial: Vec<String> = Vec::new();
        for (i, p) in targets.iter().enumerate() {
            let before = canon.iter().find(|(k, _)| *k == key(p)).map(|(_, c)| c.clone());
            let target = match (before, self.resolve(p, &ctx, &tree)) {
                (Some(b), Ok(a)) if guard::same_canonical(&b, &a, plat) => a.path,
                (_, Err(reason)) => {
                    failed.push(json!({ "path": p, "reason": reason }));
                    continue;
                }
                _ => {
                    failed.push(json!({ "path": p, "reason": "changed" }));
                    continue;
                }
            };
            let size = sizes[i].unwrap_or(0.0);
            let r = if permanent { crate::disk::map::remove_path(&target) } else { crate::disk::map::trash_path(&target) };
            match r {
                Ok(()) => {
                    done.push(json!({ "path": p, "size": size }));
                    freed += size;
                }
                Err(reason) => {
                    if permanent && reason != "ENOENT" && reason != "EACCES" && reason != "EPERM" {
                        if let Some(rest) = crate::disk::map::measure_rest(&target) {
                            if size > rest as f64 {
                                freed += size - rest as f64;
                                partial.push(p.clone());
                            }
                        }
                    }
                    failed.push(json!({ "path": p, "reason": reason }));
                }
            }
        }
        if !done.is_empty() || !failed.is_empty() {
            let mut list: Vec<Value> = done.iter().map(|d| d["path"].clone()).collect();
            list.extend(partial.iter().map(|p| json!(p)));
            let entry = json!({ "at": crate::disk::map::now_ms(), "action": if permanent { "delete" } else { "trash" }, "count": done.len(), "freed": freed, "paths": list, "failed": failed.len() });
            match self.core().and_then(|c| c.disk_map()) {
                Some(m) => m.history.append(&entry),
                None => crate::disk::map::History::new(&self.data_dir.join("disk")).append(&entry),
            }
        }
        json!({ "done": done, "failed": failed, "freed": freed, "permanent": permanent })
    }

    pub(super) fn open_settings(&self) -> bool {
        if self.plat != Plat::Win {
            return false;
        }
        self.core().is_some_and(|c| c.ui().open_url("ms-settings:appsfeatures"))
    }
}
