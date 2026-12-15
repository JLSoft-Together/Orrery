use core_desk::mcp::text::clean_pane_prompt;
use core_vm::workspace::store::{OpenCaller, OpenResult, SessionOpenInput, ShowSpec, Source};
use core_vm::workspace::{WsAction, WsOut};
use serde_json::{json, Value};

use super::acts::{live, Acts, AGENT_PANES, LIST_MAX};
use super::text::{fill, text};
use crate::workspace::{Caller, WorkspaceAction};

fn err(e: &str) -> Value {
    json!({ "ok": false, "error": e })
}

fn s<'v>(args: &'v Value, k: &str) -> &'v str {
    args.get(k).and_then(Value::as_str).unwrap_or("")
}

pub fn source_of(caller: &Caller) -> Source {
    match caller {
        Caller::Mcp { .. } => Source::Mcp,
        Caller::Url => Source::Url,
        Caller::Telegram => Source::Telegram,
        Caller::Phone => Source::Phone,
        Caller::Tray => Source::Menu,
    }
}

pub fn answer(a: &mut Acts, action: WorkspaceAction, args: &Value, caller: &Caller) -> Value {
    match action {
        WorkspaceAction::SessionOpen => open(a, args, caller),
        WorkspaceAction::WorkspaceShow => show(a, args),
        WorkspaceAction::SessionHandBack => hand_back(a, args),
        WorkspaceAction::SessionList => list(a, args),
        WorkspaceAction::SessionSendTo => send_to(a, args),
        WorkspaceAction::SessionClose => close(a, args),
        _ => err("unavailable"),
    }
}

fn open(a: &mut Acts, args: &Value, caller: &Caller) -> Value {
    let mut input: SessionOpenInput = serde_json::from_value(args.clone()).unwrap_or_default();
    let source = source_of(caller);
    if source != Source::Mcp {
        input.id = None;
    }
    let live_elsewhere = Vec::new();
    let out = a.m.dispatch(a.io, WsAction::OpenSession { input: Box::new(input), caller: OpenCaller { source, setup_blocked: false, live_elsewhere } }).out;
    match out {
        WsOut::Open(OpenResult::Ok { pane_key, .. }) => {
            if source != Source::Mcp {
                a.io.reveal(&pane_key);
            }
            a.deliver(&pane_key);
            json!({ "ok": true, "paneKey": pane_key })
        }
        WsOut::Open(OpenResult::Err { error, .. }) => err(&error),
        _ => err("failed"),
    }
}

fn show(a: &mut Acts, args: &Value) -> Value {
    let line = args.get("line").and_then(Value::as_f64).filter(|l| l.fract() == 0.0 && *l > 0.0);
    let path = s(args, "path");
    if path.is_empty() {
        return err("caller");
    }
    let spec = ShowSpec { path: path.to_owned(), line, diff: args.get("diff") == Some(&json!(true)), root: args.get("cwd").and_then(Value::as_str).map(str::to_owned) };
    let from = s(args, "from").to_owned();
    match a.m.dispatch(a.io, WsAction::ShowForAgent { from, spec }).out {
        WsOut::Shown(p) => json!({ "ok": true, "tool": "open_in_workspace", "paneKey": p.pane_key, "reused": p.reused }),
        WsOut::Text(e) => err(&e),
        _ => err("failed"),
    }
}

fn hand_back(a: &mut Acts, args: &Value) -> Value {
    let raw = format!("Hand-back from the DeepSeek session: {}\nRead its report {}, review the changes it lists and continue the task.", s(args, "summary"), s(args, "report"));
    let Some(prompt) = clean_pane_prompt(&raw) else { return err("failed") };
    let from = s(args, "from").to_owned();
    match a.m.dispatch(a.io, WsAction::HandBack { from, prompt }).out {
        WsOut::Key(origin) => {
            let Some(p) = a.pane(&origin).cloned() else { return err("caller") };
            a.deliver(&origin);
            let name = a.name_of(&p, false);
            let t = text(&a.io.locale());
            a.io.toast(&fill(t.hand_back, &[("name", &name)]), s(args, "report"));
            json!({ "ok": true, "tool": "hand_back", "origin": name })
        }
        WsOut::Text(e) => err(&e),
        _ => err("failed"),
    }
}

