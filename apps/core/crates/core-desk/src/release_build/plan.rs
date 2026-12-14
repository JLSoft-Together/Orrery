use regex::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;

pub const BUILD_TIMEOUT_MS: u64 = 45 * 60 * 1000;
pub const OUTPUT_SLACK_MS: f64 = 2_000.0;
pub const CAPTION_MAX: usize = 1000;

#[derive(Debug, Clone, PartialEq)]
pub enum KeyFact {
    NotUsed,
    PropsMissing(String),
    StoreKeyMissing(String),
    StoreMissing(String),
    Found(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Variant {
    Release,
    NoAds,
}

impl Variant {
    pub fn parse(v: &str) -> Option<Variant> {
        match v {
            "release" => Some(Variant::Release),
            "noAds" => Some(Variant::NoAds),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Variant::Release => "release",
            Variant::NoAds => "noAds",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Artifact {
    Apk,
    Aab,
}

impl Artifact {
    pub fn parse(v: &str) -> Option<Artifact> {
        match v {
            "apk" => Some(Artifact::Apk),
            "aab" => Some(Artifact::Aab),
            _ => None,
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Artifact::Apk => "apk",
            Artifact::Aab => "aab",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Limits {
    pub threads: Option<u32>,
    pub mem_mb: Option<u32>,
}

impl Limits {
    pub fn from_env(threads: Option<&str>, mem: Option<&str>) -> Limits {
        let num = |v: Option<&str>| v.and_then(|s| s.trim().parse::<u32>().ok()).filter(|n| *n > 0);
        Limits { threads: num(threads).map(|n| n.min(64)), mem_mb: num(mem).map(|n| n.clamp(512, 65_536)) }
    }
}

fn row(id: &str, status: &str, detail: &str, file: &Value, line: &Value, params: Value) -> Value {
    json!({"id": id, "status": status, "detail": detail, "file": file, "line": line, "params": params})
}

fn by_rule<'a>(findings: &'a [Value], rule: &str) -> Vec<&'a Value> {
    findings.iter().filter(|f| f["rule"] == json!(rule)).collect()
}

fn from_finding(id: &str, f: &Value, status: &str, detail: &str) -> Value {
    row(id, status, detail, &f["file"], &f["line"], f.get("params").cloned().unwrap_or(json!({})))
}

pub fn keystore_row(findings: &[Value], key: &KeyFact) -> Value {
    let signing = by_rule(findings, "signing").into_iter().next();
    let none = json!(null);
    let (sfile, sline) = signing.map(|s| (s["file"].clone(), s["line"].clone())).unwrap_or((none.clone(), none.clone()));
    let sdetail = signing.and_then(|s| s["detail"].as_str()).unwrap_or("none");
    let sstatus = signing.and_then(|s| s["status"].as_str()).unwrap_or("warn");
    match key {
        KeyFact::PropsMissing(f) => return row("keystore", "fail", "propsMissing", &json!(f), &none, json!({})),
        KeyFact::StoreKeyMissing(f) => return row("keystore", "fail", "storeKeyMissing", &json!(f), &none, json!({})),
        KeyFact::StoreMissing(f) => return row("keystore", "fail", "storeMissing", &json!(f), &none, json!({})),
        _ => {}
    }
    match (sstatus, sdetail, key) {
        (_, "debugKey", _) => row("keystore", "fail", "debugKey", &sfile, &sline, json!({})),
        (_, "none", _) => row("keystore", "fail", "none", &sfile, &sline, json!({})),
        ("ok", _, KeyFact::Found(store)) => row("keystore", "ok", "found", &sfile, &sline, json!({"store": store})),
        ("ok", _, _) => row("keystore", "warn", "unverified", &sfile, &sline, json!({})),
        (_, _, KeyFact::Found(store)) => row("keystore", "ok", "found", &sfile, &sline, json!({"store": store})),
        _ => row("keystore", "warn", "unverified", &sfile, &sline, json!({})),
    }
}

pub fn firebase_row(findings: &[Value]) -> Value {
    match by_rule(findings, "firebase").into_iter().next() {
        None => row("googleServices", "ok", "notUsed", &json!(null), &json!(null), json!({})),
        Some(f) => match f["detail"].as_str().unwrap_or("") {
            "paired" => from_finding("googleServices", f, "ok", "paired"),
            "noJson" => from_finding("googleServices", f, "fail", "noJson"),
            _ => from_finding("googleServices", f, "warn", "noPlugin"),
        },
    }
}

pub fn admob_row(findings: &[Value]) -> Value {
    let hits = by_rule(findings, "admob-test");
    if let Some(f) = hits.iter().find(|f| f["status"] == json!("fail")) {
        return from_finding("admobTest", f, "fail", "release");
    }
    if let Some(f) = hits.first() {
        return from_finding("admobTest", f, "warn", "guarded");
    }
    row("admobTest", "ok", "none", &json!(null), &json!(null), json!({}))
}

pub fn version_row(findings: &[Value]) -> Value {
    let code = by_rule(findings, "version-code").into_iter().next();
    let name = by_rule(findings, "version-name").into_iter().next();
    let mut params = code.and_then(|c| c.get("params").cloned()).unwrap_or(json!({}));
    if let Some(n) = name.and_then(|n| n["params"]["name"].as_str()) {
        params["name"] = json!(n);
    }
    let Some(c) = code else { return row("version", "fail", "missing", &json!(null), &json!(null), params) };
    let detail = c["detail"].as_str().unwrap_or("");
    let status = match c["status"].as_str().unwrap_or("") {
        "ok" => "ok",
        "fail" => "fail",
        _ => "warn",
    };
    row("version", status, detail, &c["file"], &c["line"], params)
}

pub fn preflight(findings: &[Value], key: &KeyFact) -> Vec<Value> {
    vec![keystore_row(findings, key), firebase_row(findings), admob_row(findings), version_row(findings)]
}

pub fn is_green(rows: &[Value]) -> bool {
    !rows.is_empty() && rows.iter().all(|r| matches!(r["status"].as_str(), Some("ok") | Some("warn")))
}

fn define_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r#"bool\.fromEnvironment\(\s*['"]([A-Za-z0-9_]*[Nn][Oo]_?[Aa][Dd][Ss][A-Za-z0-9_]*)['"]"#).expect("regex"))
}

pub fn noads_define(source: &str) -> Option<String> {
    define_re().captures(source).map(|c| c[1].to_string())
}

fn flavor_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r#"(?m)(?:(?:create|register|maybeCreate)\(\s*["']|^\s*)([nN]o_?[aA]ds[A-Za-z0-9_]*)["']?\s*\)?\s*\{"#).expect("regex"))
}

pub fn noads_flavor(gradle: &str) -> Option<String> {
    let at = gradle.find("productFlavors")?;
    flavor_re().captures(&gradle[at..]).map(|c| c[1].to_string())
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn gradle_task(module: &str, artifact: Artifact, flavor: Option<&str>) -> String {
    let verb = match artifact {
        Artifact::Apk => "assemble",
        Artifact::Aab => "bundle",
    };
    let prefix = if module.starts_with(':') && module != ":" { format!("{module}:") } else { String::new() };
    format!("{prefix}{verb}{}Release", flavor.map(cap).unwrap_or_default())
}

pub fn android_args(module: &str, artifact: Artifact, flavor: Option<&str>, limits: &Limits) -> Vec<String> {
    let mut out = vec![gradle_task(module, artifact, flavor), "--console=plain".to_string()];
    if let Some(n) = limits.threads {
        out.push(format!("--max-workers={n}"));
    }
    if let Some(mb) = limits.mem_mb {
        out.push(format!("-Dorg.gradle.jvmargs=-Xmx{mb}m"));
    }
    out
}

pub fn flutter_args(artifact: Artifact, define: Option<&str>) -> Vec<String> {
    let target = match artifact {
        Artifact::Apk => "apk",
        Artifact::Aab => "appbundle",
    };
    let mut out = vec!["build".to_string(), target.to_string(), "--release".to_string()];
    if let Some(d) = define {
        out.push(format!("--dart-define={d}=true"));
    }
    out
}

pub fn pick_output(cands: &[(String, f64)], artifact: Artifact, since_ms: f64, flavor: Option<&str>) -> Option<String> {
    let ext = format!(".{}", artifact.ext());
    let mut list: Vec<&(String, f64)> = cands.iter().filter(|(p, m)| p.to_ascii_lowercase().ends_with(&ext) && *m + OUTPUT_SLACK_MS >= since_ms).collect();
    let score = |p: &str| {
        let l = p.replace('\\', "/").to_ascii_lowercase();
        let rel = l.contains("release") as u8;
        let fl = flavor.is_none_or(|f| l.contains(&f.to_ascii_lowercase())) as u8;
        (fl, rel)
    };
    list.sort_by(|a, b| score(&b.0).cmp(&score(&a.0)).then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)));
    list.first().map(|c| c.0.clone())
}

pub fn previous_entry<'a>(history: &'a [Value], key: &str, kind: &str, app: Option<&str>) -> Option<&'a Value> {
    history.iter().rev().filter(|e| e["key"].as_str() != Some(key)).find(|e| {
        e["kind"].as_str() == Some(kind) && app.is_none_or(|a| e["applicationId"].as_str().is_none_or(|x| x == a))
    })
}

pub fn size_delta(prev: Option<u64>, now: u64) -> Option<i64> {
    prev.map(|p| now as i64 - p as i64)
}

pub fn clean_caption(text: &str) -> String {
    let cleaned: String = text.chars().filter(|c| *c == '\n' || !c.is_control()).collect();
    cleaned.chars().take(CAPTION_MAX).collect()
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
