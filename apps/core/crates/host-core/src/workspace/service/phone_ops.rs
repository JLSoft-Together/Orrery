use serde_json::{json, Value};

use super::acts::Acts;
use super::handoff_merge;
use super::phone::{act_error, agent_pane, fail, log, s};
use super::text::{fill, text};

pub fn compact(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let key = s(cmd, "paneKey");
    if agent_pane(a, key).is_none() {
        return fail("notFound");
    }
    match super::compact::start(a, key) {
        Ok(()) => {
            let name = a.pane(key).map(|p| a.name_of(p, true)).unwrap_or_default();
            let t = text(&a.io.locale());
            log(a, device, &fill(t.compact, &[("name", &name)]), Some(key));
            json!({ "ok": true })
        }
        Err(f) => fail(act_error(f.error)),
    }
}

pub fn handoff(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let key = s(cmd, "paneKey");
    match handoff_merge::handoff(a, key, s(cmd, "name")) {
        Ok(note) => {
            log(a, device, &note, Some(key));
            json!({ "ok": true, "prefilled": true })
        }
        Err(e) => fail(e),
    }
}

pub fn merge(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    match handoff_merge::merge(a, s(cmd, "paneKey"), s(cmd, "n")) {
        Ok(note) => {
            log(a, device, &note, None);
            json!({ "ok": true, "prefilled": true })
        }
        Err(e) => fail(e),
    }
}
