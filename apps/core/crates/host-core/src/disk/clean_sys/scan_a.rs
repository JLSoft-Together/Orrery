use super::*;

pub(super) fn is_dir(p: &str) -> bool {
    lstat(p).is_some_and(|m| m.is_dir() && !is_link(&m))
}

pub struct Rule {
    pub older_ms: f64,
    pub files_only: bool,
    pub matcher: Option<fn(&str, bool) -> bool>,
}

pub(super) fn rule(older_ms: f64) -> Rule {
    Rule { older_ms, files_only: false, matcher: None }
}

pub fn members_of(ctx: &Ctx, s: &SysDeps, dir: &str, rule: &Rule) -> Option<(Vec<Member>, bool)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Some((Vec::new(), false)) };
    let cutoff = ctx.now - rule.older_ms;
    let mut list = Vec::new();
    for e in rd.flatten() {
        if list.len() >= MEMBERS_MAX {
            break;
        }
        if ctx.aborted() {
            return None;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let file = ft.is_file();
        if !file && !ft.is_dir() {
            continue;
        }
        if rule.files_only && !file {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if rule.matcher.is_some_and(|m| !m(&name, file)) {
            continue;
        }
        let p = guard::join(dir, &name, ctx.plat);
        if is_forbidden(&p, &s.roots, &[]) || !ctx.keep_member(&p) {
            continue;
        }
        let Some(st) = lstat(&p) else { continue };
        if is_link(&st) || mtime_ms(&st) > cutoff {
            continue;
        }
        if file {
            if s.io.busy(&p) {
                continue;
            }
            list.push(Member { path: p, size: st.len(), mtime: mtime_ms(&st), file: true });
            continue;
        }
        let (bytes, newest, _) = tree_info(&p, ctx.abort, cutoff)?;
        if newest.max(mtime_ms(&st)) > cutoff {
            continue;
        }
        list.push(Member { path: p, size: bytes, mtime: mtime_ms(&st), file: false });
    }
    Some((list, true))
}

pub(super) fn files_item(ctx: &Ctx, s: &SysDeps, category: &str, kind: &str, dir: &str, rule: &Rule) {
    if !is_dir(dir) || is_forbidden(dir, &s.roots, &[]) {
        return;
    }
    let Some((list, readable)) = members_of(ctx, s, dir, rule) else { return };
    if !readable {
        let mut it = Item::new(dir, 0, "system", category).kind(kind);
        it.locked = Some("denied");
        it.unknown = true;
        ctx.emit(it);
        return;
    }
    if list.is_empty() {
        return;
    }
    let mut it = Item::new(dir, list.iter().map(|m| m.size).sum(), "system", category).kind(kind);
    it.action = Some("files");
    it.files = Some(list.len() as u64);
    ctx.attach(dir, list);
    ctx.emit(it);
}

pub(super) fn admin_item(ctx: &Ctx, category: &str, kind: &str, dir: &str) {
    if !is_dir(dir) {
        return;
    }
    let Some((bytes, _, readable)) = tree_info(dir, ctx.abort, f64::INFINITY) else { return };
    let mut it = Item::new(dir, bytes, "system", category).kind(kind);
    it.locked = Some("admin");
    it.unknown = !readable;
    ctx.emit(it);
}

pub(super) fn skip_apple(name: &str, _file: bool) -> bool {
    !name.to_lowercase().starts_with("com.apple.")
}

pub fn scan_temp(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    if r.plat == Plat::Win {
        files_item(ctx, s, "temp", "userTemp", &r.temp, &rule(TEMP_AGE_MS));
        if !ctx.aborted() {
            admin_item(ctx, "temp", "winTemp", &j(r, &[&r.windir, "Temp"]));
        }
        return;
    }
    if r.mac_tmp.is_empty() {
        return;
    }
    let apple = Rule { older_ms: TEMP_AGE_MS, files_only: false, matcher: Some(skip_apple) };
    files_item(ctx, s, "temp", "userTemp", &r.mac_tmp, &apple);
    if !ctx.aborted() {
        let t = r.mac_tmp.trim_end_matches('/');
        files_item(ctx, s, "temp", "userCache", &j(r, &[&guard::parent(t, Plat::Mac), "C"]), &apple);
    }
}
