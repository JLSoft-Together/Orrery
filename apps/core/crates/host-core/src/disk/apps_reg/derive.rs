use super::*;

pub(super) fn local_ms(y: i64, m: u32, d: u32) -> Option<f64> {
    let days = days_from_civil(y, m, d);
    let utc = days as f64 * 86_400_000.0;
    let probe = core_desk::telegram::clock::local(utc as i64);
    let shown = days_from_civil(probe.y, probe.mo, probe.d) as f64 * 86_400_000.0 + (probe.h as f64 * 3600.0 + probe.mi as f64 * 60.0 + probe.s as f64) * 1000.0;
    Some(utc - (shown - utc))
}

pub(super) fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn install_date(v: Option<&str>) -> Option<f64> {
    let v = v?;
    if v.len() != 8 || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (y, mo, d): (i64, u32, u32) = (v[..4].parse().ok()?, v[4..6].parse().ok()?, v[6..].parse().ok()?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || y < 1990 {
        return None;
    }
    local_ms(y, mo, d)
}

pub(super) fn clean_location(v: Option<String>, env: &HashMap<String, String>) -> Option<String> {
    let v = v?;
    let t = v.trim();
    let t = if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') { &t[1..t.len() - 1] } else { t };
    let mut p = expand_env(t, env);
    let b = p.as_bytes();
    let drive = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
    if !drive && !p.starts_with("\\\\") {
        return None;
    }
    while p.chars().count() > 3 && (p.ends_with('\\') || p.ends_with('/')) {
        p.pop();
    }
    Some(p)
}

pub(super) const UPDATE_TYPES: [&str; 5] = ["update", "hotfix", "security update", "service pack", "update rollup"];

pub(super) fn kb_suffix(name: &str) -> bool {
    let upper = name.to_uppercase();
    let Some(rest) = upper.strip_suffix(')') else { return false };
    let Some(i) = rest.rfind("(KB") else { return false };
    let digits = &rest[i + 3..];
    digits.len() >= 6 && digits.bytes().all(|b| b.is_ascii_digit())
}

pub fn hidden_entry(values: &HashMap<String, RegValue>) -> bool {
    if n(values.get("systemcomponent")) == Some(1.0) || s(values.get("parentkeyname")).is_some() {
        return true;
    }
    if s(values.get("releasetype")).is_some_and(|r| UPDATE_TYPES.contains(&r.to_lowercase().as_str())) {
        return true;
    }
    let Some(name) = s(values.get("displayname")) else { return true };
    let lower = name.to_lowercase();
    lower.starts_with("update for ") || lower.starts_with("security update for ") || lower.starts_with("hotfix for ") || kb_suffix(&name)
}

pub fn apps_from_keys(keys: &[RegKey], src: &RegSource, env: &HashMap<String, String>) -> Vec<App> {
    let prefix = format!("{}\\", src.key).to_lowercase();
    let mut out = Vec::new();
    for k in keys {
        let lower = k.key.to_lowercase();
        let Some(tail) = lower.strip_prefix(&prefix) else { continue };
        if tail.contains('\\') || hidden_entry(&k.values) {
            continue;
        }
        let est = n(k.values.get("estimatedsize")).filter(|e| *e > 0.0);
        out.push(App {
            id: k.key.clone(),
            name: s(k.values.get("displayname")).unwrap_or_default(),
            publisher: s(k.values.get("publisher")),
            version: s(k.values.get("displayversion")),
            installed_at: install_date(s(k.values.get("installdate")).as_deref()),
            size: est.map(|e| e * 1024.0),
            size_from: est.map(|_| "estimate"),
            location: clean_location(s(k.values.get("installlocation")), env),
            source: "registry",
            scope: src.scope,
            arch: src.arch,
            bundle_id: None,
            last_used: None,
            uninstall: s(k.values.get("uninstallstring")),
            blocked: None,
        });
    }
    out
}

pub(super) fn rank(a: &App) -> u8 {
    (if a.uninstall.is_some() { 0 } else { 4 }) + if a.scope == "machine" { if a.arch == Some("64") { 0 } else { 1 } } else { 2 }
}

pub fn dedupe(apps: Vec<App>) -> Vec<App> {
    let mut order: Vec<String> = Vec::new();
    let mut best: HashMap<String, App> = HashMap::new();
    for a in apps {
        let key = format!("{}|{}|{}", a.name.to_lowercase(), a.version.clone().unwrap_or_default().to_lowercase(), a.publisher.clone().unwrap_or_default().to_lowercase());
        match best.get(&key) {
            Some(prev) if rank(&a) >= rank(prev) => {}
            Some(_) => {
                best.insert(key, a);
            }
            None => {
                order.push(key.clone());
                best.insert(key, a);
            }
        }
    }
    order.into_iter().filter_map(|k| best.remove(&k)).collect()
}

pub fn decode_reg(buf: &[u8]) -> String {
    if buf.len() >= 2 && buf[0] == 0xff && buf[1] == 0xfe {
        return utf16(&buf[2..]);
    }
    String::from_utf8_lossy(buf).into_owned()
}
