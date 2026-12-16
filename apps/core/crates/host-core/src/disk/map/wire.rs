use super::*;

pub(super) fn obj(v: &Value) -> Option<&Map<String, Value>> {
    v.as_object()
}

pub(super) fn nv(v: Option<&Value>) -> Value {
    v.filter(|n| n.is_number()).cloned().unwrap_or(json!(0))
}

pub(super) fn text(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).unwrap_or("").to_owned()
}

pub(super) fn abs(v: &Value) -> bool {
    v.as_str().is_some_and(|p| guard::is_absolute(p, Plat::host()))
}

pub(super) fn unique(list: &[Value]) -> Vec<String> {
    let mut seen = HashSet::new();
    list.iter().filter_map(Value::as_str).filter(|s| seen.insert(s.to_string())).map(str::to_owned).collect()
}

pub(super) fn excludes_ok(ex: &[Value]) -> bool {
    ex.len() <= MAX_EXCLUDES && ex.iter().all(|e| e.as_str().is_some_and(|s| !s.is_empty() && s.chars().count() <= 1024 && !s.contains('\0')))
}

pub fn clean_scan(v: &Value) -> Option<Value> {
    let o = obj(v)?;
    let roots = o.get("roots")?.as_array()?;
    if roots.is_empty() || roots.len() > MAX_ROOTS || !roots.iter().all(abs) {
        return None;
    }
    let level = o.get("level").and_then(Value::as_str).filter(|l| LEVELS.contains(l)).unwrap_or("balanced");
    let ex = match o.get("excludes") {
        None => Vec::new(),
        Some(Value::Array(a)) if excludes_ok(a) => a.clone(),
        Some(_) => return None,
    };
    Some(json!({ "roots": unique(roots), "level": level, "excludes": ex }))
}

pub fn clean_fast_scan(v: &Value) -> Option<String> {
    if Plat::host() != Plat::Win {
        return None;
    }
    let d = v.get("drive")?.as_str()?;
    let mut chars = d.chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    let rest: String = chars.collect();
    matches!(rest.as_str(), "" | ":" | ":\\" | ":/").then(|| letter.to_ascii_uppercase().to_string())
}

pub(super) fn limit_of(v: Option<&Value>, fallback: u64) -> u64 {
    match v {
        Some(Value::Number(n)) if n.as_f64().is_some_and(|f| f >= 0.0 && f.fract() == 0.0) => (n.as_f64().unwrap_or(0.0) as u64).min(MAX_LIMIT),
        _ => fallback,
    }
}

pub(super) fn sort_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|s| SORTS.contains(s))
}

pub fn clean_children(v: &Value) -> Option<Value> {
    let o = obj(v)?;
    let p = match o.get("path") {
        None => String::new(),
        Some(Value::String(s)) if s.is_empty() => String::new(),
        Some(p) if abs(p) => p.as_str().unwrap_or("").to_owned(),
        Some(_) => return None,
    };
    Some(json!({ "path": p, "sort": sort_of(o.get("sort")).unwrap_or("size"), "limit": limit_of(o.get("limit"), 500) }))
}

pub fn clean_search(v: &Value) -> Option<Value> {
    let empty = Map::new();
    let o = obj(v).unwrap_or(&empty);
    let mut q = Map::new();
    if let Some(query) = o.get("query") {
        let s = query.as_str().filter(|s| s.chars().count() <= 1024)?;
        q.insert("query".into(), json!(s));
    }
    for k in ["minSize", "maxSize", "after", "before"] {
        match o.get(k) {
            None | Some(Value::Null) => {}
            Some(n) => {
                let f = n.as_f64().filter(|f| f.is_finite() && *f >= 0.0)?;
                q.insert(k.into(), json!(f));
            }
        }
    }
    match o.get("kind") {
        None => {}
        Some(Value::String(s)) if s.is_empty() => {}
        Some(k) => {
            let s = k.as_str().filter(|s| KINDS.contains(s))?;
            q.insert("kind".into(), json!(s));
        }
    }
    if let Some(only) = o.get("only") {
        let s = only.as_str().filter(|s| *s == "file" || *s == "dir")?;
        q.insert("only".into(), json!(s));
    }
    match o.get("under") {
        None => {}
        Some(Value::String(s)) if s.is_empty() => {}
        Some(u) if abs(u) => {
            q.insert("under".into(), u.clone());
        }
        Some(_) => return None,
    }
    if let Some(sort) = o.get("sort") {
        q.insert("sort".into(), json!(sort_of(Some(sort))?));
    }
    q.insert("limit".into(), json!(limit_of(o.get("limit"), 100)));
    Some(Value::Object(q))
}

