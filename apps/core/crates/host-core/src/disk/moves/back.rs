use super::*;

impl<D: Deps> Service<D> {
    pub fn back(&self, move_id: &str) -> Value {
        if self.busy() {
            return fail("busy");
        }
        let Some(m) = self.find_move(move_id) else { return fail("invalid") };
        let (source, target) = (m.source.clone(), m.target.clone());
        if m.leftover.as_ref().is_some_and(|l| tree::lstat(Path::new(l)).is_some()) {
            return fail("leftover");
        }
        if !tree::is_link(Path::new(&source)) {
            return fail("notLink");
        }
        if !tree::lstat(Path::new(&target)).is_some_and(|m| m.is_dir()) {
            return fail("targetMissing");
        }
        let Some(real_target) = tree::realpath(Path::new(&target)) else { return fail("invalid") };
        match tree::realpath(Path::new(&source)) {
            Some(r) if self.key(&r) == self.key(&real_target) => {}
            _ => return fail("notLink"),
        }
        let tmp = format!("{source}{MOVE_BACK_SUFFIX}");
        if tree::lstat(Path::new(&tmp)).is_some() {
            return fail("pending");
        }
        let holder = self.lock_of(&target).or_else(|| holder_of(&source, &self.deps.holders(), self.plat()));
        if let Some(h) = holder {
            return json!({ "ok": false, "error": "locked", "holder": h });
        }
        let Some(abort) = self.begin_abort() else { return fail("busy") };
        let size = tree::walk_tree(Path::new(&target), Some(&abort), &mut |_, _| {});
        self.end_abort();
        let size = match size {
            Ok(s) => s,
            Err(e) => return fail(&e),
        };
        if self.deps.free_of(&guard::parent(&source, self.plat())).unwrap_or(0) < move_need(size.bytes) {
            return fail("space");
        }
        if !self.deps.confirm(&MoveAsk { kind: "back", source: source.clone(), target: target.clone(), bytes: size.bytes }) {
            return json!({ "ok": false, "cancelled": true });
        }
        let id = self.deps.new_id();
        let Some(abort) = self.begin_run(&id) else { return fail("busy") };
        let out = self.back_inner(&id, &m, &tmp, size, &abort);
        self.end_run();
        out
    }

    pub(super) fn back_inner(&self, id: &str, m: &MoveEntry, tmp: &str, size: tree::TreeStat, abort: &AtomicBool) -> Value {
        let (source, target) = (m.source.as_str(), m.target.as_str());
        let mut unlinked = false;
        let r = (|| -> Result<Value, String> {
            self.log(json!({ "id": id, "stage": "copying", "at": self.deps.now(), "kind": "back", "source": source, "target": target, "bytes": size.bytes, "files": size.files }));
            let mut th = Throttle { last: None };
            tree::copy_tree(Path::new(target), Path::new(tmp), Some(abort), &mut |bytes, files| {
                if th.ready() {
                    self.emit(id, "copy", bytes, size.bytes, files);
                }
            })?;
            self.emit(id, "verify", size.bytes, size.bytes, size.files);
            if let Some(reason) = tree::verify_copy(Path::new(target), Path::new(tmp), Some(abort))? {
                return Err(format!("verify:{reason}"));
            }
            self.emit(id, "switch", size.bytes, size.bytes, size.files);
            tree::retry(|| tree::unlink(Path::new(source)))?;
            unlinked = true;
            self.log(json!({ "id": id, "stage": "renamed", "at": self.deps.now() }));
            tree::retry(|| tree::rename(Path::new(tmp), Path::new(source)))?;
            unlinked = false;
            self.log(json!({ "id": m.id, "stage": "returned", "at": self.deps.now() }));
            self.emit(id, "cleanup", size.bytes, size.bytes, size.files);
            let leftover = match tree::remove_tree(Path::new(target)) {
                Ok(()) => {
                    self.history("delete", size.bytes, &[target]);
                    None
                }
                Err(_) => Some(target.to_owned()),
            };
            let mut done = json!({ "id": id, "stage": "done", "at": self.deps.now() });
            let mut record = json!({ "id": id, "source": source, "target": target, "at": self.deps.now(), "bytes": size.bytes, "files": size.files, "state": "back" });
            let mut out = json!({ "ok": true });
            if let Some(l) = &leftover {
                done["leftover"] = json!(l);
                record["leftover"] = json!(l);
                out["leftover"] = json!(l);
            }
            self.log(done);
            self.emit(id, "done", size.bytes, size.bytes, size.files);
            out["record"] = record;
            Ok(out)
        })();
        match r {
            Ok(v) => v,
            Err(error) => {
                self.emit(id, "rollback", 0, 0, 0);
                let mut ok = true;
                if unlinked && tree::lstat(Path::new(source)).is_none() && tree::make_dir_link(Path::new(target), Path::new(source)).is_err() {
                    ok = false;
                }
                if ok && tree::remove_tree(Path::new(tmp)).is_err() {
                    ok = false;
                }
                self.log(json!({ "id": id, "stage": if ok { "rolledBack" } else { "failed" }, "at": self.deps.now(), "error": error }));
                failed_with(&error, ok)
            }
        }
    }

