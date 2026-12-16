use super::*;

pub(super) fn push(ctx: &Ctx, mut item: Item) {
    if ctx.aborted() {
        return;
    }
    item.size = if item.file { lstat(&item.path).map_or(0, |m| m.len()) } else { ctx.size(&item.path) };
    item.group = "dev";
    ctx.emit(item);
}

pub(super) fn image_key(s: &str) -> String {
    let n = s.replace('\\', "/");
    let n = match n.find("system-images/") {
        Some(i) => n[i + 14..].to_owned(),
        None => n,
    };
    n.trim_end_matches('/').to_lowercase()
}

pub fn avd_images(avd_home: &str) -> (HashSet<String>, bool) {
    let mut used = HashSet::new();
    let Ok(rd) = std::fs::read_dir(avd_home) else { return (used, false) };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if !n.ends_with(".avd") {
            continue;
        }
        let Some(text) = read_small(&join(&join(avd_home, &n), "config.ini")) else { continue };
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("image.sysdir.") else { continue };
            let digits = rest.chars().take_while(char::is_ascii_digit).count();
            if digits == 0 {
                continue;
            }
            let Some(v) = rest[digits..].trim_start().strip_prefix('=') else { continue };
            let v = v.trim();
            if !v.is_empty() {
                used.insert(image_key(v));
            }
        }
    }
    (used, true)
}

pub(super) fn dev_item(path: &str, category: &str, kind: &str, detail: &str, mtime: f64) -> Item {
    let mut it = Item::new(path, 0, "dev", category).kind(kind);
    it.detail = Some(detail.to_owned());
    it.last_touched = Some(mtime);
    it
}

pub fn scan_sdk(ctx: &Ctx) {
    let Some(sdk) = ctx.sdk else { return };
    let Some(root_raw) = &sdk.sdk_root else { return };
    let Some(root) = real_dir(root_raw) else {
        ctx.set_note("noSdk");
        return;
    };
    let u = android_use(&ctx.roots);
    let platforms: Vec<Sub> = subdirs(&join(&root, "platforms")).into_iter().filter(|d| d.name.starts_with("android-")).collect();
    let level = |d: &Sub| d.name[8..].parse::<u32>().ok().filter(|_| d.name[8..].chars().all(|c| c.is_ascii_digit()));
    let newest = platforms.iter().filter_map(level).max();
    for d in &platforms {
        let lv = level(d);
        if lv.is_some_and(|l| Some(l) == newest || u.compile.contains(&l)) {
            continue;
        }
        let mut it = dev_item(&d.path, "sdk", "platform", &d.name, d.mtime);
        it.restore = Some(format!("sdkmanager \"platforms;{}\"", d.name));
        it.hold = u.compile_unsure || lv.is_none();
        push(ctx, it);
    }
    let tools = subdirs(&join(&root, "build-tools"));
    let mut names: Vec<String> = tools.iter().map(|d| d.name.clone()).collect();
    names.sort_by(|a, b| version_cmp(a, b));
    let top = names.pop();
    for d in &tools {
        if Some(&d.name) == top.as_ref() || u.tools.contains(&d.name) {
            continue;
        }
        let mut it = dev_item(&d.path, "sdk", "buildTools", &d.name, d.mtime);
        it.restore = Some(format!("sdkmanager \"build-tools;{}\"", d.name));
        it.hold = u.tools_unsure;
        push(ctx, it);
    }
    let (used, readable) = avd_images(&sdk.avd_home);
    for api in subdirs(&join(&root, "system-images")) {
        for tag in subdirs(&api.path) {
            for abi in subdirs(&tag.path) {
                let key = format!("{}/{}/{}", api.name, tag.name, abi.name).to_lowercase();
                if used.contains(&key) {
                    continue;
                }
                let detail = format!("{};{};{}", api.name, tag.name, abi.name);
                let mut it = dev_item(&abi.path, "sdk", "sysImage", &detail, abi.mtime);
                it.restore = Some(format!("sdkmanager \"system-images;{detail}\""));
                it.hold = !readable;
                push(ctx, it);
            }
        }
    }
}

pub fn avd_running(name: &str, procs: &[ProcInfo]) -> bool {
    let n = name.to_lowercase();
    procs.iter().any(|p| {
        let base = p.name.strip_suffix(".exe").unwrap_or(&p.name);
        if !(base.starts_with("emulator") || base.starts_with("qemu-system")) {
            return false;
        }
        let c = format!(" {} ", p.cmd.to_lowercase());
        c.contains(&format!(" @{n} ")) || c.contains(&format!(" -avd {n} ")) || c.contains(&format!("\"@{n}\""))
    })
}

pub(super) fn newest_inside(dir: &str) -> f64 {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0.0 };
    rd.flatten().filter_map(|e| lstat(&join(dir, &e.file_name().to_string_lossy())).map(|m| mtime_ms(&m))).fold(0.0, f64::max)
}

pub(super) fn has_lock(dir: &str) -> bool {
    names_of(dir).iter().any(|n| n.ends_with(".lock"))
}

pub fn avd_busy(item: &Item, sdk: &SdkDeps) -> bool {
    let plat = Plat::host();
    let base = guard::base_name(&item.path, plat);
    let ini = item.kind.as_deref() == Some("avdIni");
    let strip = |s: &str, suf: &str| if s.to_lowercase().ends_with(suf) { s[..s.len() - suf.len()].to_owned() } else { s.to_owned() };
    let name = if ini { strip(&base, ".ini") } else { strip(&base, ".avd") };
    let dir = if ini { join(&guard::parent(&item.path, plat), &format!("{name}.avd")) } else { item.path.clone() };
    has_lock(&dir) || avd_running(&name, &(sdk.procs)())
}

