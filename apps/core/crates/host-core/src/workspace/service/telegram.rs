use core_desk::mcp::text::clean_pane_prompt;
use core_vm::workspace::store::SessionTarget;
use core_vm::workspace::{PaneState, WsAction};
use serde_json::{json, Map, Value};

use super::acts::{dir_key, live, Acts, Fail, KeyPress};
use super::text::{fill, text};
use super::waking::{self, can_be_woken};
use crate::workspace::WorkspaceAction;

pub const RESUME_MAX: usize = 8;
const REPLY_PANES: [&str; 2] = ["claude", "codex"];

fn fail(a: &Acts, f: Fail) -> Value {
    let mut o = Map::new();
    o.insert("ok".into(), json!(false));
    o.insert("error".into(), json!(f.error));
    if !f.panes.is_empty() {
        o.insert("panes".into(), Value::Array(a.infos(&f.panes)));
    }
    Value::Object(o)
}

fn bad(error: &str) -> Value {
    json!({ "ok": false, "error": error })
}

fn s<'v>(req: &'v Value, k: &str) -> &'v str {
    req.get(k).and_then(Value::as_str).unwrap_or("")
}

fn nested(req: &Value) -> Vec<String> {
    req.get("nested").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn target_of(req: &Value) -> SessionTarget {
    let mut t = SessionTarget { project: s(req, "project").to_owned(), nested: nested(req), ..SessionTarget::default() };
    if let Some(x) = req.get("target") {
        match x.get("kind").and_then(Value::as_str) {
            Some("terminal") => t.terminal_id = x.get("terminalId").and_then(Value::as_str).map(str::to_owned),
            Some("pane") => t.session_id = x.get("sessionId").and_then(Value::as_str).map(str::to_owned),
            _ => {}
        }
    }
    t
}

fn since_ok(a: &Acts, key: &str, since: Option<f64>) -> bool {
    let Some(since) = since else { return true };
    let at = a.pane(key).and_then(|p| a.session_of(p)).and_then(|t| t.status_since).and_then(|x| core_prefs::parse_iso(&x));
    at.map(|x| x as f64) == Some(since)
}

fn log(a: &mut Acts, key: &str, from: &str, body: &str) {
    let Some(tid) = a.pane(key).and_then(|p| p.terminal_id.clone()).filter(|t| !t.is_empty()) else { return };
    let t = text(&a.io.locale());
    a.notes.push((tid, fill(t.tg_note, &[("from", from), ("text", body)])));
}

fn toast(a: &Acts, name: &str, body: &str) {
    let t = text(&a.io.locale());
    a.io.toast(&fill(t.tg_toast, &[("name", name)]), body);
}

pub fn resume_items(a: &Acts, project: &str, nested: &[String]) -> Vec<Value> {
    let owns = |d: &str| {
        let root = dir_key(project);
        let k = dir_key(d);
        let inside = |dir: &str, r: &str| dir == r || dir.starts_with(&format!("{r}\\"));
        inside(&k, &root) && !nested.iter().any(|n| inside(&dir_key(n), &root) && inside(&k, &dir_key(n)))
    };
    let open: std::collections::BTreeSet<String> = a
        .io
        .terminals()
        .iter()
        .filter_map(|t| t.get("claudeSessionId").and_then(Value::as_str))
        .filter(|id| a.m.model().session_live(id))
        .map(str::to_owned)
        .collect();
    let mut list: Vec<(String, String, String, String)> = a
        .io
        .terminals()
        .iter()
        .filter_map(|t| {
            let ended = t.get("endedAt").and_then(Value::as_str).filter(|e| !e.is_empty())?;
            let id = t.get("claudeSessionId").and_then(Value::as_str).filter(|e| !e.is_empty())?;
            let cwd = t.get("cwd").and_then(Value::as_str).filter(|e| !e.is_empty())?;
            if !owns(cwd) || open.contains(id) {
                return None;
            }
            let alias = t.get("alias").and_then(Value::as_str).unwrap_or("");
            let name = if alias.is_empty() { core_vm::workspace::base_of(cwd).to_owned() } else { alias.to_owned() };
            Some((ended.to_owned(), id.to_owned(), if name.is_empty() { "Claude".into() } else { name }, cwd.to_owned()))
        })
        .collect();
    list.sort_by(|x, y| y.0.cmp(&x.0));
    let mut seen = std::collections::BTreeSet::new();
    list.into_iter().filter(|e| seen.insert(e.1.clone())).take(RESUME_MAX).map(|(ended, id, name, cwd)| json!({ "id": id, "name": name, "cwd": cwd, "endedAt": ended })).collect()
}

fn asleep(a: &Acts, t: &SessionTarget) -> Result<String, Option<Fail>> {
    let root = dir_key(&t.project);
    let inside = |dir: &str, r: &str| dir == r || dir.starts_with(&format!("{r}\\"));
    let owned = |d: &str| {
        let k = dir_key(d);
        inside(&k, &root) && !t.nested.iter().map(|n| dir_key(n)).any(|n| inside(&n, &root) && inside(&k, &n))
    };
    let mut keys: Vec<String> = a.m.model().panes.iter().filter(|p| can_be_woken(a, p) && p.work_cwd().is_some_and(owned)).map(|p| p.key.clone()).collect();
    if let Some(session) = &t.session_id {
        let key = a.m.actual(session);
        return keys.into_iter().find(|k| k == key).ok_or(None);
    }
    if t.terminal_id.is_some() || t.pane.is_some() {
        return Err(None);
    }
    match keys.len() {
        0 => Err(None),
        1 => Ok(keys.remove(0)),
        _ => Err(Some(Fail::with("many", keys))),
    }
}

fn send_asleep(a: &mut Acts, key: &str, from: &str, body: &str) -> Value {
    let name = a.pane(key).map(|p| a.name_of(p, true)).unwrap_or_default();
    let t = text(&a.io.locale());
    let note = Some(fill(t.tg_note, &[("from", from), ("text", body)]));
    let toast = Some((fill(t.tg_toast, &[("name", &name)]), body.to_owned()));
    match waking::send(a, key, body, true, waking::After { note, toast }) {
        Ok(id) => json!({ "ok": true, "action": "send", "name": name, "queued": true, "waking": id }),
        Err(f) => fail(a, f),
    }
}

pub fn answer(a: &mut Acts, action: WorkspaceAction, req: &Value) -> Value {
    use WorkspaceAction as W;
    let target = target_of(req);
    let project = s(req, "project").to_owned();
    let nest = nested(req);
    let since = req.get("since").and_then(Value::as_f64);
    match action {
        W::SessionStatus => {
            let keys = a.status(&project, &nest);
            json!({ "ok": true, "action": "status", "panes": a.infos(&keys) })
        }
        W::SessionKeys => {
            let key = s(req, "key").to_owned();
            let press = KeyPress { key: key.clone(), option: req.get("option").and_then(Value::as_u64).map(|n| n as u32), since, tool: req.get("tool").and_then(Value::as_str).map(str::to_owned) };
            match a.press(&target, &press) {
                Err(f) => fail(a, f),
                Ok(k) => {
                    log(a, &k, "Telegram", &if key == "option" { format!("option {}", press.option.unwrap_or(0)) } else { key.clone() });
                    let name = a.pane(&k).map(|p| a.name_of(p, true)).unwrap_or_default();
                    let mut o = json!({ "ok": true, "action": "keys", "name": name, "key": key });
                    if let Some(n) = press.option.filter(|n| *n > 0) {
                        o["option"] = json!(n);
                    }
                    o
                }
            }
        }
        W::SessionTail => match a.resolve(&target) {
            Err(f) => fail(a, f),
            Ok(k) => {
                let lines = req.get("lines").and_then(Value::as_u64).unwrap_or(30) as usize;
                match a.io.tail(&k, lines) {
                    Some(t) => json!({ "ok": true, "action": "tail", "name": a.pane(&k).map(|p| a.name_of(p, true)).unwrap_or_default(), "text": t }),
                    None => bad("gone"),
                }
            }
        },
        W::SessionSend => {
            let body = s(req, "text").to_owned();
            match a.send(&target, &body) {
                Err(f) if matches!(f.error, "none" | "gone") => match asleep(a, &target) {
                    Ok(k) => send_asleep(a, &k, s(req, "from"), &body),
                    Err(other) => fail(a, other.unwrap_or(f)),
                },
                Err(f) => fail(a, f),
                Ok(k) => {
                    let name = a.pane(&k).map(|p| a.name_of(p, true)).unwrap_or_default();
                    let tid = a.pane(&k).and_then(|p| a.session_of(p)).and(a.pane(&k).and_then(|p| p.terminal_id.clone()));
                    log(a, &k, s(req, "from"), &body);
                    toast(a, &name, &body);
                    let mut o = json!({ "ok": true, "action": "send", "name": name, "queued": false });
                    if let Some(t) = tid {
                        o["terminalId"] = json!(t);
                    }
                    o
                }
            }
        }
        W::SessionSendAll => {
            let body = s(req, "text").to_owned();
            match a.send_all(&project, &nest, &body) {
                Err(f) => fail(a, f),
                Ok(keys) => {
                    let mut names = Vec::new();
                    for k in &keys {
                        log(a, k, s(req, "from"), &body);
                        names.push(a.pane(k).map(|p| a.name_of(p, true)).unwrap_or_default());
                    }
                    toast(a, &names.join(", "), &body);
                    json!({ "ok": true, "action": "all", "names": names })
                }
            }
        }
        W::SessionCompact => match a.resolve(&target) {
            Err(f) => fail(a, f),
            Ok(k) if !since_ok(a, &k, since) => bad("state"),
            Ok(k) => match super::compact::start(a, &k) {
                Ok(()) => {
                    log(a, &k, "Telegram", "compact");
                    json!({ "ok": true, "action": "compact", "name": a.pane(&k).map(|p| a.name_of(p, true)).unwrap_or_default() })
                }
                Err(f) if f.error == "busy" => fail(a, f),
                Err(_) => bad("state"),
            },
        },
        W::SessionCloseOwner => match a.resolve(&target) {
            Err(f) => fail(a, f),
            Ok(k) if !since_ok(a, &k, since) => bad("state"),
            Ok(k) => {
                let name = a.pane(&k).map(|p| a.name_of(p, true)).unwrap_or_default();
                a.m.dispatch(a.io, WsAction::RequestClose { keys: vec![k], busy: Vec::new(), record: true });
                json!({ "ok": true, "action": "close", "name": name })
            }
        },
        W::SessionFocus => match a.resolve(&target) {
            Err(f) => fail(a, f),
            Ok(k) => {
                a.m.dispatch(a.io, WsAction::Activate(k.clone()));
                a.reveal(&k);
                json!({ "ok": true, "action": "focus", "name": a.pane(&k).map(|p| a.name_of(p, true)).unwrap_or_default() })
            }
        },
        W::SessionAnswer => answer_button(a, req),
        W::SessionCreate => open_new(a, "claude", &project, req.get("text").and_then(Value::as_str), None, "new"),
        W::SessionResumeList => json!({ "ok": true, "action": "resumeList", "items": resume_items(a, &project, &nest) }),
        W::SessionResume => {
            let cwd = s(req, "cwd");
            let id = s(req, "sessionId");
            let root = dir_key(&project);
            let k = dir_key(cwd);
            let inside = |d: &str, r: &str| d == r || d.starts_with(&format!("{r}\\"));
            let owned = inside(&k, &root) && !nest.iter().any(|n| inside(&dir_key(n), &root) && inside(&k, &dir_key(n)));
            if !owned {
                return bad("gone");
            }
            if a.m.model().session_live(id) {
                return bad("busy");
            }
            open_new(a, "claude", cwd, None, Some(id), "resume")
        }
        _ => bad("unavailable"),
    }
}

fn open_new(a: &mut Acts, preset: &str, cwd: &str, prompt: Option<&str>, resume: Option<&str>, action: &str) -> Value {
    use core_vm::workspace::store::{OpenCaller, SessionOpenInput, Source};
    let input = SessionOpenInput {
        preset: json!(preset),
        cwd: Some(json!(cwd)),
        resume: resume.map(|r| json!(r)),
        prompt: prompt.filter(|p| !p.is_empty()).map(|p| json!(p)),
        ..SessionOpenInput::default()
    };
    let caller = OpenCaller { source: Source::Telegram, live_elsewhere: Vec::new() };
    let res = a.m.dispatch(a.io, WsAction::OpenSession { input: Box::new(input), caller }).out;
    let core_vm::workspace::WsOut::Open(core_vm::workspace::store::OpenResult::Ok { pane_key, .. }) = res else {
        let live = matches!(res, core_vm::workspace::WsOut::Open(core_vm::workspace::store::OpenResult::Err { ref error, .. }) if error == "live");
        return bad(if live { "busy" } else { "unavailable" });
    };
    a.reveal(&pane_key);
    a.at_focus.push(pane_key.clone());
    let name = core_vm::workspace::base_of(cwd).to_owned();
    let name = if name.is_empty() { "Claude".into() } else { name };
    toast(a, &name, if resume.is_some() { "--resume" } else { prompt.unwrap_or("") });
    json!({ "ok": true, "action": action, "name": name })
}

fn answer_button(a: &mut Acts, req: &Value) -> Value {
    let sid = req.get("target").and_then(|t| t.get("sessionId")).and_then(Value::as_str).unwrap_or("");
    let Some(p) = a.term_by_session(sid) else { return bad("gone") };
    if p.state != PaneState::Running || !REPLY_PANES.contains(&p.preset_now()) || !live(&p) {
        return bad("gone");
    }
    let Some(body) = clean_pane_prompt(s(req, "text")) else { return bad("unavailable") };
    if !Acts::is_idle_for_prompt(&p) {
        return fail(a, Fail::with("busy", vec![p.key.clone()]));
    }
    let key = p.key.clone();
    a.m.mutate(a.io, |m| {
        if let Some(x) = m.pane_mut(&key) {
            x.prefill = Some(body.clone());
            x.prefill_submit = Some(true);
            x.prefill_now = Some(true);
        }
    });
    if !a.deliver(&key) {
        return bad("unavailable");
    }
    let name = a.name_of(&p, true);
    log(a, &key, s(req, "from"), &body);
    toast(a, &name, &body);
    json!({ "ok": true, "action": "answer", "name": name, "submitted": true })
}