fn list(a: &mut Acts, args: &Value) -> Value {
    let Some(caller) = a.term_by_session(s(args, "from")) else { return err("caller") };
    let Some(project) = a.project_of(&caller) else { return err("caller") };
    let panes: Vec<_> = a.m.model().panes.iter().filter(|p| p.session_id.as_deref().is_some_and(|x| !x.is_empty()) && live(p) && a.same_project(p, &project)).take(LIST_MAX).cloned().collect();
    let sessions: Vec<Value> = panes
        .iter()
        .map(|p| {
            let t = a.session_of(p);
            let mut o = json!({
                "sessionId": p.session_id,
                "name": a.name_of(p, false),
                "agent": p.preset_now(),
                "status": t.as_ref().map_or_else(|| state_word(p.state), |t| t.status.clone()),
                "self": p.key == caller.key,
                "openedByYou": p.opened_by.as_deref() == Some(caller.key.as_str()),
            });
            if let Some(id) = p.agent_session_id.as_deref().filter(|x| core_vm::workspace::clean::is_agent_session_id(x)) {
                o["agentSessionId"] = json!(id);
            }
            if let (Some(t), "claude") = (&t, p.preset_now()) {
                if let Some((resets, window)) = &t.limit {
                    let mut l = serde_json::Map::new();
                    if let Some(r) = resets {
                        l.insert("resetsAt".into(), json!(r));
                    }
                    if let Some(w) = window {
                        l.insert("window".into(), json!(w));
                    }
                    o["limit"] = Value::Object(l);
                }
            }
            if let Some(t) = t.filter(|t| t.status == "idle") {
                if let Some(since) = t.status_since {
                    o["idleSince"] = json!(since);
                }
            }
            o
        })
        .collect();
    json!({ "ok": true, "tool": "list_sessions", "sessions": sessions })
}

fn state_word(s: core_vm::workspace::PaneState) -> String {
    serde_json::to_value(s).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default()
}

fn send_to(a: &mut Acts, args: &Value) -> Value {
    let Some(body) = clean_pane_prompt(s(args, "text")) else { return err("failed") };
    let Some(caller) = a.term_by_session(s(args, "from")) else { return err("caller") };
    let Some(project) = a.project_of(&caller) else { return err("caller") };
    let Some(target) = a.term_by_session(s(args, "session")) else { return err("target") };
    if target.key == caller.key || !live(&target) || !AGENT_PANES.contains(&target.preset_now()) || !a.same_project(&target, &project) {
        return err("target");
    }
    if !Acts::is_idle_for_prompt(&target) {
        return err("busy");
    }
    let key = target.key.clone();
    a.m.mutate(a.io, |m| {
        if let Some(p) = m.pane_mut(&key) {
            p.prefill = Some(body.clone());
            p.prefill_submit = None;
        }
    });
    if !a.deliver(&key) {
        return err("failed");
    }
    json!({ "ok": true, "tool": "send_to_session", "name": a.name_of(&target, false) })
}

fn close(a: &mut Acts, args: &Value) -> Value {
    let Some(caller) = a.term_by_session(s(args, "from")) else { return err("caller") };
    let Some(target) = a.term_by_session(s(args, "session")) else { return err("target") };
    if target.opened_by.as_deref() != Some(caller.key.as_str()) || target.key == caller.key {
        return err("target");
    }
    if a.m.model().pending_close.as_ref().is_some_and(|p| !p.is_empty()) {
        return err("busy");
    }
    let name = a.name_of(&target, false);
    let busy = if a.is_busy(&target) { vec![target.key.clone()] } else { Vec::new() };
    a.m.dispatch(a.io, WsAction::RequestClose { keys: vec![target.key.clone()], busy, record: true });
    let confirm = a.m.model().pending_close.as_ref().is_some_and(|p| p.contains(&target.key));
    json!({ "ok": true, "tool": "close_session", "name": name, "confirm": confirm })
}
