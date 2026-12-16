use super::*;

impl<D: Deps> Service<D> {
    pub(super) fn command_of(item: &Item) -> Option<(&'static str, Vec<String>)> {
        if item.action != Some("command") {
            return None;
        }
        let kind = item.kind.as_deref().unwrap_or("");
        if item.category == "docker" {
            return dev::docker_prune(kind).map(|a| ("docker", a.iter().map(|s| s.to_string()).collect()));
        }
        if item.category == "ios" && kind == "simUnavailable" {
            return Some(("xcrun", ["simctl", "delete", "unavailable"].iter().map(|s| s.to_string()).collect()));
        }
        None
    }

    pub fn run_command(&self, p: &str) -> Value {
        if self.deleting.load(Ordering::SeqCst) || self.scanning() {
            return json!({ "done": false, "freed": 0, "error": "busy" });
        }
        let item = self.known(p);
        let cmd = item.as_ref().and_then(Self::command_of);
        let (Some(item), Some((tool, args))) = (item, cmd) else { return json!({ "done": false, "freed": 0, "error": "invalid" }) };
        let available = if tool == "docker" { self.docker.is_some() } else { self.sdk.as_ref().is_some_and(|s| s.simctl.is_some()) };
        if !available {
            return json!({ "done": false, "freed": 0, "error": "invalid" });
        }
        if self.deleting.swap(true, Ordering::SeqCst) {
            return json!({ "done": false, "freed": 0, "error": "busy" });
        }
        let out = self.run_command_inner(&item, tool, &args);
        self.deleting.store(false, Ordering::SeqCst);
        out
    }

    pub(super) fn run_command_inner(&self, item: &Item, tool: &str, args: &[String]) -> Value {
        let ask = CommandAsk { kind: item.kind.clone().unwrap_or_default(), bytes: item.size, count: item.files.unwrap_or(0), command: format!("{tool} {}", args.join(" ")), warn: item.warn };
        if !self.deps.ask_command(&ask) {
            return json!({ "done": false, "freed": 0, "cancelled": true });
        }
        let ok = if tool == "docker" {
            let Some(d) = &self.docker else { return json!({ "done": false, "freed": 0, "error": "invalid" }) };
            let r = (d.run)(args, PRUNE_TIMEOUT);
            if !r.ok {
                return json!({ "done": false, "freed": 0, "error": r.code.unwrap_or_else(|| "failed".into()) });
            }
            true
        } else {
            let Some(sim) = self.sdk.as_ref().and_then(|s| s.simctl.as_ref()) else { return json!({ "done": false, "freed": 0, "error": "invalid" }) };
            sim(args).is_some()
        };
        if !ok {
            return json!({ "done": false, "freed": 0, "error": "failed" });
        }
        let mut freed = item.size;
        let k = self.key(&item.path);
        if tool == "docker" {
            if let Some(after) = self.docker.as_ref().and_then(dev::docker_rows).and_then(|rows| rows.into_iter().find(|r| Some(r.kind) == item.kind.as_deref())) {
                freed = item.size.saturating_sub(after.reclaimable);
                let mut next = item.clone();
                next.size = after.reclaimable;
                next.files = Some(after.total.saturating_sub(after.active));
                next.detail = Some(format!("{}/{}", after.total, after.active));
                lock(&self.last).insert(k, next);
            }
        } else {
            let mut next = item.clone();
            next.size = 0;
            next.files = Some(0);
            lock(&self.last).insert(k, next);
        }
        self.deps.record(json!({ "at": self.deps.now(), "action": "delete", "count": item.files.unwrap_or(1), "freed": freed, "paths": [item.path], "failed": 0 }));
        json!({ "done": true, "freed": freed })
    }

    pub fn empty_bin(&self) -> Value {
        let Some(s) = &self.system else { return json!({ "done": false, "freed": 0, "error": "busy" }) };
        if self.deleting.load(Ordering::SeqCst) || self.scanning() {
            return json!({ "done": false, "freed": 0, "error": "busy" });
        }
        let item = lock(&self.last).values().find(|i| i.action == Some("bin")).cloned();
        let Some(item) = item else { return json!({ "done": false, "freed": 0, "error": "invalid" }) };
        if self.deleting.swap(true, Ordering::SeqCst) {
            return json!({ "done": false, "freed": 0, "error": "busy" });
        }
        let out = (|| {
            let info = s.io.bin_size();
            let bytes = info.map_or(item.size, |i| i.0);
            let count = info.map_or(item.files.unwrap_or(0), |i| i.1);
            if !self.deps.ask_bin(bytes, count) {
                return json!({ "done": false, "freed": 0, "cancelled": true });
            }
            if let Err(e) = s.io.bin_empty() {
                return json!({ "done": false, "freed": 0, "error": reason_of(&e) });
            }
            let mut next = item.clone();
            next.size = 0;
            next.files = Some(0);
            lock(&self.last).insert(self.key(&item.path), next);
            self.deps.record(json!({ "at": self.deps.now(), "action": "delete", "count": count, "freed": bytes, "paths": [item.path], "failed": 0 }));
            json!({ "done": true, "freed": bytes })
        })();
        self.deleting.store(false, Ordering::SeqCst);
        out
    }

