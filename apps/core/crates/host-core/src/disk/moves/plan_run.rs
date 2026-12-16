use super::*;

impl<D: Deps> Service<D> {
    pub fn plan(&self, candidate: &str, mount: &str) -> Value {
        if self.busy() {
            return json!({ "error": "busy" });
        }
        let Some(c) = self.candidate(candidate).filter(|c| !c.guide) else { return json!({ "error": "invalid" }) };
        let Some(vol) = self.volume_list(&c).into_iter().find(|v| self.key(&v.0) == self.key(mount)) else { return json!({ "error": "invalid" }) };
        if let Some(r) = vol.4.filter(|r| *r != "space") {
            return json!({ "error": r });
        }
        if let Some(b) = self.block(&c.path) {
            return json!({ "error": b });
        }
        if let Some(h) = self.lock_of(&c.path) {
            return json!({ "error": "locked", "holder": h });
        }
        let Some(abort) = self.begin_abort() else { return json!({ "error": "busy" }) };
        let out = self.plan_inner(&c, &vol.0, vol.2, &abort);
        self.end_abort();
        out
    }

    pub(super) fn plan_inner(&self, c: &Candidate, mount: &str, vol_free: u64, abort: &AtomicBool) -> Value {
        let plat = self.plat();
        self.emit(&c.id, "check", 0, 0, 0);
        let st = match tree::walk_tree(Path::new(&c.path), Some(abort), &mut |_, _| {}) {
            Ok(s) => s,
            Err(e) => return json!({ "error": e }),
        };
        if let Some(slot) = lock(&self.inner).candidates.iter_mut().find(|x| x.id == c.id) {
            slot.size = Some(st.bytes);
        }
        let free = self.deps.free_of(mount).unwrap_or(vol_free);
        let need = move_need(st.bytes);
        if free < need {
            return json!({ "error": "space" });
        }
        let Some(target) = self.target_for(&c.path, mount) else { return json!({ "error": "target" }) };
        if guard::is_under(&target, &c.path, plat) || guard::is_under(&c.path, &target, plat) {
            return json!({ "error": "same" });
        }
        let plan = Plan { id: self.deps.new_id(), candidate: c.id.clone(), source: c.path.clone(), target, bytes: st.bytes, files: st.files, volume: mount.to_owned(), need, free };
        let view = json!({ "id": plan.id, "candidate": plan.candidate, "source": plan.source, "target": plan.target, "bytes": plan.bytes, "files": plan.files, "volume": plan.volume, "need": plan.need, "free": plan.free });
        lock(&self.inner).plans.insert(plan.id.clone(), plan);
        json!({ "plan": view })
    }

    pub(super) fn log(&self, e: Value) {
        self.journal.append(&e);
    }

    pub(super) fn history(&self, action: &str, freed: u64, paths: &[&str]) {
        self.deps.record(json!({ "at": self.deps.now(), "action": action, "count": 1, "freed": freed, "paths": paths, "failed": 0 }));
    }

    pub(super) fn drop_old(&self, source: &str, old: &str, bytes: u64) -> Option<String> {
        if guard::resolve_deletable(old, &self.ctx(old), self.plat(), &RealIo).is_err() {
            return Some(old.to_owned());
        }
        if self.deps.trash(old).is_ok() {
            self.history("trash", bytes, &[old]);
            return None;
        }
        if !self.deps.confirm(&MoveAsk { kind: "permanent", source: source.to_owned(), target: old.to_owned(), bytes }) {
            return Some(old.to_owned());
        }
        match tree::remove_tree(Path::new(old)) {
            Ok(()) => {
                self.history("delete", bytes, &[old]);
                None
            }
            Err(_) => Some(old.to_owned()),
        }
    }

    pub(super) fn begin_run(&self, id: &str) -> Option<Arc<AtomicBool>> {
        let mut i = lock(&self.inner);
        if i.running.is_some() || i.abort.is_some() {
            return None;
        }
        let a = Arc::new(AtomicBool::new(false));
        i.abort = Some(a.clone());
        i.running = Some(id.to_owned());
        Some(a)
    }

    pub(super) fn end_run(&self) {
        let mut i = lock(&self.inner);
        i.abort = None;
        i.running = None;
    }

    pub fn run(&self, plan_id: &str) -> Value {
        if self.busy() {
            return fail("busy");
        }
        let Some(plan) = lock(&self.inner).plans.remove(plan_id) else { return fail("invalid") };
        let (source, target) = (plan.source.clone(), plan.target.clone());
        if let Some(b) = self.block(&source) {
            return fail(b);
        }
        if !self.deps.confirm(&MoveAsk { kind: "move", source: source.clone(), target: target.clone(), bytes: plan.bytes }) {
            return json!({ "ok": false, "cancelled": true });
        }
        if let Some(h) = self.lock_of(&source) {
            return json!({ "ok": false, "error": "locked", "holder": h });
        }
        if self.deps.free_of(&plan.volume).unwrap_or(0) < move_need(plan.bytes) {
            return fail("space");
        }
        if tree::lstat(Path::new(&target)).is_some() {
            return fail("target");
        }
        let id = self.deps.new_id();
        let Some(abort) = self.begin_run(&id) else { return fail("busy") };
        let out = self.run_inner(&id, &plan, &abort);
        self.end_run();
        out
    }

