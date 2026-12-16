use super::*;

impl DiskApps {
    pub(super) fn core(&self) -> Option<Arc<HostCore>> {
        self.core.upgrade()
    }

    pub(super) fn locale(&self) -> String {
        self.core().map(|c| c.locale()).unwrap_or_default()
    }

    pub(super) fn ask_ok(&self, title: &str, detail: &str, ok: &str, cancel: &str) -> bool {
        self.core().is_some_and(|c| c.ask_ok(title, detail, ok, cancel))
    }

    pub(super) fn supported(&self) -> bool {
        matches!(self.plat, Plat::Win | Plat::Mac)
    }

    pub(super) fn index_sizes(&self, paths: &[String]) -> Option<HashMap<String, Option<f64>>> {
        let m = self.core()?.disk_map()?;
        if !m.host.running() && !self.data_dir.join("disk").join("index.bin").exists() {
            return None;
        }
        m.status().ok()?;
        let take: Vec<&String> = paths.iter().take(MAX_INDEX_PATHS).collect();
        let v = m.host.call("disk.sizes", json!({ "paths": take })).ok()?;
        let sizes = crate::disk::map::to_sizes(&v)?;
        Some(sizes["sizes"].as_object()?.iter().map(|(k, n)| (k.clone(), n.as_f64())).collect())
    }

    pub(super) fn read_raw(&self) -> Option<Vec<App>> {
        match self.plat {
            Plat::Win => {
                let texts = match &self.reg_fixture {
                    Some(dir) => reg::read_fixture_text(dir),
                    None => reg::read_registry_text(&self.env),
                };
                reg::read_windows_apps(texts, &self.env)
            }
            Plat::Mac => Some(left::read_mac_apps(&self.mac_roots, self.self_bundle.as_deref(), &|p| self.index_sizes(p))),
            Plat::Linux => None,
        }
    }

    pub(super) fn with_index_sizes(&self, apps: Vec<App>) -> Vec<App> {
        if self.plat != Plat::Win {
            return apps;
        }
        let mut locs: Vec<String> = Vec::new();
        for a in &apps {
            if let Some(l) = &a.location {
                if !locs.contains(l) {
                    locs.push(l.clone());
                }
            }
        }
        if locs.is_empty() {
            return apps;
        }
        let Some(sizes) = self.index_sizes(&locs) else { return apps };
        apps.into_iter()
            .map(|mut a| {
                if let Some(s) = a.location.as_ref().and_then(|l| sizes.get(l).copied().flatten()).filter(|s| *s > 0.0) {
                    a.size = Some(s);
                    a.size_from = Some("index");
                }
                a
            })
            .collect()
    }

    pub(super) fn removed(st: &mut Store) -> Vec<App> {
        let out: Vec<App> = st.seen.iter().filter(|a| !st.apps.iter().any(|x| x.id == a.id)).cloned().collect();
        let excess = out.len().saturating_sub(REMOVED_MAX);
        for a in &out[..excess] {
            st.seen.retain(|s| s.id != a.id);
        }
        out[excess..].iter().rev().cloned().collect()
    }

    pub fn list(&self) -> Value {
        let _one = lock(&self.listing);
        let t0 = Instant::now();
        let raw = if self.supported() { self.read_raw() } else { None };
        let Some(raw) = raw else {
            let mut st = lock(&self.store);
            let removed = Self::removed(&mut st);
            return json!({ "apps": json_list(&st.apps), "ms": t0.elapsed().as_millis() as u64, "ok": false, "storeApps": "none", "removed": json_list(&removed) });
        };
        let apps = self.with_index_sizes(raw);
        let mut st = lock(&self.store);
        st.apps = apps.clone();
        for a in &apps {
            st.seen.retain(|s| s.id != a.id);
            st.seen.push(a.clone());
        }
        let removed = Self::removed(&mut st);
        json!({ "apps": json_list(&apps), "ms": t0.elapsed().as_millis() as u64, "ok": true, "storeApps": if self.plat == Plat::Win { "settings" } else { "none" }, "removed": json_list(&removed) })
    }

    pub(super) fn confirm(&self, t: &Text) -> bool {
        self.auto_confirm || self.ask_ok(&t.uninstall_title, &t.uninstall_detail, t.uninstall_confirm, t.cancel)
    }

    pub fn uninstall(&self, id: &Value) -> Value {
        let Some(id) = id.as_str() else { return json!({ "ok": false, "error": "unknown" }) };
        let Some(app) = lock(&self.store).apps.iter().find(|a| a.id == id).cloned() else { return json!({ "ok": false, "error": "unknown" }) };
        if app.blocked.is_some() {
            return json!({ "ok": false, "error": "blocked" });
        }
        if self.busy.swap(true, Ordering::SeqCst) {
            return json!({ "ok": false, "error": "busy" });
        }
        let r = match self.plat {
            Plat::Mac => self.trash_app(&app),
            Plat::Win => self.run_uninstaller(&app),
            Plat::Linux => json!({ "ok": false, "error": "unsupported" }),
        };
        self.busy.store(false, Ordering::SeqCst);
        r
    }

    pub(super) fn run_uninstaller(&self, app: &App) -> Value {
        let fresh = self.read_raw().and_then(|l| l.into_iter().find(|a| a.id == app.id));
        let Some(fresh) = fresh.filter(|f| f.uninstall == app.uninstall) else { return json!({ "ok": false, "error": "changed" }) };
        let exists = |p: &str| std::fs::metadata(p).is_ok_and(|m| m.is_file());
        let plan = match reg::parse_uninstall(fresh.uninstall.as_deref(), &self.env, &exists) {
            Ok(p) => p,
            Err(e) => return json!({ "ok": false, "error": if e == "missing" { "missing" } else { "unparsable" } }),
        };
        let text = uninstall_text(&self.locale(), &app.name, &plan.display);
        if !self.confirm(&text) {
            return json!({ "ok": false, "error": "cancelled" });
        }
        match reg::parse_uninstall(fresh.uninstall.as_deref(), &self.env, &exists) {
            Ok(again) if again.file == plan.file && again.args == plan.args => {}
            _ => return json!({ "ok": false, "error": "changed" }),
        }
        if reg::launch(&plan, &self.env) {
            json!({ "ok": true, "mode": "started" })
        } else {
            json!({ "ok": false, "error": "failed" })
        }
    }

    pub(super) fn check_bundle(&self, p: &str) -> bool {
        let parent = guard::parent(p, Plat::Mac);
        if !p.ends_with(".app") || !self.mac_roots.iter().any(|r| guard::normalize(r, Plat::Mac) == parent) {
            return false;
        }
        std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
    }

    pub(super) fn trash_app(&self, app: &App) -> Value {
        if !self.check_bundle(&app.id) {
            return json!({ "ok": false, "error": "blocked" });
        }
        let text = trash_text(&self.locale(), &app.name, &app.id);
        if !self.confirm(&text) {
            return json!({ "ok": false, "error": "cancelled" });
        }
        if !self.check_bundle(&app.id) {
            return json!({ "ok": false, "error": "changed" });
        }
        match crate::disk::map::trash_path(&app.id) {
            Ok(()) => json!({ "ok": true, "mode": "trashed" }),
            Err(_) => json!({ "ok": false, "error": "failed" }),
        }
    }
}