    pub fn handle(&self, channel: &str, a: &Value) -> Value {
        let nothing = json!({ "done": [], "failed": [], "freed": 0, "permanent": false, "cancelled": true });
        match channel {
            "ccm:diskclean-categories" => self.categories(),
            "ccm:diskclean-scan" => match parse_scan(a) {
                Some(req) => self.scan(&req),
                None => json!({ "items": [] }),
            },
            "ccm:diskclean-cancel" => json!(self.cancel()),
            "ccm:diskclean-delete" => match parse_delete(a) {
                Some(req) => self.remove(&req),
                None => nothing,
            },
            "ccm:diskclean-empty-bin" => self.empty_bin(),
            "ccm:diskclean-command" => match parse_command(a) {
                Some(p) => self.run_command(&p),
                None => json!({ "done": false, "freed": 0, "error": "invalid" }),
            },
            _ => Value::Null,
        }
    }
}

pub struct DeleteHooks<'a> {
    pub plat: Plat,
    pub ctx: GuardContext,
    pub first_count: usize,
    pub size_of: &'a dyn Fn(&str) -> Option<u64>,
    pub confirm: &'a dyn Fn(&Ask) -> bool,
    pub confirm_perm: &'a dyn Fn(&Ask) -> bool,
    pub trash: &'a dyn Fn(&str) -> Result<(), String>,
    pub remove: &'a dyn Fn(&str) -> Result<(), String>,
    pub measure: &'a dyn Fn(&str) -> Option<u64>,
    pub forget: &'a dyn Fn(&[String]),
    pub record: &'a dyn Fn(Value),
    pub now: f64,
}

pub fn run_delete(paths: &[String], permanent: bool, h: &DeleteHooks) -> Value {
    let plat = h.plat;
    let key = |p: &str| guard::normalize(p, plat).to_lowercase();
    let mut failed: Vec<Value> = Vec::new();
    let mut allowed: Vec<String> = Vec::new();
    let mut canon: Vec<(String, guard::Canonical)> = Vec::new();
    for p in paths {
        match guard::resolve_deletable(p, &h.ctx, plat, &RealIo) {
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
    let sizes: Vec<Option<u64>> = targets.iter().map(|p| (h.size_of)(p)).collect();
    let first: Vec<String> = targets.iter().take(h.first_count).cloned().collect();
    let ask = Ask { count: targets.len(), bytes: sizes.iter().map(|s| s.unwrap_or(0)).sum(), first: &first, permanent };
    if !(h.confirm)(&ask) || (permanent && !(h.confirm_perm)(&ask)) {
        return json!({ "done": [], "failed": failed, "freed": 0, "permanent": permanent, "cancelled": true });
    }
    let mut done: Vec<Value> = Vec::new();
    let mut freed = 0u64;
    let mut gone: Vec<String> = Vec::new();
    let mut partial: Vec<String> = Vec::new();
    for (i, p) in targets.iter().enumerate() {
        let before = canon.iter().find(|(k, _)| *k == key(p)).map(|(_, c)| c.clone());
        let target = match (before, guard::resolve_deletable(p, &h.ctx, plat, &RealIo)) {
            (_, Err(reason)) => {
                failed.push(json!({ "path": p, "reason": reason }));
                continue;
            }
            (Some(b), Ok(a)) if guard::same_canonical(&b, &a, plat) => a.path,
            _ => {
                failed.push(json!({ "path": p, "reason": "changed" }));
                continue;
            }
        };
        let size = sizes[i].unwrap_or(0);
        match if permanent { (h.remove)(&target) } else { (h.trash)(&target) } {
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
                    if let Some(rest) = (h.measure)(&target) {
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
        (h.forget)(&gone);
    }
    if !done.is_empty() || !failed.is_empty() {
        let mut list: Vec<Value> = done.iter().map(|d| d["path"].clone()).collect();
        list.extend(partial.iter().map(|p| json!(p)));
        (h.record)(json!({ "at": h.now, "action": if permanent { "delete" } else { "trash" }, "count": done.len(), "freed": freed, "paths": list, "failed": failed.len() }));
    }
    json!({ "done": done, "failed": failed, "freed": freed, "permanent": permanent })
}
