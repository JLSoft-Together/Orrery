use super::*;

pub(super) fn text_ok(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    let n = s.encode_utf16().count();
    (n > 0 && n <= 4096 && !s.chars().any(|c| (c as u32) < 0x20)).then(|| s.to_owned())
}

pub(super) fn strings(raw: Option<&Value>, max: usize) -> Option<Vec<String>> {
    let list = match raw {
        None => return Some(Vec::new()),
        Some(v) => v.as_array()?,
    };
    if list.len() > max {
        return None;
    }
    let mut out: Vec<String> = Vec::new();
    for r in list {
        let s = text_ok(r)?;
        if !out.contains(&s) {
            out.push(s);
        }
    }
    Some(out)
}

pub(super) fn obj(raw: &Value) -> Option<&Map<String, Value>> {
    raw.as_object()
}

pub fn parse_scan(raw: &Value) -> Option<ScanReq> {
    let o = obj(raw)?;
    let ids = strings(Some(o.get("ids")?), IDS_MAX)?;
    Some(ScanReq { ids, roots: strings(o.get("roots"), ROOTS_MAX)?, open: strings(o.get("open"), OPEN_MAX)? })
}

pub fn parse_delete(raw: &Value) -> Option<DeleteReq> {
    let o = obj(raw)?;
    let paths = strings(Some(o.get("paths")?), DELETE_MAX)?;
    if paths.is_empty() {
        return None;
    }
    Some(DeleteReq { paths, permanent: o.get("permanent") == Some(&Value::Bool(true)), open: strings(o.get("open"), OPEN_MAX)?, one_tap: o.get("oneTap") == Some(&Value::Bool(true)) })
}

pub fn parse_command(raw: &Value) -> Option<String> {
    text_ok(obj(raw)?.get("path")?)
}

pub fn lock_of(path: &str, project: Option<&str>, open: &[String], running: &[Holder], self_dirs: &[String], plat: Plat) -> Option<&'static str> {
    let inside = |cwd: &str| project.is_some_and(|p| guard::is_under(cwd, p, plat)) || guard::is_under(cwd, path, plat);
    if self_dirs.iter().any(|s| !s.is_empty() && (guard::is_under(path, s, plat) || guard::is_under(s, path, plat))) {
        return Some("self");
    }
    if open.iter().any(|o| !o.is_empty() && inside(o)) {
        return Some("open");
    }
    running.iter().find(|h| !h.cwd.is_empty() && inside(&h.cwd)).map(|h| h.lock)
}

pub fn refused_root(abs: &str, home: &str, plat: Plat) -> bool {
    let n = guard::normalize(abs, plat);
    let fold = |s: &str| {
        let t = s.trim_end_matches(['\\', '/']);
        if plat == Plat::Win {
            t.to_lowercase()
        } else {
            t.to_owned()
        }
    };
    n == guard::root_of(&n, plat) || (!home.is_empty() && fold(&n) == fold(&guard::normalize(home, plat)))
}

pub fn lstat(p: &str) -> Option<std::fs::Metadata> {
    std::fs::symlink_metadata(p).ok()
}

pub fn is_link(m: &std::fs::Metadata) -> bool {
    m.file_type().is_symlink()
}

pub fn mtime_ms(m: &std::fs::Metadata) -> f64 {
    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

pub fn dir_size(root: &str, abort: &AtomicBool) -> Option<u64> {
    let mut bytes = 0u64;
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(dir) = stack.pop() {
        if abort.load(Ordering::SeqCst) {
            return None;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                stack.push(e.path());
            } else if ft.is_file() {
                bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    Some(bytes)
}
