use serde_json::Value;

use super::{HttpEnvs, Vars};
use crate::collate::locale_compare;
use crate::js::js_num;

pub fn env_vars(public: Option<&HttpEnvs>, private: Option<&HttpEnvs>, env: Option<&str>) -> Vars {
    let mut out = Vars::new();
    for src in [public, private].into_iter().flatten() {
        if let Some(s) = src.get("$shared") {
            out.extend(s.clone());
        }
    }
    if let Some(e) = env.filter(|e| !e.is_empty()) {
        for src in [public, private].into_iter().flatten() {
            if let Some(s) = src.get(e) {
                out.extend(s.clone());
            }
        }
    }
    out
}

fn json_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), js_num),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

pub fn parse_env_file(text: &str) -> Option<HttpEnvs> {
    let raw: Value = serde_json::from_str(text).ok()?;
    let obj = raw.as_object()?;
    let mut out = HttpEnvs::new();
    for (env, values) in obj {
        let Some(vals) = values.as_object() else { continue };
        out.insert(env.clone(), vals.iter().map(|(k, v)| (k.clone(), json_text(v))).collect());
    }
    Some(out)
}

pub fn env_names(sources: &[Option<&HttpEnvs>]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for s in sources.iter().flatten() {
        for k in s.keys() {
            if !names.contains(k) {
                names.push(k.clone());
            }
        }
    }
    names.retain(|n| n != "$shared");
    names.sort_by(|a, b| locale_compare(a, b));
    names
}

pub fn is_secret_name(name: &str) -> bool {
    let l = name.to_lowercase();
    ["token", "secret", "key", "password", "passwd", "auth"].iter().any(|w| l.contains(w))
}