    pub(super) fn run_inner(&self, id: &str, plan: &Plan, abort: &AtomicBool) -> Value {
        let (source, target) = (plan.source.as_str(), plan.target.as_str());
        let moving = format!("{source}{MOVE_SUFFIX}");
        let mut stage = "copy";
        let mut made = false;
        let r = (|| -> Result<Value, String> {
            self.log(json!({ "id": id, "stage": "copying", "at": self.deps.now(), "kind": "move", "source": source, "target": target, "bytes": plan.bytes, "files": plan.files }));
            std::fs::create_dir_all(guard::parent(target, self.plat())).map_err(|e| tree::code_of(&e))?;
            made = true;
            let mut th = Throttle { last: None };
            tree::copy_tree(Path::new(source), Path::new(target), Some(abort), &mut |bytes, files| {
                if th.ready() {
                    self.emit(id, "copy", bytes, plan.bytes, files);
                }
            })?;
            self.emit(id, "verify", plan.bytes, plan.bytes, plan.files);
            if let Some(reason) = tree::verify_copy(Path::new(source), Path::new(target), Some(abort))? {
                return Err(format!("verify:{reason}"));
            }
            self.emit(id, "switch", plan.bytes, plan.bytes, plan.files);
            tree::rename(Path::new(source), Path::new(&moving)).map_err(|c| if tree::lock_code(&c) { "locked".to_owned() } else { c })?;
            stage = "renamed";
            self.log(json!({ "id": id, "stage": "renamed", "at": self.deps.now() }));
            tree::make_dir_link(Path::new(target), Path::new(source)).map_err(|e| tree::code_of(&e))?;
            stage = "linked";
            let real = tree::realpath(Path::new(source));
            let real_target = tree::realpath(Path::new(target));
            if real.is_none() || real.as_deref().map(|r| self.key(r)) != real_target.as_deref().map(|r| self.key(r)) {
                return Err("linkCheck".into());
            }
            std::fs::read_dir(source).map_err(|e| tree::code_of(&e))?;
            self.log(json!({ "id": id, "stage": "linked", "at": self.deps.now() }));
            self.emit(id, "cleanup", plan.bytes, plan.bytes, plan.files);
            let leftover = self.drop_old(source, &moving, plan.bytes);
            let mut done = json!({ "id": id, "stage": "done", "at": self.deps.now() });
            if let Some(l) = &leftover {
                done["leftover"] = json!(l);
            }
            self.log(done);
            self.emit(id, "done", plan.bytes, plan.bytes, plan.files);
            self.history("move", plan.bytes, &[source, target]);
            let mut record = json!({ "id": id, "source": source, "target": target, "at": self.deps.now(), "bytes": plan.bytes, "files": plan.files, "state": "moved" });
            let mut out = json!({ "ok": true });
            if let Some(l) = &leftover {
                record["leftover"] = json!(l);
                out["leftover"] = json!(l);
            }
            out["record"] = record;
            Ok(out)
        })();
        match r {
            Ok(v) => v,
            Err(error) => {
                self.emit(id, "rollback", 0, 0, 0);
                let back = self.rollback_move(stage, source, &moving, target, made);
                self.log(json!({ "id": id, "stage": if back { "rolledBack" } else { "failed" }, "at": self.deps.now(), "error": error }));
                failed_with(&error, back)
            }
        }
    }

    pub(super) fn rollback_move(&self, stage: &str, source: &str, moving: &str, target: &str, made: bool) -> bool {
        let r = (|| -> Result<bool, String> {
            if stage == "linked" || stage == "renamed" {
                if tree::lstat(Path::new(moving)).is_none() {
                    return Ok(false);
                }
                match tree::lstat(Path::new(source)) {
                    Some(st) if st.file_type().is_symlink() => tree::retry(|| tree::unlink(Path::new(source)))?,
                    Some(_) => return Ok(false),
                    None => {}
                }
                tree::retry(|| tree::rename(Path::new(moving), Path::new(source)))?;
            }
            if made {
                tree::remove_tree(Path::new(target))?;
            }
            Ok(true)
        })();
        r.unwrap_or(false)
    }

    pub(super) fn find_move(&self, id: &str) -> Option<MoveEntry> {
        self.journal.entries().into_iter().find(|e| e.id == id && e.kind == "move" && (e.stage == "done" || e.stage == "cleaned"))
    }
}
