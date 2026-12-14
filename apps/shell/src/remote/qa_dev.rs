use serde_json::{json, Value};

use crate::remote::access_log::Entry;
use crate::remote::config::now_secs;
use crate::remote::ctx::Host;
use crate::remote::dashboard::Phone;

#[path = "qa_rules.rs"]
pub mod rules;

#[path = "qa_shot.rs"]
pub mod shot;

#[cfg(test)]
#[path = "qa_dev_tests.rs"]
mod tests;

pub use rules::{ACT, LIST, SHOT};
use rules::{refusal, slim, Action};

fn raw(env: Value) -> Result<Value, Value> {
    match env.get("raw") {
        Some(v) => Ok(v.clone()),
        None => Err(env),
    }
}

fn req(args: &Value) -> &Value {
    args.get(0).unwrap_or(&Value::Null)
}

fn text<'a>(args: &'a Value, key: &str) -> &'a str {
    req(args).get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn list(host: &dyn Host, owner: &str, accept: &[String], args: &Value) -> Value {
    let snapshot = match raw(host.viewer(owner, "ccm:dev-snapshot", json!([]), accept)) {
        Ok(v) => v,
        Err(env) => return env,
    };
    let sessions = raw(host.viewer(owner, "ccm:run-sessions", json!([]), accept)).unwrap_or_else(|_| json!([]));
    let full = req(args).get("full") == Some(&Value::Bool(true));
    json!({ "raw": {
        "adb": snapshot.get("adb").is_some_and(|a| !a.is_null()),
        "devices": rules::devices_of(&snapshot),
        "apps": rules::apps_of(&sessions),
        "full": full,
    } })
}

pub fn act(host: &dyn Host, owner: &str, accept: &[String], args: &Value) -> Value {
    let (serial, session) = (text(args, "device"), text(args, "session"));
    let Some(action) = Action::parse(text(args, "action")) else { return json!({ "error": "invalid" }) };
    let snapshot = match raw(host.viewer(owner, "ccm:dev-snapshot", json!([]), accept)) {
        Ok(v) => v,
        Err(env) => return env,
    };
    let Some(name) = rules::ready_name(&snapshot, serial) else { return refusal("not-connected") };
    let sessions = match raw(host.viewer(owner, "ccm:run-sessions", json!([]), accept)) {
        Ok(v) => v,
        Err(env) => return env,
    };
    let Some(target) = rules::target_of(&sessions, session) else { return json!({ "error": "notFound" }) };
    let apk = match (action.needs_apk(), target.apk.as_deref()) {
        (true, None) => return refusal("no-apk"),
        (_, apk) => apk,
    };
    if action == Action::Install {
        let needs = rules::install_needs(&host.welcome().locale, &target, &name);
        let key = needs["key"].as_str().unwrap_or("");
        if !accept.iter().any(|k| k == key) {
            return json!({ "needsConfirm": needs });
        }
    }
    let call = match (action, apk) {
        (Action::Install, Some(apk)) => json!([serial, apk]),
        (Action::Reinstall, Some(apk)) => json!([serial, target.pkg, apk]),
        _ => json!([serial, target.pkg]),
    };
    let env = host.viewer(owner, action.channel(), call, accept);
    if env.get("needsConfirm").is_some() {
        return env;
    }
    match raw(env) {
        Ok(v) => json!({ "raw": slim(&v) }),
        Err(env) => env,
    }
}

pub fn shot(host: &dyn Host, owner: &str, accept: &[String], args: &Value) -> Value {
    let serial = text(args, "device");
    let cap = match raw(host.viewer(owner, "ccm:dev-screencap", json!([serial]), accept)) {
        Ok(v) => v,
        Err(env) => return env,
    };
    if cap.get("ok") != Some(&Value::Bool(true)) {
        return json!({ "raw": slim(&cap) });
    }
    let jpeg = cap.get("png").and_then(Value::as_str).and_then(shot::png_bytes).and_then(|png| shot::to_jpeg(&png));
    match jpeg {
        Some(j) => json!({ "raw": {
            "jpeg": shot::encode(&j),
            "w": j.w,
            "h": j.h,
            "bytes": j.bytes.len(),
            "at": now_secs(),
        } }),
        None => refusal("capture-failed"),
    }
}

impl Phone {
    pub(in crate::remote) fn note_qa(&mut self, action: &str, cmd: &Value, reply: &Value) {
        let Some((result, why)) = rules::log_of(action, cmd, reply) else { return };
        let name = crate::state::lock(&self.ctx.devices).find(&self.device).map(|d| d.display_name().to_owned());
        let mut row = Entry::row(now_secs(), self.ip.map_or_else(|| "?".to_owned(), |ip| ip.to_string()), self.via, result, why);
        row.device = Some(crate::remote::text::shown_name(name.as_deref().unwrap_or(&self.device)));
        row.dev = Some(self.device.clone());
        self.ctx.log_row(row);
    }
}
