use std::path::Path;

use core_desk::preview::gitmisc::image_mime;
use core_desk::preview::paths::{is_absolute, real_or_null};
use serde_json::{json, Value};

use super::{field, strings};
use crate::core::HostCore;

fn trash(p: &Value) -> bool {
    let Some(file) = field(p, "path").as_str().map(Path::new).filter(|f| f.is_absolute()) else { return false };
    trash::delete(file).is_ok()
}

fn layout_url(p: &Value) -> Value {
    let roots: Vec<String> = strings(field(p, "roots")).iter().filter_map(|r| real_or_null(r)).collect();
    let file = field(p, "file").as_str().unwrap_or_default();
    if !is_absolute(file) || !Path::new(file).is_file() || image_mime(file).is_none() {
        return Value::Null;
    }
    crate::preview::serve::url_for(file, &roots).map_or(Value::Null, |url| json!({"url": url}))
}

fn gate_file(core: &HostCore, p: &Value) -> Result<Value, String> {
    crate::preview::host::call(core, "preview.allowed", &json!({"path": field(p, "path")})).map(|v| v.get("real").cloned().unwrap_or(Value::Null))
}

fn remote_or_off(core: &HostCore, f: impl FnOnce(&crate::remote::Remote) -> Value) -> Value {
    core.remote().map_or_else(|| json!({ "ok": false, "error": "off" }), f)
}

pub fn call(core: &HostCore, _caller: Option<&str>, method: &str, p: &Value) -> Option<Result<Value, String>> {
    Some(Ok(match method {
        "buildClean.trash" => json!(trash(p)),
        "remote.link" => crate::remote::pane_link::call(core, p),
        "remote.offerFile" => remote_or_off(core, |r| r.offer_file(p)),
        "remote.crash" => remote_or_off(core, |r| r.push_crash(p)),
        "run.origin" => json!(crate::remote::scope::owner()),
        "layout.urlFor" => layout_url(p),
        "gate.dir" => return Some(crate::preview::host::call(core, "preview.explorerRoot", &json!({"root": field(p, "dir")}))),
        "gate.file" => return Some(gate_file(core, p)),
        m if m.starts_with("preview.") => return Some(crate::preview::host::call(core, m, p)),
        _ => return None,
    }))
}

#[cfg(test)]
#[path = "gate/tests.rs"]
mod tests;