    pub(super) fn pending_stage(&self, e: &MoveEntry) -> Option<Value> {
        let lst = |p: &str| tree::lstat(Path::new(p));
        let src = lst(&e.source);
        let src_link = src.as_ref().is_some_and(|m| m.file_type().is_symlink());
        let src_dir = src.as_ref().is_some_and(|m| m.is_dir() && !m.file_type().is_symlink());
        if e.kind == "move" {
            let moving = lst(&format!("{}{MOVE_SUFFIX}", e.source)).is_some();
            if moving && src_link {
                return Some(pending_of(e, "linked"));
            }
            if moving && src.is_none() {
                return Some(pending_of(e, "renamed"));
            }
            if !moving && src_dir && lst(&e.target).is_some() && e.stage != "done" && e.stage != "cleaned" {
                return Some(pending_of(e, "copying"));
            }
            return None;
        }
        let tmp = lst(&format!("{}{MOVE_BACK_SUFFIX}", e.source)).is_some();
        if tmp && src_link {
            return Some(pending_of(e, "copying"));
        }
        if tmp && src.is_none() {
            return Some(pending_of(e, "renamed"));
        }
        if !tmp && e.leftover.as_ref().is_some_and(|l| lst(l).is_some()) && src_dir {
            return Some(pending_of(e, "linked"));
        }
        None
    }

    pub fn state(&self) -> Value {
        let running = lock(&self.inner).running.clone();
        let mut moves: Vec<Value> = Vec::new();
        let mut pending: Vec<Value> = Vec::new();
        for e in self.journal.entries() {
            if Some(&e.id) == running.as_ref() {
                continue;
            }
            if e.kind == "move" && (e.stage == "done" || e.stage == "cleaned") && tree::is_link(Path::new(&e.source)) {
                let mut r = record_of(&e);
                if e.leftover.as_ref().is_some_and(|l| tree::lstat(Path::new(l)).is_none()) {
                    if let Some(o) = r.as_object_mut() {
                        o.remove("leftover");
                    }
                }
                moves.push(r);
            }
            if is_open(&e) {
                if let Some(p) = self.pending_stage(&e) {
                    pending.push(p);
                }
            }
        }
        moves.sort_by(|a, b| b["at"].as_u64().unwrap_or(0).cmp(&a["at"].as_u64().unwrap_or(0)));
        json!({ "moves": moves, "pending": pending, "running": running })
    }

