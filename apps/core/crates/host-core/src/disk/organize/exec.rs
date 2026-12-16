use super::*;

impl Organize {
    pub(super) fn execute(&self, source: &str, moves: &[PlannedMove], mode: &str, auto: bool) -> Executed {
        let plat = self.plat();
        let stable = self.cfg.stable_ms as f64;
        let mut out = Executed { run: None, moved: 0, bytes: 0, failed: Vec::new(), retry_at: None };
        let mut writer: Option<RunWriter> = None;
        let mut taken: HashSet<String> = HashSet::new();
        let mut created: Vec<String> = Vec::new();
        let ensure = |writer: &mut Option<RunWriter>, run: &mut Option<String>| {
            if writer.is_none() {
                let id = new_run_id(self.now());
                *writer = Some(self.runs.writer(RunHeader { id: id.clone(), at: self.now(), source: source.to_owned(), mode: mode.to_owned(), auto }));
                *run = Some(id);
            }
        };
        for m in moves {
            let from = guard::join(source, &m.name, plat);
            let Ok(st) = ofs::lstat(&from) else {
                out.failed.push((m.name.clone(), "missing".into()));
                continue;
            };
            if !st.file || st.link || st.size != m.size || st.mtime != m.mtime {
                out.failed.push((m.name.clone(), "changed".into()));
                continue;
            }
            if self.now() - st.touched < stable {
                out.failed.push((m.name.clone(), "recent".into()));
                continue;
            }
            if clean_folder(&json!(m.folder)).is_none() || !self.source_allows(source, &from) {
                out.failed.push((m.name.clone(), "guard".into()));
                continue;
            }
            let dir = guard::join(source, &m.folder, plat);
            let mut state = self.dir_ok(source, &dir);
            if state == "missing" {
                match std::fs::create_dir(&dir) {
                    Ok(()) => {
                        created.push(dir.clone());
                        ensure(&mut writer, &mut out.run);
                        if let Some(w) = writer.as_mut() {
                            let _ = w.write(&json!({ "t": "dir", "path": dir }), true);
                        }
                    }
                    Err(e) if ofs::code_of(&e) == "EEXIST" => {}
                    Err(_) => {
                        out.failed.push((m.name.clone(), "blocked".into()));
                        continue;
                    }
                }
                state = self.dir_ok(source, &dir);
            }
            if state != "ok" {
                out.failed.push((m.name.clone(), "blocked".into()));
                continue;
            }
            let mut target = m.target.clone();
            let first = guard::join(&dir, &target, plat);
            if taken.contains(&self.key(&first)) || ofs::exists(&first).unwrap_or(true) {
                match free_name(&dir, &m.name, &mut taken, plat) {
                    Some(n) => target = n,
                    None => {
                        out.failed.push((m.name.clone(), "blocked".into()));
                        continue;
                    }
                }
            }
            let to = guard::join(&dir, &target, plat);
            taken.insert(self.key(&to));
            ensure(&mut writer, &mut out.run);
            let w = writer.as_mut().expect("writer");
            if w.write(&json!({ "t": "intent", "from": from, "to": to }), true).is_err() {
                out.failed.push((m.name.clone(), "failed".into()));
                continue;
            }
            match ofs::move_file(&from, &to).and_then(|_| ofs::lstat(&to).map_err(|e| ofs::code_of(&e))) {
                Ok(after) => {
                    let _ = w.write(&json!({ "t": "move", "from": from, "to": to, "size": after.size, "mtime": after.mtime }), false);
                    out.moved += 1;
                    out.bytes += after.size;
                }
                Err(code) => {
                    let _ = w.write(&json!({ "t": "fail", "to": to }), false);
                    let locked = LOCKED.contains(&code.as_str());
                    out.failed.push((m.name.clone(), if locked { "locked".into() } else { code }));
                    if locked {
                        out.retry_at = Some(self.now() + stable);
                    }
                }
            }
        }
        for d in &created {
            let _ = std::fs::remove_dir(d);
        }
        drop(writer);
        if out.moved > 0 && auto {
            (self.cfg.broadcast)(json!({ "run": out.run, "moved": out.moved }));
        }
        out
    }

    pub fn undo(&self, v: &Value) -> Value {
        let fail = |error: &str| json!({ "restored": 0, "conflicts": [], "dirs": 0, "error": error });
        let id = v.get("run").and_then(Value::as_str).unwrap_or("").to_owned();
        let _serial = lock(&self.serial);
        let Some(rec) = self.runs.read(&id) else { return fail("missing") };
        if rec.undo.is_some() {
            return fail("done");
        }
        let source = rec.header.source.clone();
        match self.check_source(&source) {
            Ok(c) if self.same(&c, &source) => {}
            Ok(_) => return fail("changed"),
            Err(reason) => return fail(&reason),
        }
        let plat = self.plat();
        let mut w = self.runs.appender(&rec.header.id);
        let mut conflicts: Vec<(String, String)> = Vec::new();
        let mut restored = 0usize;
        let mut dirs = 0usize;
        for m in rec.moves.iter().rev() {
            if rec.backs.contains(&m.to) {
                continue;
            }
            let name = guard::base_name(&m.from, plat);
            let to_dir = guard::parent(&m.to, plat);
            if !self.same(&guard::parent(&m.from, plat), &source) || !self.same(&guard::parent(&to_dir, plat), &source) {
                conflicts.push((name, "guard".into()));
                continue;
            }
            let st = match ofs::lstat(&m.to) {
                Ok(st) => st,
                Err(_) => {
                    if m.done {
                        conflicts.push((name, "missing".into()));
                    }
                    continue;
                }
            };
            if m.done && (!st.file || st.link || Some(st.size as f64) != m.size || (st.mtime - m.mtime.unwrap_or(-1.0)).abs() >= 1.0) {
                conflicts.push((name, "changed".into()));
                continue;
            }
            if !m.done && !st.file {
                continue;
            }
            if ofs::exists(&m.from).unwrap_or(true) {
                if m.done {
                    conflicts.push((name, "occupied".into()));
                }
                continue;
            }
            if self.dir_ok(&source, &to_dir) != "ok" {
                conflicts.push((name, "guard".into()));
                continue;
            }
            match ofs::move_file(&m.to, &m.from) {
                Ok(_) => {
                    let _ = w.write(&json!({ "t": "back", "from": m.from, "to": m.to }), true);
                    restored += 1;
                }
                Err(code) => conflicts.push((name, if LOCKED.contains(&code.as_str()) { "locked".into() } else { code })),
            }
        }
        for d in rec.dirs.iter().rev() {
            if !self.same(&guard::parent(d, plat), &source) {
                continue;
            }
            let empty = std::fs::read_dir(d).map(|mut r| r.next().is_none()).unwrap_or(false);
            if empty && self.dir_ok(&source, d) == "ok" && std::fs::remove_dir(d).is_ok() {
                dirs += 1;
            }
        }
        let _ = w.write(&json!({ "t": "undo", "at": self.now(), "restored": restored, "conflicts": conflicts.len() }), true);
        json!({ "restored": restored, "conflicts": skips(&conflicts), "dirs": dirs })
    }
}
