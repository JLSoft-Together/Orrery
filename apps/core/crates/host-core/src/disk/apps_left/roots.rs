use super::*;

pub fn windows_roots(appdata: Option<String>, local: Option<String>, program_data: Option<String>) -> Vec<Root> {
    let mut out = Vec::new();
    if let Some(a) = appdata.filter(|s| !s.is_empty()) {
        out.push(Root { base: "appdata", dir: a, files: false });
    }
    if let Some(l) = local.filter(|s| !s.is_empty()) {
        out.push(Root { base: "localappdata", dir: l.clone(), files: false });
        out.push(Root { base: "localappdata", dir: guard::join(&l, "Programs", Plat::Win), files: false });
    }
    if let Some(p) = program_data.filter(|s| !s.is_empty()) {
        out.push(Root { base: "programdata", dir: p, files: false });
    }
    out
}

pub fn mac_roots(home: &str) -> Vec<Root> {
    let lib = format!("{}/Library", home.trim_end_matches('/'));
    [("support", "Application Support", false), ("caches", "Caches", false), ("preferences", "Preferences", true), ("containers", "Containers", false), ("savedState", "Saved Application State", false), ("logs", "Logs", false)]
        .into_iter()
        .map(|(base, sub, files)| Root { base, dir: format!("{lib}/{sub}"), files })
        .collect()
}

pub fn dir_size(p: &Path, deadline: std::time::Instant) -> Option<u64> {
    if std::time::Instant::now() > deadline {
        return None;
    }
    let mut total = 0u64;
    for e in std::fs::read_dir(p).ok()?.flatten() {
        let Ok(m) = e.path().symlink_metadata() else { continue };
        if m.file_type().is_symlink() {
            continue;
        }
        total += if m.is_dir() { dir_size(&e.path(), deadline)? } else { m.len() };
    }
    Some(total)
}

pub(super) fn decode_xml(s: &str) -> String {
    static R: OnceLock<Regex> = OnceLock::new();
    let s = s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'");
    let s = re(&R, r"(?i)&#(x[0-9a-f]+|[0-9]+);").replace_all(&s, |c: &regex::Captures| {
        let t = &c[1];
        let n = if let Some(h) = t.strip_prefix(['x', 'X']) { u32::from_str_radix(h, 16).ok() } else { t.parse().ok() };
        n.and_then(char::from_u32).map(String::from).unwrap_or_default()
    });
    s.replace("&amp;", "&")
}

pub fn parse_plist_strings(xml: &str) -> HashMap<String, String> {
    static BODY: OnceLock<Regex> = OnceLock::new();
    static TOK: OnceLock<Regex> = OnceLock::new();
    let mut out = HashMap::new();
    let Some(body) = re(&BODY, r"<plist[^>]*>\s*<dict>([\s\S]*)</dict>\s*</plist>").captures(xml).and_then(|c| c.get(1)) else { return out };
    let mut depth: i32 = 0;
    for m in re(&TOK, r"<(/?)(dict|array)\b[^>]*?(/?)>|<key>([^<]*)</key>\s*<string>([^<]*)</string>|<key>[^<]*</key>").captures_iter(body.as_str()) {
        if m.get(2).is_some() {
            if m.get(3).is_some_and(|x| x.as_str() == "/") {
                continue;
            }
            depth += if m.get(1).is_some_and(|x| x.as_str() == "/") { -1 } else { 1 };
            continue;
        }
        if depth == 0 {
            if let (Some(k), Some(v)) = (m.get(4), m.get(5)) {
                out.insert(decode_xml(k.as_str().trim()), decode_xml(v.as_str().trim()));
            }
        }
    }
    out
}

pub(super) fn run(file: &str, args: &[&str], max: Duration) -> Option<String> {
    let mut child = hidden(Command::new(file).args(args).env("LC_ALL", "C").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = std::io::Read::read_to_end(&mut out, &mut s);
        s
    });
    let ok = wait_with_timeout(&mut child, max).is_some_and(|s| s.success());
    let bytes = reader.join().ok()?;
    ok.then(|| String::from_utf8_lossy(&bytes).into_owned())
}

pub(super) fn read_plist(file: &str) -> HashMap<String, String> {
    let Ok(buf) = std::fs::read(file) else { return HashMap::new() };
    if !buf.starts_with(b"bplist") {
        return parse_plist_strings(&String::from_utf8_lossy(&buf));
    }
    run("/usr/bin/plutil", &["-convert", "xml1", "-o", "-", file], Duration::from_secs(15)).map(|x| parse_plist_strings(&x)).unwrap_or_default()
}

