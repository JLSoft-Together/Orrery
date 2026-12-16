use super::*;

impl<D: Deps> Service<D> {
    pub fn known(&self, p: &str) -> Option<Item> {
        lock(&self.last).get(&self.key(p)).cloned()
    }

    pub(super) fn members_of(&self, p: &str) -> Vec<Member> {
        lock(&self.members).get(&self.key(p)).cloned().unwrap_or_default()
    }

    pub(super) fn live_lock(&self, item: &Item) -> Option<&'static str> {
        if item.category == "avd" {
            if let Some(sdk) = &self.sdk {
                return dev::avd_busy(item, sdk).then_some("app");
            }
        }
        let s = self.system.as_ref()?;
        if item.category == "browser" {
            let running = sys::running_browsers(s);
            let spot = sys::browser_spots(&s.roots).into_iter().find(|b| Some(b.id) == item.kind.as_deref())?;
            return running.contains(spot.id).then_some("browser");
        }
        if item.category == "appcache" {
            let name = guard::base_name(&item.path, self.plat());
            return sys::app_cache_lock(&name, &sys::running_apps(s)).then_some("app");
        }
        None
    }

    pub(super) fn system_safe(&self, p: &str) -> bool {
        match &self.system {
            None => true,
            Some(s) => !sys::is_forbidden(p, &s.roots, &self.deps.keep()),
        }
    }

    pub(super) fn real_parent(&self, p: &str) -> Option<String> {
        let up = guard::parent(&guard::normalize(p, self.plat()), self.plat());
        let real = std::fs::canonicalize(&up).ok()?;
        let s = guard::plain_canonical(&real.to_string_lossy(), self.plat())?;
        Some(self.key(&s))
    }

    pub(super) fn kind_ok(m: &std::fs::Metadata, want_file: bool) -> bool {
        !is_link(m) && if want_file { m.is_file() } else { m.is_dir() }
    }

    pub fn remove(&self, req: &DeleteReq) -> Value {
        let permanent = req.permanent;
        if self.deleting.swap(true, Ordering::SeqCst) {
            let failed: Vec<Value> = req.paths.iter().map(|p| json!({ "path": p, "reason": "busy" })).collect();
            return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent });
        }
        if self.scanning() {
            self.deleting.store(false, Ordering::SeqCst);
            let failed: Vec<Value> = req.paths.iter().map(|p| json!({ "path": p, "reason": "busy" })).collect();
            return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent });
        }
        let out = self.remove_inner(req);
        self.deleting.store(false, Ordering::SeqCst);
        out
    }

    pub(super) fn remove_inner(&self, req: &DeleteReq) -> Value {
        let plat = self.plat();
        let permanent = req.permanent;
        let mut failed: Vec<Value> = Vec::new();
        let mut targets: Vec<Target> = Vec::new();
        let running = self.deps.running();
        let self_dirs = self.deps.self_dirs();
        let open = self.open_list(&req.open);
        for p in &req.paths {
            let item = match self.known(p) {
                Some(it) if !matches!(it.action, Some("bin" | "command")) && (!req.one_tap || ONE_TAP.contains(&it.category.as_str())) => it,
                _ => {
                    failed.push(json!({ "path": p, "reason": "invalid" }));
                    continue;
                }
            };
            if let Some(l) = item.locked {
                failed.push(json!({ "path": item.path, "reason": format!("locked:{l}") }));
                continue;
            }
            let Some(st) = lstat(&item.path) else {
                failed.push(json!({ "path": item.path, "reason": "ENOENT" }));
                continue;
            };
            if !Self::kind_ok(&st, item.file) {
                failed.push(json!({ "path": item.path, "reason": "changed" }));
                continue;
            }
            let files = item.action == Some("files");
            let live = (if files { None } else { lock_of(&item.path, item.project.as_deref(), &open, &running, &self_dirs, plat) }).or_else(|| self.live_lock(&item));
            if let Some(l) = live {
                failed.push(json!({ "path": item.path, "reason": format!("locked:{l}") }));
                continue;
            }
            if item.group == "system" && !files && !self.system_safe(&item.path) {
                failed.push(json!({ "path": item.path, "reason": "protected" }));
                continue;
            }
            if files {
                let mut skipped = 0;
                for m in self.members_of(&item.path) {
                    let ok = lstat(&m.path).is_some_and(|ms| Self::kind_ok(&ms, m.file) && mtime_ms(&ms) <= m.mtime + 2000.0)
                        && guard::is_under(&m.path, &item.path, plat)
                        && self.system_safe(&m.path)
                        && lock_of(&m.path, None, &open, &running, &self_dirs, plat).is_none()
                        && !(m.file && self.system.as_ref().is_some_and(|s| s.io.busy(&m.path)));
                    if ok {
                        targets.push(Target { path: m.path.clone(), item: item.clone(), member: Some(m) });
                    } else {
                        skipped += 1;
                    }
                }
                if skipped > 0 {
                    failed.push(json!({ "path": item.path, "reason": format!("skipped:{skipped}") }));
                }
                continue;
            }
            targets.push(Target { path: item.path.clone(), item, member: None });
        }
        if targets.is_empty() {
            let mut out = json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent });
            if failed.is_empty() {
                out["cancelled"] = json!(true);
            }
            return out;
        }
        let mut parents: HashMap<String, Option<String>> = HashMap::new();
        for t in &targets {
            parents.insert(self.key(&t.path), self.real_parent(&t.path));
        }
        let mut by_key: HashMap<String, usize> = targets.iter().enumerate().map(|(i, t)| (self.key(&t.path), i)).collect();
        for (i, t) in targets.iter().enumerate() {
            let Some(c) = guard::canonical_of(&t.path, plat, &RealIo) else { continue };
            if self.key(&c.path) == self.key(&t.path) {
                continue;
            }
            by_key.insert(self.key(&c.path), i);
            let up = parents.get(&self.key(&t.path)).cloned().flatten();
            parents.insert(self.key(&c.path), up);
        }
        let fresh: RefCell<(Vec<String>, Vec<Holder>, Vec<String>)> = RefCell::new((open, running, self_dirs));
        let refresh = || {
            *fresh.borrow_mut() = (self.open_list(&req.open), self.deps.running(), self.deps.self_dirs());
        };
        let precheck = |p: &str| -> Result<(), String> {
            let i = *by_key.get(&self.key(p)).ok_or("invalid")?;
            let t = &targets[i];
            let st = lstat(p).ok_or("ENOENT")?;
            let want_file = t.member.as_ref().map_or(t.item.file, |m| m.file);
            if !Self::kind_ok(&st, want_file) {
                return Err("changed".into());
            }
            let before = parents.get(&self.key(p)).cloned().flatten();
            if before.is_none() || self.real_parent(p) != before {
                return Err("changed".into());
            }
            let f = fresh.borrow();
            let l = if t.member.is_some() { lock_of(p, None, &f.0, &f.1, &f.2, plat) } else { lock_of(&t.item.path, t.item.project.as_deref(), &f.0, &f.1, &f.2, plat) };
            match l {
                Some(l) => Err(format!("locked:{l}")),
                None => Ok(()),
            }
        };
        let size_of = |p: &str| -> Option<u64> {
            let i = by_key.get(&self.key(p))?;
            let t = &targets[*i];
            Some(t.member.as_ref().map_or(t.item.size, |m| m.size))
        };
        let forget = |gone: &[String]| {
            let mut items = Vec::new();
            for g in gone {
                let Some(i) = by_key.get(&self.key(g)) else { continue };
                let t = &targets[*i];
                if t.member.is_some() {
                    let k = self.key(&t.item.path);
                    let mut members = lock(&self.members);
                    let rest: Vec<Member> = members.get(&k).cloned().unwrap_or_default().into_iter().filter(|m| self.key(&m.path) != self.key(g)).collect();
                    if rest.is_empty() {
                        members.remove(&k);
                        lock(&self.last).remove(&k);
                    } else {
                        members.insert(k, rest);
                    }
                } else {
                    lock(&self.last).remove(&self.key(g));
                    items.push(g.clone());
                }
            }
            if !items.is_empty() {
                self.deps.forget(&items);
            }
        };
        let gctx = |paths: &[String]| GuardContext { home: self.deps.home(), keep: self.deps.keep(), roots: paths.to_vec(), volumes: Vec::new() };
        let trash = |p: &str| precheck(p).and_then(|_| self.deps.trash(p));
        let hard = |p: &str| precheck(p).and_then(|_| self.deps.remove(p));
        let run = |paths: Vec<String>, perm: bool, confirm: &dyn Fn(&Ask) -> bool, confirm_perm: &dyn Fn(&Ask) -> bool| {
            run_delete(
                &paths,
                perm,
                &DeleteHooks { plat, ctx: gctx(&paths), first_count: 3, size_of: &size_of, confirm, confirm_perm, trash: &trash, remove: &hard, measure: &|p| self.deps.measure(p), forget: &forget, record: &|e| self.deps.record(e), now: self.deps.now() },
            )
        };
        let results: Vec<Value> = if req.one_tap {
            let (perm, soft): (Vec<&Target>, Vec<&Target>) = targets.iter().partition(|t| PERMANENT_OK.contains(&t.item.category.as_str()));
            let sizes = |list: &[&Target]| list.iter().map(|t| t.member.as_ref().map_or(t.item.size, |m| m.size)).sum::<u64>();
            let ask = OneTapAsk { bytes: sizes(&perm) + sizes(&soft), perm_bytes: sizes(&perm), perm_count: perm.len(), trash_bytes: sizes(&soft), trash_count: soft.len() };
            let choice = self.deps.ask_one_tap(&ask);
            if matches!(choice, OneTap::Cancel) {
                return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent, "cancelled": true });
            }
            refresh();
            let yes = |_: &Ask| true;
            let (hard_list, rest): (Vec<String>, Vec<String>) = match choice {
                OneTap::Clean => (perm.iter().map(|t| t.path.clone()).collect(), soft.iter().map(|t| t.path.clone()).collect()),
                _ => (Vec::new(), targets.iter().map(|t| t.path.clone()).collect()),
            };
            let mut r = Vec::new();
            if !hard_list.is_empty() {
                r.push(run(hard_list, true, &yes, &yes));
            }
            if !rest.is_empty() {
                r.push(run(rest, false, &yes, &yes));
            }
            r
        } else {
            let all: Vec<String> = targets.iter().map(|t| t.path.clone()).collect();
            let first = |a: &Ask| {
                let ok = self.deps.confirm(a, false);
                if ok {
                    refresh();
                }
                ok
            };
            let second = |a: &Ask| {
                let ok = self.deps.confirm(a, true);
                if ok {
                    refresh();
                }
                ok
            };
            vec![run(all, permanent, &first, &second)]
        };
        self.fold(&results, failed, permanent, &targets, &by_key)
    }

    pub(super) fn fold(&self, results: &[Value], failed: Vec<Value>, permanent: bool, targets: &[Target], by_key: &HashMap<String, usize>) -> Value {
        let mut done: Vec<(String, String, u64)> = Vec::new();
        let mut fails: Vec<(String, String, String, u64)> = Vec::new();
        let mut freed = 0u64;
        let mut cancelled = !results.is_empty();
        let mut any_perm = false;
        for r in results {
            if r["cancelled"] != json!(true) {
                cancelled = false;
            }
            let rdone = r["done"].as_array().cloned().unwrap_or_default();
            if r["permanent"] == json!(true) && !rdone.is_empty() {
                any_perm = true;
            }
            freed += r["freed"].as_u64().unwrap_or(0);
            for d in rdone {
                let p = d["path"].as_str().unwrap_or("").to_owned();
                let t = by_key.get(&self.key(&p)).map(|i| &targets[*i]);
                let owner = match t {
                    Some(t) if t.member.is_some() => t.item.path.clone(),
                    _ => p.clone(),
                };
                let k = self.key(&owner);
                match done.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.2 += d["size"].as_u64().unwrap_or(0),
                    None => done.push((k, owner, d["size"].as_u64().unwrap_or(0))),
                }
            }
            for f in r["failed"].as_array().cloned().unwrap_or_default() {
                let p = f["path"].as_str().unwrap_or("").to_owned();
                let reason = f["reason"].as_str().unwrap_or("failed").to_owned();
                let t = by_key.get(&self.key(&p)).map(|i| &targets[*i]);
                match t {
                    Some(t) if t.member.is_some() => {
                        let k = self.key(&t.item.path);
                        match fails.iter_mut().find(|e| e.0 == k) {
                            Some(e) => e.3 += 1,
                            None => fails.push((k, t.item.path.clone(), reason, 1)),
                        }
                    }
                    _ => {
                        let k = self.key(&p);
                        fails.retain(|e| e.0 != k);
                        fails.push((k, p, reason, 0));
                    }
                }
            }
        }
        let mut all_failed = failed;
        all_failed.extend(fails.into_iter().map(|(_, p, reason, n)| json!({ "path": p, "reason": if n > 0 { format!("some:{n}:{reason}") } else { reason } })));
        let done_v: Vec<Value> = done.into_iter().map(|(_, p, s)| json!({ "path": p, "size": s })).collect();
        let empty = done_v.is_empty();
        let mut out = json!({ "done": done_v, "failed": all_failed, "freed": freed, "permanent": permanent || any_perm });
        if cancelled && empty {
            out["cancelled"] = json!(true);
        }
        out
    }
}
