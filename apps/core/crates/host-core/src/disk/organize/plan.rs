use super::*;

pub(super) fn skips(list: &[(String, String)]) -> Value {
    json!(list.iter().map(|(name, reason)| json!({ "name": name, "reason": reason })).collect::<Vec<_>>())
}

pub fn key_of(p: &str, plat: Plat) -> String {
    guard::path_key(&guard::normalize(p, plat), plat)
}

pub(super) fn name_key(name: &str, plat: Plat) -> String {
    if plat == Plat::Linux {
        name.to_owned()
    } else {
        name.to_lowercase()
    }
}

pub fn free_name(dir: &str, name: &str, taken: &mut HashSet<String>, plat: Plat) -> Option<String> {
    for n in 1..10_000 {
        let candidate = rules::with_suffix(name, n);
        let full = guard::join(dir, &candidate, plat);
        let key = key_of(&full, plat);
        if taken.contains(&key) {
            continue;
        }
        let used = match std::fs::symlink_metadata(&full) {
            Ok(_) => true,
            Err(e) => ofs::code_of(&e) != "ENOENT",
        };
        if !used {
            taken.insert(key);
            return Some(candidate);
        }
    }
    None
}

pub fn build_plan(source: &str, o: &PlanOpts) -> std::io::Result<PlanOutcome> {
    let mut out = PlanOutcome::default();
    let mut entries: Vec<(String, std::fs::FileType)> = Vec::new();
    for e in std::fs::read_dir(source)? {
        let e = e?;
        if let Ok(ft) = e.file_type() {
            entries.push((e.file_name().to_string_lossy().into_owned(), ft));
        }
    }
    let names: HashSet<String> = entries.iter().map(|(n, _)| name_key(n, o.plat)).collect();
    let mut taken: HashSet<String> = HashSet::new();
    let mut folder_state: HashMap<String, bool> = HashMap::new();
    let pending = |out: &mut PlanOutcome, t: f64| out.pending_min = Some(out.pending_min.map_or(t, |p| p.min(t)));
    for (name, ft) in &entries {
        if out.moves.len() >= o.max {
            out.skipped.push((name.clone(), "limit".into()));
            continue;
        }
        if ft.is_symlink() {
            out.skipped.push((name.clone(), "link".into()));
            continue;
        }
        if ft.is_dir() || !ft.is_file() {
            continue;
        }
        if rules::is_hidden_name(name) {
            out.skipped.push((name.clone(), "hidden".into()));
            continue;
        }
        let full = guard::join(source, name, o.plat);
        let Ok(st) = ofs::lstat(&full) else {
            out.skipped.push((name.clone(), "unreadable".into()));
            continue;
        };
        if !st.file || st.link {
            continue;
        }
        let t = st.touched;
        if o.since.is_some_and(|s| t <= s) {
            continue;
        }
        if rules::is_partial_name(name) || rules::PARTIAL_EXT.iter().any(|x| names.contains(&name_key(&format!("{name}.{x}"), o.plat))) {
            out.skipped.push((name.clone(), "downloading".into()));
            pending(&mut out, t);
            continue;
        }
        if o.now - t < o.stable_ms {
            out.skipped.push((name.clone(), "recent".into()));
            let ready = t + o.stable_ms;
            out.wait_until = Some(out.wait_until.map_or(ready, |w| w.min(ready)));
            pending(&mut out, t);
            continue;
        }
        let Some(c) = rules::classify(name, st.size, st.mtime, o.mode, o.kinds, o.rules, o.locale) else {
            out.skipped.push((name.clone(), "kind".into()));
            continue;
        };
        let dir = guard::join(source, &c.folder, o.plat);
        let ok = *folder_state.entry(c.folder.clone()).or_insert_with(|| match std::fs::symlink_metadata(&dir) {
            Ok(m) => m.is_dir() && !m.file_type().is_symlink(),
            Err(e) => ofs::code_of(&e) == "ENOENT",
        });
        if !ok {
            out.skipped.push((name.clone(), "blocked".into()));
            continue;
        }
        let Some(target) = free_name(&dir, name, &mut taken, o.plat) else {
            out.skipped.push((name.clone(), "blocked".into()));
            continue;
        };
        out.moves.push(PlannedMove { name: name.clone(), folder: c.folder, target, size: st.size, mtime: st.mtime, kind: c.kind, touched: t, rule: c.rule });
    }
    Ok(out)
}