pub fn clean_sizes(v: &Value) -> Option<Vec<String>> {
    let paths = obj(v)?.get("paths")?.as_array()?;
    if paths.is_empty() || paths.len() > MAX_SIZES || !paths.iter().all(abs) {
        return None;
    }
    Some(unique(paths))
}

pub fn clean_dupes(v: &Value) -> Option<Map<String, Value>> {
    let empty = Map::new();
    let o = obj(v).unwrap_or(&empty);
    let mut out = Map::new();
    if let Some(under) = o.get("under") {
        let list = under.as_array()?;
        if list.len() > MAX_ROOTS || !list.iter().all(abs) {
            return None;
        }
        if !list.is_empty() {
            out.insert("under".into(), json!(unique(list)));
        }
    }
    if let Some(m) = o.get("minSize") {
        let f = m.as_f64().filter(|f| f.is_finite() && *f >= 0.0)?;
        out.insert("minSize".into(), json!(f.floor().max(MIN_DUPES_SIZE) as u64));
    }
    if let Some(ex) = o.get("excludes") {
        let a = ex.as_array().filter(|a| excludes_ok(a))?;
        out.insert("excludes".into(), Value::Array(a.clone()));
    }
    if let Some(l) = o.get("level").and_then(Value::as_str).filter(|l| LEVELS.contains(l)) {
        out.insert("level".into(), json!(l));
    }
    Some(out)
}

pub fn history_limit(v: &Value) -> usize {
    v.get("limit").and_then(Value::as_u64).filter(|n| *n > 0).map_or(50, |n| n.min(1000) as usize)
}

pub fn to_entry(v: &Value) -> Option<Value> {
    let o = obj(v)?;
    let path = o.get("path")?.as_str()?;
    let dir = o.get("dir") == Some(&Value::Bool(true));
    let mut e = json!({ "path": path, "name": o.get("name").and_then(Value::as_str).unwrap_or(path), "size": nv(o.get("size")), "dir": dir, "mtime": nv(o.get("mtime")) });
    if o.get("cloud") == Some(&Value::Bool(true)) {
        e["cloud"] = json!(true);
    }
    if let Some(kind) = o.get("kind").and_then(Value::as_str).filter(|k| !dir && *k != "other") {
        e["kind"] = json!(kind);
    }
    Some(e)
}

pub(super) fn entries(v: Option<&Value>) -> Vec<Value> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(to_entry).collect()).unwrap_or_default()
}

pub fn to_children(v: &Value) -> Option<Value> {
    let o = obj(v)?;
    Some(json!({ "path": text(o.get("path")), "size": nv(o.get("size")), "total": nv(o.get("total")), "items": entries(o.get("items")) }))
}

pub fn to_search(v: &Value) -> Value {
    json!({ "total": nv(v.get("total")), "ms": nv(v.get("ms")), "items": entries(v.get("items")) })
}

pub fn to_status(v: &Value) -> Value {
    let ix = v.get("index").filter(|i| i.is_object());
    let roots: Vec<Value> = ix.and_then(|i| i.get("roots")).and_then(Value::as_array).map(|a| a.iter().filter(|r| r.is_string()).cloned().collect()).unwrap_or_default();
    let mut s = json!({ "scanning": v.get("scanning") == Some(&Value::Bool(true)), "paused": v.get("paused") == Some(&Value::Bool(true)), "indexed": ix.is_some(), "roots": roots });
    if let Some(i) = ix {
        if let Some(at) = i.get("scannedAt").filter(|n| n.as_f64().is_some_and(|f| f > 0.0)) {
            s["scannedAt"] = at.clone();
        }
        if let Some(n) = i.get("entries").filter(|n| n.is_number()) {
            s["entries"] = n.clone();
        }
    }
    s
}