pub fn scan_avd(ctx: &Ctx) {
    let Some(sdk) = ctx.sdk else { return };
    let Some(home) = real_dir(&sdk.avd_home) else { return };
    let procs = (sdk.procs)();
    for d in subdirs(&home) {
        if !d.name.ends_with(".avd") {
            continue;
        }
        let name = d.name[..d.name.len() - 4].to_owned();
        let running = has_lock(&d.path) || avd_running(&name, &procs);
        let last = Some(newest_inside(&d.path)).filter(|v| *v > 0.0).unwrap_or(d.mtime);
        let mut it = dev_item(&d.path, "avd", "avd", &name, last);
        it.restore = Some("Android Studio > Device Manager".into());
        it.hold = true;
        if running {
            it.locked = Some("app");
        }
        push(ctx, it);
        let ini = join(&home, &format!("{name}.ini"));
        if lstat(&ini).is_some_and(|m| m.is_file()) {
            let mut it = dev_item(&ini, "avd", "avdIni", &format!("{name}.ini"), last);
            it.file = true;
            it.hold = true;
            if running {
                it.locked = Some("app");
            }
            push(ctx, it);
        }
    }
}

pub fn scan_gradle_dists(ctx: &Ctx) {
    let Some(sdk) = ctx.sdk else { return };
    let Some(home) = real_dir(&sdk.gradle_home) else { return };
    let dists: Vec<Sub> = subdirs(&join(&join(&home, "wrapper"), "dists")).into_iter().filter(|d| d.name.starts_with("gradle-") && (d.name.ends_with("-bin") || d.name.ends_with("-all")) && d.name.len() > 11).collect();
    if dists.is_empty() {
        return;
    }
    let u = android_use(&ctx.roots);
    let ver = |n: &str| n.strip_prefix("gradle-").unwrap_or(n).strip_suffix("-bin").or_else(|| n.strip_prefix("gradle-").unwrap_or(n).strip_suffix("-all")).unwrap_or(n).to_owned();
    let mut vs: Vec<String> = dists.iter().map(|d| ver(&d.name)).collect();
    vs.sort_by(|a, b| version_cmp(a, b));
    let top = vs.pop();
    for d in &dists {
        if Some(ver(&d.name)) == top || u.gradle.contains(&d.name) {
            continue;
        }
        let mut it = dev_item(&d.path, "gradle_dists", "gradleDist", &d.name, d.mtime);
        it.restore = Some("./gradlew --version".into());
        it.hold = u.gradle_unsure;
        push(ctx, it);
    }
}

pub fn parse_simctl_unavailable(json: Option<&str>) -> Vec<String> {
    let Some(v) = json.and_then(|t| serde_json::from_str::<Value>(t).ok()) else { return Vec::new() };
    let mut out = Vec::new();
    for list in v["devices"].as_object().into_iter().flat_map(|o| o.values()) {
        for d in list.as_array().into_iter().flatten() {
            if d["isAvailable"] == Value::Bool(false) {
                if let Some(p) = d["dataPath"].as_str() {
                    out.push(p.to_owned());
                }
            }
        }
    }
    out
}

pub(super) fn ios_ver(n: &str) -> String {
    let chars: Vec<char> = n.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if c.is_ascii_digit() {
            let mut end = i;
            while end < chars.len() && (chars[end].is_ascii_digit() || (chars[end] == '.' && chars.get(end + 1).is_some_and(char::is_ascii_digit))) {
                end += 1;
            }
            return chars[i..end].iter().collect();
        }
        if !(c.is_alphanumeric() || *c == '_' || *c == ' ') {
            break;
        }
    }
    n.to_owned()
}

pub fn scan_ios(ctx: &Ctx) {
    let Some(sdk) = ctx.sdk else { return };
    for fam in ["iOS DeviceSupport", "watchOS DeviceSupport", "tvOS DeviceSupport"] {
        let list = subdirs(&join(&sdk.xcode_base, fam));
        let mut names: Vec<String> = list.iter().map(|d| d.name.clone()).collect();
        names.sort_by(|a, b| version_cmp(&ios_ver(a), &ios_ver(b)));
        let top = names.pop();
        for d in &list {
            if Some(&d.name) == top.as_ref() {
                continue;
            }
            let mut it = dev_item(&d.path, "ios", "deviceSupport", &d.name, d.mtime);
            it.restore = Some("Xcode > Window > Devices and Simulators".into());
            push(ctx, it);
        }
    }
    let Some(sim) = &sdk.simctl else { return };
    if ctx.aborted() {
        return;
    }
    let args: Vec<String> = ["simctl", "list", "devices", "unavailable", "-j"].iter().map(|s| s.to_string()).collect();
    let dirs = parse_simctl_unavailable(sim(&args).as_deref());
    if dirs.is_empty() {
        return;
    }
    let size = dirs.iter().map(|d| ctx.size(d)).sum();
    let mut it = Item::new("simctl:unavailable", size, "dev", "ios").kind("simUnavailable");
    it.action = Some("command");
    it.files = Some(dirs.len() as u64);
    it.restore = Some("xcrun simctl delete unavailable".into());
    ctx.emit(it);
}
