use super::*;

pub struct BrowserSpot {
    pub id: &'static str,
    pub name: &'static str,
    pub bases: Vec<String>,
    pub caches: &'static [&'static str],
    pub procs: &'static [&'static str],
}

pub const CHROMIUM_CACHES: [&str; 3] = ["Cache", "Code Cache", "GPUCache"];
pub const FIREFOX_CACHES: [&str; 1] = ["cache2"];

pub fn browser_spots(r: &SysRoots) -> Vec<BrowserSpot> {
    if r.plat == Plat::Win {
        return vec![
            BrowserSpot { id: "chrome", name: "Chrome", bases: vec![j(r, &[&r.local, "Google", "Chrome", "User Data"])], caches: &CHROMIUM_CACHES, procs: &["chrome.exe"] },
            BrowserSpot { id: "edge", name: "Edge", bases: vec![j(r, &[&r.local, "Microsoft", "Edge", "User Data"])], caches: &CHROMIUM_CACHES, procs: &["msedge.exe"] },
            BrowserSpot { id: "brave", name: "Brave", bases: vec![j(r, &[&r.local, "BraveSoftware", "Brave-Browser", "User Data"])], caches: &CHROMIUM_CACHES, procs: &["brave.exe"] },
            BrowserSpot { id: "firefox", name: "Firefox", bases: vec![j(r, &[&r.local, "Mozilla", "Firefox", "Profiles"])], caches: &FIREFOX_CACHES, procs: &["firefox.exe"] },
        ];
    }
    if r.plat != Plat::Mac {
        return Vec::new();
    }
    let lc = j(r, &[&r.home, "Library", "Caches"]);
    let support = j(r, &[&r.home, "Library", "Application Support"]);
    vec![
        BrowserSpot { id: "chrome", name: "Chrome", bases: vec![j(r, &[&lc, "Google", "Chrome"]), j(r, &[&support, "Google", "Chrome"])], caches: &CHROMIUM_CACHES, procs: &["google chrome"] },
        BrowserSpot { id: "edge", name: "Edge", bases: vec![j(r, &[&lc, "Microsoft Edge"]), j(r, &[&support, "Microsoft Edge"])], caches: &CHROMIUM_CACHES, procs: &["microsoft edge"] },
        BrowserSpot { id: "brave", name: "Brave", bases: vec![j(r, &[&lc, "BraveSoftware", "Brave-Browser"]), j(r, &[&support, "BraveSoftware", "Brave-Browser"])], caches: &CHROMIUM_CACHES, procs: &["brave browser"] },
        BrowserSpot { id: "firefox", name: "Firefox", bases: vec![j(r, &[&lc, "Firefox", "Profiles"])], caches: &FIREFOX_CACHES, procs: &["firefox"] },
    ]
}

pub fn proc_name(p: &str) -> String {
    p.replace('\\', "/").rsplit('/').next().unwrap_or("").to_lowercase()
}

pub fn running_browsers(s: &SysDeps) -> HashSet<&'static str> {
    let names: HashSet<String> = s.io.procs().iter().map(|p| proc_name(p)).collect();
    browser_spots(&s.roots).into_iter().filter(|b| b.procs.iter().any(|p| names.contains(*p))).map(|b| b.id).collect()
}

pub fn browser_cache_ok(p: &str, spot: &BrowserSpot, r: &SysRoots) -> bool {
    if !spot.caches.contains(&guard::base_name(p, r.plat).as_str()) {
        return false;
    }
    let profile = guard::parent(p, r.plat);
    let up = guard::parent(&profile, r.plat).to_lowercase();
    spot.bases.iter().any(|b| guard::normalize(b, r.plat).to_lowercase() == up)
}

pub fn scan_browser(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let running = running_browsers(s);
    for spot in browser_spots(&s.roots) {
        for base in &spot.bases {
            let Ok(rd) = std::fs::read_dir(base) else { continue };
            for prof in rd.flatten() {
                if ctx.aborted() {
                    return;
                }
                let Ok(ft) = prof.file_type() else { continue };
                if !ft.is_dir() || ft.is_symlink() {
                    continue;
                }
                let pname = prof.file_name().to_string_lossy().into_owned();
                for c in spot.caches {
                    let p = j(&s.roots, &[base, &pname, c]);
                    if !is_dir(&p) || !browser_cache_ok(&p, &spot, &s.roots) || is_forbidden(&p, &s.roots, &[]) {
                        continue;
                    }
                    let mut it = Item::new(&p, ctx.size(&p), "system", "browser").kind(spot.id);
                    it.detail = Some(format!("{}, {}, {}", spot.name, pname, c));
                    if running.contains(spot.id) {
                        it.locked = Some("browser");
                    }
                    ctx.emit(it);
                }
            }
        }
    }
}

pub fn scan_crash(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    if r.plat == Plat::Win {
        files_item(ctx, s, "crash", "crashDumps", &j(r, &[&r.local, "CrashDumps"]), &rule(0.0));
        if !ctx.aborted() {
            admin_item(ctx, "crash", "minidump", &j(r, &[&r.windir, "Minidump"]));
        }
        return;
    }
    files_item(ctx, s, "crash", "diagnostic", &j(r, &[&r.home, "Library", "Logs", "DiagnosticReports"]), &rule(0.0));
}

pub(super) fn not_diag(name: &str, _file: bool) -> bool {
    name != "DiagnosticReports"
}