pub fn blocked_mac(app_path: &str, bundle: Option<&str>, self_bundle: Option<&str>) -> Option<&'static str> {
    let n = |p: &str| guard::normalize(p, Plat::Mac);
    if self_bundle.is_some_and(|s| n(s) == n(app_path)) || bundle == Some("dev.ccm.monitor") {
        return Some("self");
    }
    if app_path.starts_with("/System/") || bundle.is_some_and(|b| b.to_lowercase().starts_with("com.apple.")) {
        return Some("system");
    }
    None
}

pub fn last_used_of(text: Option<&str>, count: usize) -> Vec<Option<f64>> {
    let parts: Vec<&str> = text.map(|t| t.split('\0').collect()).unwrap_or_default();
    (0..count)
        .map(|i| {
            let v = parts.get(i)?.trim();
            if v.is_empty() || v == "(null)" {
                return None;
            }
            parse_mdls_date(v)
        })
        .collect()
}

pub(super) fn parse_mdls_date(v: &str) -> Option<f64> {
    let b = v.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let num = |a: usize, z: usize| v.get(a..z)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, s) = (num(0, 4)?, num(5, 7)?, num(8, 10)?, num(11, 13)?, num(14, 16)?, num(17, 19)?);
    let off = match v.get(19..).map(str::trim) {
        Some(z) if z.len() == 5 && (z.starts_with('+') || z.starts_with('-')) => {
            let sign = if z.starts_with('-') { -1 } else { 1 };
            sign * (z[1..3].parse::<i64>().ok()? * 60 + z[3..5].parse::<i64>().ok()?)
        }
        _ => 0,
    };
    let days = {
        let yy = if mo <= 2 { y - 1 } else { y };
        let era = yy.div_euclid(400);
        let yoe = yy - era * 400;
        let mp = (mo + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    };
    Some(((days * 86_400 + h * 3600 + mi * 60 + s - off * 60) * 1000) as f64)
}

pub(super) fn du_bytes(dir: &str) -> Option<f64> {
    let out = run("/usr/bin/du", &["-sk", dir], Duration::from_secs(20))?;
    let kb: f64 = out.split_whitespace().next()?.parse().ok()?;
    Some(kb * 1024.0)
}

pub type SizeMap = HashMap<String, Option<f64>>;

pub fn read_mac_apps(roots: &[String], self_bundle: Option<&str>, index: &dyn Fn(&[String]) -> Option<SizeMap>) -> Vec<App> {
    let mut found: Vec<(String, &'static str)> = Vec::new();
    for (i, root) in roots.iter().enumerate() {
        for e in read_entries(root) {
            if e.dir && e.name.ends_with(".app") {
                found.push((format!("{}/{}", root.trim_end_matches('/'), e.name), if i == 0 { "machine" } else { "user" }));
            }
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    let paths: Vec<String> = found.iter().map(|f| f.0.clone()).collect();
    let sizes = index(&paths);
    let mut mdls_args: Vec<&str> = vec!["-name", "kMDItemLastUsedDate", "-raw"];
    mdls_args.extend(paths.iter().map(String::as_str));
    let used = last_used_of(run("/usr/bin/mdls", &mdls_args, Duration::from_secs(15)).as_deref(), found.len());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<App>>> = (0..found.len()).map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..found.len().min(4) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some((p, scope)) = found.get(i) else { break };
                let meta = std::fs::metadata(p).ok();
                let info = read_plist(&format!("{p}/Contents/Info.plist"));
                let pick = |keys: &[&str]| keys.iter().find_map(|k| info.get(*k).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()));
                let bundle = pick(&["CFBundleIdentifier"]);
                let from_index = sizes.as_ref().and_then(|s| s.get(p).copied().flatten());
                let size = from_index.or_else(|| du_bytes(p));
                let base = p.rsplit('/').next().unwrap_or(p).trim_end_matches(".app").to_owned();
                let installed = meta.and_then(|m| m.created().or_else(|_| m.modified()).ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as f64);
                *crate::sync::lock(&slots[i]) = Some(App {
                    id: p.clone(),
                    name: pick(&["CFBundleDisplayName", "CFBundleName"]).unwrap_or(base),
                    publisher: None,
                    version: pick(&["CFBundleShortVersionString", "CFBundleVersion"]),
                    installed_at: installed,
                    size,
                    size_from: if from_index.is_some() { Some("index") } else if size.is_some() { Some("du") } else { None },
                    location: Some(p.clone()),
                    source: "bundle",
                    scope,
                    arch: None,
                    blocked: blocked_mac(p, bundle.as_deref(), self_bundle),
                    bundle_id: bundle,
                    last_used: used.get(i).copied().flatten(),
                    uninstall: None,
                });
            });
        }
    });
    slots.into_iter().filter_map(|s| s.into_inner().ok().flatten()).collect()
}
