use core_desk::preview::ipc_guard::{COMMIT_CHECK, COMMIT_PINNED, PUSH_CHECK, PUSH_PINNED};
use serde_json::{json, Map, Value};

use super::ctx::Host;
use super::push_content::mask_text;
use super::viewer_map::root_key;

#[path = "secret_gate_memo.rs"]
pub mod memo;
#[path = "secret_gate_text.rs"]
mod words;

pub const PUSH: &str = "ccm:git-push";
pub const COMMIT: &str = "ccm:git-commit";
pub const PREF: &str = "ccm.secretGuard";
const PREVIEW: &str = "ccm:git-push-preview";
const RESCAN: &str = "secret-rescan";
const KINDS: [&str; 2] = ["secret-push", "secret-commit"];
const TRIES: usize = 3;

pub fn enabled(raw: Option<&str>) -> bool {
    raw != Some("0")
}

#[derive(Debug, PartialEq, Eq)]
enum State {
    Fresh,
    Rescan,
    Approved(String),
    Foreign,
}

pub struct Caller<'a> {
    pub host: &'a dyn Host,
    pub owner: &'a str,
    pub accept: &'a [String],
    pub memo: &'a memo::Memo,
    pub allowed: &'a dyn Fn() -> bool,
}

struct Call<'a> {
    by: &'a Caller<'a>,
    push: bool,
    guarded: bool,
    state: State,
    req: Map<String, Value>,
    vi: bool,
}

fn root_of(req: &Map<String, Value>) -> String {
    root_key(req.get("root").and_then(Value::as_str).unwrap_or(""))
}

fn key_of(push: bool, owner: &str, req: &Map<String, Value>, proof: &str) -> String {
    let mut parts = vec![json!(KINDS[usize::from(!push)]), json!(owner), json!(root_of(req))];
    parts.extend(["ref", "remote", "branch", "setUpstream", "message", "amend"].map(|k| req.get(k).cloned().unwrap_or(Value::Null)));
    parts.push(json!(proof));
    Value::Array(parts).to_string()
}

fn proof_in(entry: &str) -> Option<String> {
    let parts: Vec<Value> = serde_json::from_str(entry).ok()?;
    parts.first().and_then(Value::as_str).filter(|k| KINDS.contains(k))?;
    parts.last()?.as_str().map(str::to_owned)
}

fn state_of(push: bool, owner: &str, req: &Map<String, Value>, accept: &[String]) -> State {
    for entry in accept.iter().rev() {
        if entry == RESCAN {
            return State::Rescan;
        }
        if let Some(proof) = proof_in(entry) {
            return if key_of(push, owner, req, &proof) == *entry { State::Approved(proof) } else { State::Foreign };
        }
    }
    State::Fresh
}

fn failed(code: &str) -> Value {
    json!({ "raw": { "ok": false, "error": code } })
}

fn denied() -> Value {
    json!({ "error": "denied" })
}

fn error_of(env: &Value) -> Option<&str> {
    env["raw"]["error"].as_str().filter(|_| env["raw"]["ok"] != true)
}

fn part<'a>(env: &'a Value, key: &str) -> &'a str {
    env["raw"][key].as_str().unwrap_or("")
}

