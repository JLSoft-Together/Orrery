use super::*;

impl<D: Deps> Service<D> {
    pub fn scan(&self, req: &ScanReq) -> Value {
        let Some(abort) = self.begin_scan() else { return json!({ "items": [], "busy": true }) };
        let out = self.scan_inner(req, &abort);
        *lock(&self.abort) = None;
        out
    }

    pub(super) fn scan_inner(&self, req: &ScanReq, abort: &AtomicBool) -> Value {
        let plat = self.plat();
        let items: RefCell<Vec<Item>> = RefCell::new(Vec::new());
        let mut notes = Map::new();
        let mut attached: Vec<(String, Vec<Member>)> = Vec::new();
        let roots = self.clean_roots(&req.roots);
        let running = self.deps.running();
        let self_dirs = self.deps.self_dirs();
        let open = self.open_list(&req.open);
        let keep = self.deps.keep();
        let home = self.deps.home();
        let env = |k: &str| self.deps.env(k);
        let seen: RefCell<std::collections::HashSet<String>> = RefCell::new(Default::default());
        let lock_item = |mut it: Item| -> Item {
            let l = if matches!(it.action, Some("files" | "bin" | "command")) { None } else { lock_of(&it.path, it.project.as_deref(), &open, &running, &self_dirs, plat) };
            if l.is_some() {
                it.locked = l;
            }
            it
        };
        let sizer = |p: &str| -> Option<u64> {
            if let Some(h) = self.deps.index_size(p) {
                return Some(h);
            }
            dir_size(p, abort)
        };
        let keeper = |p: &str| lock_of(p, None, &open, &running, &self_dirs, plat).is_none();
        let tracked = |d: &str, n: &str| self.deps.tracked(d, n);
        let mut cancelled = false;
        for id in &req.ids {
            let Some(provider) = self.providers.iter().find(|p| p.id == id) else { continue };
            if abort.load(Ordering::SeqCst) {
                cancelled = true;
                break;
            }
            let count = std::cell::Cell::new(0u64);
            let bytes = std::cell::Cell::new(0u64);
            self.deps.emit(json!({ "category": id, "state": "start", "count": 0, "bytes": 0 }));
            let emitter = |item: Item| {
                let k = self.key(&item.path);
                if !seen.borrow_mut().insert(k) {
                    return;
                }
                let it = lock_item(item);
                count.set(count.get() + 1);
                bytes.set(bytes.get() + it.size);
                self.deps.emit(json!({ "category": id, "state": "items", "items": [it.clone()], "count": count.get(), "bytes": bytes.get() }));
                items.borrow_mut().push(it);
            };
            let ctx = Ctx {
                roots: roots.clone(),
                home: home.clone(),
                plat,
                env: &env,
                abort,
                keep: keep.clone(),
                now: self.deps.now(),
                system: self.system.as_ref(),
                sdk: self.sdk.as_ref(),
                docker: self.docker.as_ref(),
                note: RefCell::new(None),
                attached: RefCell::new(Vec::new()),
                junk: OnceCell::new(),
                sizer: &sizer,
                emitter: &emitter,
                keeper: &keeper,
                tracked: &tracked,
            };
            (provider.scan)(&ctx);
            attached.extend(ctx.attached.into_inner());
            if abort.load(Ordering::SeqCst) {
                cancelled = true;
                break;
            }
            let note = ctx.note.into_inner();
            let mut done = json!({ "category": id, "state": "done", "count": count.get(), "bytes": bytes.get() });
            if let Some(n) = note {
                done["note"] = json!(n);
                notes.insert(id.clone(), json!(n));
            }
            self.deps.emit(done);
        }
        let items = items.into_inner();
        if cancelled {
            return json!({ "items": items, "cancelled": true });
        }
        {
            let mut last = lock(&self.last);
            let mut members = lock(&self.members);
            last.retain(|k, v| {
                let drop = req.ids.contains(&v.category);
                if drop {
                    members.remove(k);
                }
                !drop
            });
            for it in &items {
                let k = self.key(&it.path);
                last.insert(k.clone(), it.clone());
                if it.action == Some("files") {
                    if let Some((_, m)) = attached.iter().find(|(p, _)| self.key(p) == k) {
                        members.insert(k, m.clone());
                    }
                }
            }
        }
        let mut out = json!({ "items": items });
        if !notes.is_empty() {
            out["notes"] = Value::Object(notes);
        }
        out
    }
}