pub fn status_roots(s: &Value) -> Vec<String> {
    s["roots"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

pub fn to_progress(v: &Value) -> Value {
    json!({ "files": nv(v.get("files")), "bytes": nv(v.get("bytes")), "current": text(v.get("current")), "elapsedMs": nv(v.get("elapsedMs")) })
}

pub(super) fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn to_done(v: &Value) -> Value {
    let mut d = json!({ "ok": v.get("ok") == Some(&Value::Bool(true)) });
    if v.get("cancelled") == Some(&Value::Bool(true)) {
        d["cancelled"] = json!(true);
    }
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        d["error"] = json!(clip(e, 300));
    }
    for k in ["entries", "bytes"] {
        if let Some(n) = v.get(k).filter(|n| n.is_number()) {
            d[k] = n.clone();
        }
    }
    if let Some(r) = v.get("roots").and_then(Value::as_array) {
        d["roots"] = Value::Array(r.iter().filter(|x| x.is_string()).cloned().collect());
    }
    if v.get("mft") == Some(&Value::Bool(true)) {
        d["mft"] = json!(true);
    }
    d
}

pub fn to_volumes(v: &Value) -> Value {
    let list = v.as_array().map(|a| {
        a.iter()
            .filter_map(|x| {
                let o = obj(x)?;
                let mount = o.get("mount")?.as_str()?;
                Some(json!({ "mount": mount, "label": o.get("label").and_then(Value::as_str).unwrap_or(mount), "fs": text(o.get("fs")), "kind": o.get("kind").and_then(Value::as_str).unwrap_or("unknown"), "network": o.get("network") == Some(&Value::Bool(true)), "total": nv(o.get("total")), "free": nv(o.get("free")) }))
            })
            .collect::<Vec<_>>()
    });
    Value::Array(list.unwrap_or_default())
}

pub fn to_sizes(v: &Value) -> Option<Value> {
    let version = v.get("version")?.as_str()?;
    let sizes = v.get("sizes")?.as_object()?;
    let out: Map<String, Value> = sizes.iter().map(|(k, n)| (k.clone(), n.as_f64().filter(|f| f.is_finite() && *f >= 0.0).map_or(Value::Null, |f| json!(f)))).collect();
    Some(json!({ "version": version, "sizes": out }))
}

pub(super) const DUPE_STAGES: [&str; 4] = ["idle", "size", "quick", "full"];

pub fn to_dupes_progress(v: &Value) -> Value {
    let stage = v.get("stage").and_then(Value::as_str).filter(|s| DUPE_STAGES.contains(s)).unwrap_or("idle");
    let mut p = json!({ "stage": stage, "current": text(v.get("current")), "paused": v.get("paused") == Some(&Value::Bool(true)) });
    for k in ["candidates", "files", "filesDone", "bytes", "bytesRead", "groups", "skipped", "elapsedMs"] {
        p[k] = nv(v.get(k));
    }
    p
}

pub fn to_dupes_done(v: &Value) -> Value {
    let sk = v.get("skipped");
    let skipped = json!({ "stale": nv(sk.and_then(|s| s.get("stale"))), "cloud": nv(sk.and_then(|s| s.get("cloud"))), "locked": nv(sk.and_then(|s| s.get("locked"))), "changed": nv(sk.and_then(|s| s.get("changed"))), "gone": nv(sk.and_then(|s| s.get("gone"))) });
    let mut groups = Vec::new();
    let mut budget = MAX_DUPE_FILES;
    for g in v.get("groups").and_then(Value::as_array).into_iter().flatten() {
        if groups.len() >= MAX_DUPE_GROUPS || budget < 2 {
            break;
        }
        let Some(files) = g.get("files").and_then(Value::as_array) else { continue };
        let mut list: Vec<Value> = files.iter().filter_map(|f| f.get("path").and_then(Value::as_str).map(|p| json!({ "path": p, "mtime": nv(f.get("mtime")) }))).collect();
        if list.len() < 2 {
            continue;
        }
        let count = (list.len() as f64).max(g.get("count").and_then(Value::as_f64).filter(|n| n.is_finite()).unwrap_or(list.len() as f64));
        list.truncate(budget);
        budget -= list.len();
        groups.push(json!({ "size": nv(g.get("size")), "hash": text(g.get("hash")), "count": count, "files": list }));
    }
    let mut d = json!({ "ok": v.get("ok") == Some(&Value::Bool(true)), "groups": groups, "skipped": skipped });
    for k in ["totalGroups", "wasted", "candidates", "hashedFiles", "hashedBytes", "ms"] {
        d[k] = nv(v.get(k));
    }
    if v.get("cancelled") == Some(&Value::Bool(true)) {
        d["cancelled"] = json!(true);
    }
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        d["error"] = json!(clip(e, 300));
    }
    d
}