impl Call<'_> {
    fn view(&self, channel: &str, more: Value) -> Value {
        let mut req = self.req.clone();
        req.remove("head");
        req.extend(more.as_object().cloned().unwrap_or_default());
        self.by.host.viewer(self.by.owner, channel, json!([req]), self.by.accept)
    }

    fn finish(&self, mut env: Value) -> Value {
        if error_of(&env) == Some("secrets") {
            env = failed("failed");
        }
        if let Some(detail) = env["raw"]["detail"].as_str().map(mask_text) {
            env["raw"]["detail"] = Value::from(detail);
        }
        let answered = self.push || !self.by.accept.is_empty();
        match error_of(&env) {
            Some(code) if answered && !matches!(code, "denied" | "cancelled") => {
                json!({ "needsConfirm": words::unfinished(self.vi, self.push, &self.req, code, part(&env, "detail")) })
            }
            _ => env,
        }
    }

    fn ask_rescan(&self) -> Value {
        let mut needs = words::changed(self.vi, self.push, &self.req);
        needs["key"] = Value::from(RESCAN);
        json!({ "needsConfirm": needs })
    }

    fn ask_secrets(&self, block: &Value, proof: &str) -> Value {
        let mut needs = words::blocked(self.vi, self.push, &self.req, block);
        needs["key"] = Value::from(key_of(self.push, self.by.owner, &self.req, proof));
        json!({ "needsConfirm": needs })
    }

    fn pinned(&self, channel: &str, pins: Value) -> Value {
        if !(self.by.allowed)() {
            return denied();
        }
        self.view(channel, pins)
    }

    fn push_pinned(&self, head: &str, target: &str) -> Value {
        let env = self.pinned(PUSH_PINNED, json!({ "head": head, "target": target }));
        if error_of(&env) == Some("stale") {
            return self.ask_rescan();
        }
        self.finish(env)
    }

    fn push(&self) -> Value {
        if let State::Approved(proof) = &self.state {
            let (head, target) = proof.split_once(' ').unwrap_or((proof, ""));
            return self.push_pinned(head, target);
        }
        if ["remote", "branch"].iter().any(|k| self.req.get(*k).and_then(Value::as_str).is_none_or(str::is_empty)) {
            return self.finish(failed("invalid"));
        }
        let preview = self.view(PREVIEW, json!({}));
        if preview["raw"]["ok"] != true {
            return self.finish(preview);
        }
        let head = part(&preview, "head");
        let seen = self.req.get("head").filter(|h| !h.is_null() && self.state == State::Fresh);
        if seen.is_some_and(|s| s != head) {
            return self.ask_rescan();
        }
        let env = self.view(PUSH_CHECK, json!({ "head": head, "scan": self.guarded }));
        match error_of(&env) {
            Some("secrets") => self.ask_secrets(&env["raw"], &format!("{head} {}", part(&env, "target"))),
            Some("stale") => self.ask_rescan(),
            None if env["raw"]["ok"] == true => self.push_pinned(head, part(&env, "target")),
            _ => self.finish(env),
        }
    }

    fn committed(&self, mut env: Value) -> (Value, Option<String>) {
        let next = env["raw"].as_object_mut().and_then(|o| o.remove("next")).and_then(|n| n.as_str().map(str::to_owned));
        (self.finish(env), next)
    }

    fn commit(&self) -> (Value, Option<String>) {
        if let State::Approved(tree) = &self.state {
            let env = self.pinned(COMMIT_PINNED, json!({ "tree": tree }));
            return if error_of(&env) == Some("stale") { (self.ask_rescan(), None) } else { self.committed(env) };
        }
        for _ in 0..TRIES {
            let env = self.view(COMMIT_CHECK, json!({ "scan": self.guarded }));
            match error_of(&env) {
                Some("secrets") => return (self.ask_secrets(&env["raw"], part(&env, "tree")), None),
                Some("stale") => break,
                None if env["raw"]["ok"] == true => {}
                _ => return (self.finish(env), None),
            }
            let env = self.pinned(COMMIT_PINNED, json!({ "tree": part(&env, "tree") }));
            if error_of(&env) != Some("stale") {
                return self.committed(env);
            }
        }
        (self.ask_rescan(), None)
    }

    fn commit_once(&self) -> Value {
        let key = json!([root_of(&self.req), self.req.get("message"), self.req.get("amend")]).to_string();
        let now = || Some(part(&self.view(COMMIT_CHECK, json!({ "scan": false })), "tree").to_owned()).filter(|t| !t.is_empty());
        self.by.memo.run(&key, now, || self.commit())
    }
}

pub fn run(by: &Caller, channel: &str, args: &Value) -> Value {
    let mut req = args[0].as_object().cloned().unwrap_or_default();
    for k in ["scan", "tree", "target"] {
        req.remove(k);
    }
    let push = channel == PUSH;
    let state = state_of(push, by.owner, &req, by.accept);
    if state == State::Foreign {
        return denied();
    }
    let call = Call { by, push, guarded: by.host.secret_guard(), state, req, vi: by.host.welcome().locale != "en" };
    if push {
        call.push()
    } else {
        call.commit_once()
    }
}

#[cfg(test)]
#[path = "secret_gate_unit_tests.rs"]
mod tests;