    pub fn recover(&self, pending_id: &str, action: &'static str) -> Value {
        if self.busy() {
            return fail("busy");
        }
        let entry = self.journal.entries().into_iter().find(|x| x.id == pending_id);
        let Some((e, p)) = entry.and_then(|e| if is_open(&e) { self.pending_stage(&e).map(|p| (e, p)) } else { None }) else { return fail("invalid") };
        if !self.deps.confirm(&MoveAsk { kind: action, source: e.source.clone(), target: e.target.clone(), bytes: e.bytes }) {
            return json!({ "ok": false, "cancelled": true });
        }
        {
            let mut i = lock(&self.inner);
            if i.running.is_some() || i.abort.is_some() {
                return fail("busy");
            }
            i.running = Some(e.id.clone());
        }
        let out = self.recover_inner(&e, p["stage"].as_str().unwrap_or(""), action).unwrap_or_else(|c| fail(&c));
        lock(&self.inner).running = None;
        out
    }

    pub(super) fn recover_inner(&self, e: &MoveEntry, stage: &str, action: &str) -> Result<Value, String> {
        let moving = format!("{}{MOVE_SUFFIX}", e.source);
        let tmp = format!("{}{MOVE_BACK_SUFFIX}", e.source);
        if e.kind == "move" {
            if action == "finish" {
                if stage != "linked" {
                    return Ok(fail("invalid"));
                }
                if let Some(l) = self.drop_old(&e.source, &moving, e.bytes) {
                    return Ok(json!({ "ok": false, "error": "leftover", "leftover": l }));
                }
                self.log(json!({ "id": e.id, "stage": "cleaned", "at": self.deps.now(), "leftover": "" }));
                return Ok(json!({ "ok": true }));
            }
            let ok = self.rollback_move(if stage == "copying" { "copy" } else { "linked" }, &e.source, &moving, &e.target, true);
            self.log(json!({ "id": e.id, "stage": if ok { "rolledBack" } else { "failed" }, "at": self.deps.now() }));
            return Ok(if ok { json!({ "ok": true, "rolledBack": true }) } else { fail("restore") });
        }
        if stage == "linked" {
            if action != "finish" {
                return Ok(fail("invalid"));
            }
            tree::remove_tree(Path::new(&e.target))?;
            self.log(json!({ "id": e.id, "stage": "cleaned", "at": self.deps.now(), "leftover": "" }));
            return Ok(json!({ "ok": true }));
        }
        if stage == "renamed" && action == "finish" {
            tree::retry(|| tree::rename(Path::new(&tmp), Path::new(&e.source)))?;
            self.log(json!({ "id": e.id, "stage": "done", "at": self.deps.now(), "leftover": e.target }));
            return Ok(json!({ "ok": true }));
        }
        if stage == "renamed" {
            tree::make_dir_link(Path::new(&e.target), Path::new(&e.source)).map_err(|x| tree::code_of(&x))?;
        }
        tree::remove_tree(Path::new(&tmp))?;
        self.log(json!({ "id": e.id, "stage": "rolledBack", "at": self.deps.now() }));
        Ok(json!({ "ok": true, "rolledBack": true }))
    }

    pub fn handle(&self, channel: &str, a: &Value) -> Value {
        let bad = || fail("invalid");
        match channel {
            "ccm:diskmove-list" => self.list(),
            "ccm:diskmove-pick" => self.pick(),
            "ccm:diskmove-from-clean" => parse_from_clean(a).map_or(Value::Null, |(p, open)| self.from_clean(&p, open)),
            "ccm:diskmove-volumes" => parse_id(a, "candidate").map_or(json!([]), |id| self.volumes(&id)),
            "ccm:diskmove-plan" => parse_plan(a).map_or(json!({ "error": "invalid" }), |(c, v)| self.plan(&c, &v)),
            "ccm:diskmove-run" => parse_id(a, "plan").map_or_else(bad, |id| self.run(&id)),
            "ccm:diskmove-back" => parse_id(a, "move").map_or_else(bad, |id| self.back(&id)),
            "ccm:diskmove-cancel" => json!(self.cancel()),
            "ccm:diskmove-state" => self.state(),
            "ccm:diskmove-recover" => parse_recover(a).map_or_else(bad, |(id, action)| self.recover(&id, action)),
            _ => Value::Null,
        }
    }
}
