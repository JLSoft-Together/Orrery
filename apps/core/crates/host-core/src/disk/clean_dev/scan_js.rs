use super::*;

pub(super) fn from_hits(ctx: &Ctx, category: &str, hits: Vec<JunkHit>) {
    for h in hits {
        if ctx.aborted() {
            break;
        }
        let mut item = Item::new(&h.path, ctx.size(&h.path), "dev", category).kind(h.kind);
        item.project = Some(project_of(&h.owner, &h.root));
        item.restore = Some(restore_of(&h));
        item.last_touched = project_touched(&h.owner, &h.root);
        ctx.emit(item);
    }
}

pub fn scan_node_modules(ctx: &Ctx) {
    let hits: Vec<JunkHit> = ctx.junk().iter().filter(|h| matches!(h.kind, "node" | "pnpm")).cloned().collect();
    from_hits(ctx, "node_modules", hits);
}

pub fn scan_build(ctx: &Ctx) {
    let hits: Vec<JunkHit> = ctx.junk().iter().filter(|h| !matches!(h.kind, "node" | "pnpm")).cloned().collect();
    from_hits(ctx, "build", hits);
}

pub struct Sub {
    pub name: String,
    pub path: String,
    pub mtime: f64,
}

pub fn subdirs(dir: &str) -> Vec<Sub> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out = Vec::new();
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() || !ft.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let path = join(dir, &name);
        let mtime = lstat(&path).map_or(0.0, |m| mtime_ms(&m));
        out.push(Sub { name, path, mtime });
    }
    out
}

pub fn scan_xcode(ctx: &Ctx) {
    let base = join(&join(&join(&ctx.home, "Library"), "Developer"), "Xcode");
    for d in subdirs(&join(&base, "DerivedData")) {
        if ctx.aborted() {
            return;
        }
        let mut it = Item::new(&d.path, ctx.size(&d.path), "dev", "xcode").kind("derived");
        it.last_touched = Some(d.mtime);
        it.restore = Some("xcodebuild".into());
        ctx.emit(it);
    }
    for day in subdirs(&join(&base, "Archives")) {
        for a in subdirs(&day.path) {
            if ctx.aborted() {
                return;
            }
            if !a.path.ends_with(".xcarchive") {
                continue;
            }
            let mut it = Item::new(&a.path, ctx.size(&a.path), "dev", "xcode").kind("archive");
            it.last_touched = Some(a.mtime);
            it.hold = ctx.now - a.mtime < ARCHIVE_KEEP_MS;
            ctx.emit(it);
        }
    }
}

pub fn cache_spots(home: &str, plat: Plat, env: &dyn Fn(&str) -> Option<String>) -> Vec<(&'static str, String)> {
    let j = |parts: &[&str]| parts.iter().skip(1).fold(parts[0].to_owned(), |acc, p| guard::join(&acc, p, plat));
    let get = |k: &str| env(k).filter(|v| !v.is_empty());
    let win = plat == Plat::Win;
    let mac = plat == Plat::Mac;
    let local = get("LOCALAPPDATA").unwrap_or_else(|| j(&[home, "AppData", "Local"]));
    let lc = j(&[home, "Library", "Caches"]);
    let xdg = get("XDG_CACHE_HOME").unwrap_or_else(|| j(&[home, ".cache"]));
    let mut out = Vec::new();
    let npm = get("npm_config_cache").unwrap_or_else(|| if win { j(&[&local, "npm-cache"]) } else { j(&[home, ".npm"]) });
    out.push(("npm", j(&[&npm, "_cacache"])));
    out.push(("yarn", if win { j(&[&local, "Yarn", "Cache"]) } else if mac { j(&[&lc, "Yarn"]) } else { j(&[&xdg, "yarn"]) }));
    out.push(("yarn", j(&[home, ".yarn", "berry", "cache"])));
    out.push(("pnpm", if win { j(&[&local, "pnpm", "store"]) } else if mac { j(&[home, "Library", "pnpm", "store"]) } else { j(&[home, ".local", "share", "pnpm", "store"]) }));
    let pub_cache = get("PUB_CACHE").unwrap_or_else(|| if win { j(&[&local, "Pub", "Cache"]) } else { j(&[home, ".pub-cache"]) });
    out.push(("pub", j(&[&pub_cache, "hosted"])));
    let gradle = get("GRADLE_USER_HOME").unwrap_or_else(|| j(&[home, ".gradle"]));
    out.push(("gradle", j(&[&gradle, "caches"])));
    let cargo = get("CARGO_HOME").unwrap_or_else(|| j(&[home, ".cargo"]));
    out.push(("cargo", j(&[&cargo, "registry", "cache"])));
    out.push(("pip", if win { j(&[&local, "pip", "Cache"]) } else if mac { j(&[&lc, "pip"]) } else { j(&[&xdg, "pip"]) }));
    if mac {
        out.push(("cocoapods", j(&[&lc, "CocoaPods"])));
    }
    out
}

pub fn real_dir(p: &str) -> Option<String> {
    let real = std::fs::canonicalize(p).ok()?;
    let s = guard::plain_canonical(&real.to_string_lossy(), Plat::host())?;
    let m = lstat(&s)?;
    (m.is_dir() && !is_link(&m)).then_some(s)
}

pub fn scan_cache(ctx: &Ctx) {
    let mut seen = HashSet::new();
    for (kind, spot) in cache_spots(&ctx.home, ctx.plat, ctx.env) {
        if ctx.aborted() {
            break;
        }
        let Some(real) = real_dir(&spot) else { continue };
        let g = GuardContext { home: ctx.home.clone(), keep: ctx.keep.clone(), roots: vec![real.clone()], volumes: Vec::new() };
        if guard::check_deletable(&real, &g, ctx.plat).is_some() || ctx.keep.iter().any(|k| !k.is_empty() && guard::is_under(&real, k, ctx.plat)) {
            continue;
        }
        let key = if ctx.plat == Plat::Linux { real.clone() } else { real.to_lowercase() };
        if !seen.insert(key) {
            continue;
        }
        ctx.emit(Item::new(&real, ctx.size(&real), "dev", "cache").kind(kind));
    }
}