pub fn scan_logs(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    if r.plat == Plat::Win {
        let wer = |base: &str, n: &str| j(r, &[base, "Microsoft", "Windows", "WER", n]);
        files_item(ctx, s, "logs", "werArchive", &wer(&r.local, "ReportArchive"), &rule(0.0));
        if !ctx.aborted() {
            files_item(ctx, s, "logs", "werQueue", &wer(&r.local, "ReportQueue"), &rule(0.0));
        }
        if !ctx.aborted() {
            admin_item(ctx, "logs", "werArchiveAll", &wer(&r.program_data, "ReportArchive"));
        }
        if !ctx.aborted() {
            admin_item(ctx, "logs", "werQueueAll", &wer(&r.program_data, "ReportQueue"));
        }
        return;
    }
    files_item(ctx, s, "logs", "userLogs", &j(r, &[&r.home, "Library", "Logs"]), &Rule { older_ms: LOG_AGE_MS, files_only: false, matcher: Some(not_diag) });
}

pub(super) fn thumbcache(name: &str, _file: bool) -> bool {
    let n = name.to_lowercase();
    n.starts_with("thumbcache_") && n.ends_with(".db")
}

pub fn scan_thumbs(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    files_item(ctx, s, "thumbs", "thumbcache", &j(r, &[&r.local, "Microsoft", "Windows", "Explorer"]), &Rule { older_ms: 0.0, files_only: true, matcher: Some(thumbcache) });
}

pub fn installer_name(name: &str, plat: Plat) -> bool {
    let n = name.to_lowercase();
    if plat == Plat::Mac {
        return n.ends_with(".dmg") || n.ends_with(".pkg");
    }
    if [".exe", ".msi", ".dmg", ".pkg"].iter().any(|e| n.ends_with(e)) {
        return true;
    }
    n.ends_with(".zip") && (n.contains("setup") || n.contains("install"))
}

pub fn scan_installers(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    let Ok(rd) = std::fs::read_dir(&r.downloads) else { return };
    let cutoff = ctx.now - INSTALLER_AGE_MS;
    for e in rd.flatten() {
        if ctx.aborted() {
            break;
        }
        let Ok(ft) = e.file_type() else { continue };
        let name = e.file_name().to_string_lossy().into_owned();
        if !ft.is_file() || ft.is_symlink() || !installer_name(&name, r.plat) {
            continue;
        }
        let p = j(r, &[&r.downloads, &name]);
        if is_forbidden(&p, r, &[]) || !ctx.keep_member(&p) {
            continue;
        }
        let Some(st) = lstat(&p) else { continue };
        if !st.is_file() || mtime_ms(&st) > cutoff {
            continue;
        }
        let mut it = Item::new(&p, st.len(), "system", "installers").kind("installer");
        it.file = true;
        it.last_touched = Some(mtime_ms(&st));
        ctx.emit(it);
    }
}

pub fn bin_place(r: &SysRoots) -> String {
    if let Some(b) = &r.bin {
        return b.clone();
    }
    if r.plat == Plat::Win {
        let b = r.windir.as_bytes();
        let drive = if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' { r.windir[..2].to_owned() } else { "C:".into() };
        return format!("{drive}\\$Recycle.Bin");
    }
    j(r, &[&r.home, ".Trash"])
}

pub fn scan_bin(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    let kind = if r.plat == Plat::Mac { "trash" } else { "recycle" };
    let mut it = Item::new(&bin_place(r), 0, "system", "bin").kind(kind);
    it.action = Some("bin");
    match s.io.bin_size() {
        Some((bytes, count)) => {
            it.size = bytes;
            it.files = Some(count);
        }
        None => {
            it.locked = Some("denied");
            it.unknown = true;
        }
    }
    ctx.emit(it);
}

pub fn scan_update(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    admin_item(ctx, "update", "winUpdate", &j(r, &[&r.windir, "SoftwareDistribution", "Download"]));
    if !ctx.aborted() {
        admin_item(ctx, "update", "delivery", &j(r, &[&r.windir, "ServiceProfiles", "NetworkService", "AppData", "Local", "Microsoft", "Windows", "DeliveryOptimization", "Cache"]));
    }
}

pub(super) const APP_CACHE_SKIP: [&str; 9] = ["google", "microsoft edge", "bravesoftware", "firefox", "yarn", "pip", "cocoapods", "org.swift.swiftpm", "com.apple.dt.xcode"];

pub fn running_apps(s: &SysDeps) -> HashSet<String> {
    let mut out: HashSet<String> = s.io.apps().into_iter().map(|a| a.to_lowercase()).collect();
    out.extend(s.io.procs().iter().map(|p| proc_name(p)));
    out
}

pub fn app_cache_lock(name: &str, running: &HashSet<String>) -> bool {
    let n = name.to_lowercase();
    if running.contains(&n) {
        return true;
    }
    let last = n.rsplit('.').next().unwrap_or(&n).to_owned();
    n.contains('.') && running.contains(&last)
}

pub fn scan_appcache(ctx: &Ctx) {
    let Some(s) = ctx.system else { return };
    let r = &s.roots;
    let base = j(r, &[&r.home, "Library", "Caches"]);
    let running = running_apps(s);
    let Ok(rd) = std::fs::read_dir(&base) else { return };
    for e in rd.flatten() {
        if ctx.aborted() {
            break;
        }
        let Ok(ft) = e.file_type() else { continue };
        if !ft.is_dir() || ft.is_symlink() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let low = name.to_lowercase();
        if low.starts_with("com.apple.") || APP_CACHE_SKIP.contains(&low.as_str()) {
            continue;
        }
        let p = j(r, &[&base, &name]);
        if is_forbidden(&p, r, &[]) {
            continue;
        }
        let mut it = Item::new(&p, ctx.size(&p), "system", "appcache").kind("app");
        it.detail = Some(name.clone());
        if app_cache_lock(&name, &running) {
            it.locked = Some("app");
        }
        ctx.emit(it);
    }
}
