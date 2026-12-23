use core_desk::mcp::text::{clean_note_text, clean_pane_prompt};
use core_vm::derive::rail_live::AttnKind;
use core_vm::derive::rail_ui::snooze::{load_saved, saved_json, RailSnooze, STORE_KEY};
use core_vm::derive::status::{wait_reason, WaitReason};
use core_vm::remote::menu::{pick_for_phone, PickOutcome};
use core_vm::workspace::store::{OpenCaller, OpenResult, SessionOpenInput, SessionTarget, Source};
use core_vm::workspace::{base_of, WsAction, WsOut};
use serde_json::{json, Value};

use super::acts::{live, Acts, Fail, KeyPress, AGENT_PANES};
use super::phone_ops;
use super::extras::{Extras, SNOOZE_UNDO_MS};
use super::text::{fill, text};
use super::waking;
use crate::workspace::WorkspaceAction;

pub const REPLY_STABLE_MS: u64 = 1500;

pub(super) fn fail(code: &str) -> Value {
    json!({ "ok": false, "error": code })
}

fn open_error(e: &str) -> &'static str {
    match e {
        "limit" => "limit",
        "cwd" | "preset" | "resume" => "invalid",
        "rate" => "rate",
        "live" => "busy",
        "setup" => "denied",
        _ => "internal",
    }
}

pub(super) fn act_error(e: &str) -> &'static str {
    match e {
        "none" | "gone" => "notFound",
        "many" => "invalid",
        "busy" | "state" => "busy",
        _ => "internal",
    }
}

pub(super) fn s<'v>(v: &'v Value, k: &str) -> &'v str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

pub(super) fn log(a: &mut Acts, device: &str, template: &str, pane: Option<&str>) {
    let t = text(&a.io.locale());
    let body = fill(t.phone_note, &[("device", device), ("text", template)]);
    let Some(note) = clean_note_text(&body) else { return };
    let tid = pane.and_then(|k| a.pane(k)).and_then(|p| p.terminal_id.clone()).filter(|t| !t.is_empty());
    if let Some(tid) = tid {
        a.notes.push((tid, note));
    }
}

pub(super) fn agent_pane(a: &Acts, key: &str) -> Option<core_vm::workspace::Pane> {
    a.pane(key).filter(|p| live(p) && p.state == core_vm::workspace::PaneState::Running && AGENT_PANES.contains(&p.preset_now())).cloned()
}

fn keep_focus<T>(a: &mut Acts, f: impl FnOnce(&mut Acts) -> T) -> T {
    let before = a.m.model().active_key.clone();
    let out = f(a);
    if let Some(b) = before {
        if a.m.model().active_key.as_deref() != Some(b.as_str()) && a.pane(&b).is_some() {
            a.m.dispatch(a.io, WsAction::Activate(b));
        }
    }
    out
}

fn dir_of(p: &core_vm::workspace::Pane) -> Option<String> {
    p.work_cwd().or(p.cwd.as_deref()).filter(|d| !d.is_empty()).map(str::to_owned)
}

pub fn answer(a: &mut Acts, ex: &mut Extras, action: WorkspaceAction, args: &Value) -> Value {
    use WorkspaceAction as W;
    let device = s(args, "device").to_owned();
    let cmd = args.get("cmd").cloned().unwrap_or(Value::Null);
    let confirmed = args.get("confirmed") == Some(&json!(true));
    let rid = args.get("rid").and_then(Value::as_str).map(str::to_owned);
    match action {
        W::RemoteTyped => return typed(a, s(args, "sessionId")),
        W::RemoteLogged => return logged(a, &device, s(args, "alias")),
        _ => {}
    }
    let now = a.io.now_ms();
    if let Some(hit) = ex.lookup(rid.as_deref(), now) {
        return hit;
    }
    let out = match action {
        W::WsOpen => open(a, &device, &cmd),
        W::WsClose => close(a, &device, &cmd, confirmed),
        W::WsRename => rename(a, &device, &cmd),
        W::WsMove => move_pane(a, &device, &cmd),
        W::WsReopen => reopen(a, &device),
        W::WsCompact => phone_ops::compact(a, &device, &cmd),
        W::WsHandoff => phone_ops::handoff(a, &device, &cmd),
        W::WsMerge => phone_ops::merge(a, &device, &cmd),
        W::WsSend => send(a, &device, &cmd),
        W::WsKeys => keys(a, &device, &cmd),
        W::WsMenu => menu(a, &device, &cmd),
        W::WsReply => reply(a, &device, &cmd, now),
        W::WsSnooze => snooze_op(a, ex, &cmd),
        _ => fail("internal"),
    };
    ex.remember(rid.as_deref(), now, &out);
    out
}

fn open(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let input = SessionOpenInput {
        preset: cmd.get("preset").cloned().unwrap_or(Value::Null),
        cwd: cmd.get("cwd").cloned(),
        resume: cmd.get("resume").cloned(),
        prompt: cmd.get("prompt").cloned(),
        submit: cmd.get("submit").cloned(),
        ..SessionOpenInput::default()
    };
    let out = keep_focus(a, |a| a.m.dispatch(a.io, WsAction::OpenSession { input: Box::new(input), caller: OpenCaller { source: Source::Phone, live_elsewhere: Vec::new() } }).out);
    match out {
        WsOut::Open(OpenResult::Ok { pane_key, .. }) => {
            a.at_focus.push(pane_key.clone());
            a.deliver(&pane_key);
            let cwd = s(cmd, "cwd");
            let name = if base_of(cwd).is_empty() { s(cmd, "preset").to_owned() } else { base_of(cwd).to_owned() };
            let t = text(&a.io.locale());
            log(a, device, &fill(t.open, &[("name", &name)]), Some(&pane_key));
            json!({ "ok": true, "paneKey": pane_key })
        }
        WsOut::Open(OpenResult::Err { error, .. }) => fail(open_error(&error)),
        _ => fail("internal"),
    }
}

fn close(a: &mut Acts, device: &str, cmd: &Value, confirmed: bool) -> Value {
    let key = s(cmd, "paneKey");
    let Some(p) = a.pane(key).cloned() else { return fail("notFound") };
    let name = a.name_of(&p, true);
    let busy = p.is_term() && a.is_busy(&p);
    let dirty = p.dirty == Some(true);
    let t = text(&a.io.locale());
    if (busy || dirty) && !confirmed {
        let detail: Vec<&str> = [busy.then_some(t.close_busy), dirty.then_some(t.close_dirty)].into_iter().flatten().collect();
        return json!({ "needsConfirm": { "title": fill(t.close_title, &[("name", &name)]), "detail": detail.join(" "), "ok": t.close_ok, "cancel": t.cancel } });
    }
    if dirty {
        return fail("busy");
    }
    a.m.dispatch(a.io, WsAction::RequestClose { keys: vec![key.to_owned()], busy: Vec::new(), record: true });
    log(a, device, &fill(t.close, &[("name", &name)]), Some(key));
    json!({ "ok": true })
}

fn rename(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let tab = s(cmd, "tabKey");
    if a.m.model().tab_index(tab).is_none() {
        return fail("notFound");
    }
    let name = cmd.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
    a.m.dispatch(a.io, WsAction::RenameTab { tab: tab.to_owned(), name: name.clone() });
    let t = text(&a.io.locale());
    log(a, device, &fill(t.rename, &[("name", &name)]), None);
    json!({ "ok": true })
}

fn move_pane(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let (key, tab) = (s(cmd, "paneKey"), s(cmd, "tabKey"));
    let Some(p) = a.pane(key).cloned() else { return fail("notFound") };
    if a.m.model().tab_index(tab).is_none() {
        return fail("notFound");
    }
    keep_focus(a, |a| a.m.dispatch(a.io, WsAction::MovePaneToTab { pane: key.to_owned(), tab: tab.to_owned() }));
    let name = a.name_of(&p, true);
    let t = text(&a.io.locale());
    log(a, device, &fill(t.moved, &[("name", &name)]), Some(key));
    json!({ "ok": true })
}

fn reopen(a: &mut Acts, device: &str) -> Value {
    let out = keep_focus(a, |a| a.m.dispatch(a.io, WsAction::ReopenClosed).out);
    let WsOut::Reopened(r) = out else { return fail("notFound") };
    let t = text(&a.io.locale());
    log(a, device, &fill(t.reopen, &[("n", &r.keys.len().to_string())]), None);
    json!({ "ok": true, "paneKeys": r.keys })
}

fn send(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let key = s(cmd, "paneKey");
    if a.pane(key).is_some_and(|p| waking::can_be_woken(a, p)) {
        return send_asleep(a, device, key, s(cmd, "text"));
    }
    let Some(p) = agent_pane(a, key) else { return fail("notFound") };
    let Some(body) = clean_pane_prompt(s(cmd, "text")) else { return fail("invalid") };
    if !Acts::is_idle_for_prompt(&p) {
        return fail("busy");
    }
    a.m.mutate(a.io, |m| {
        if let Some(x) = m.pane_mut(key) {
            x.prefill = Some(body.clone());
            x.prefill_submit = Some(true);
            x.prefill_now = Some(true);
        }
    });
    if !a.deliver(key) {
        return fail("internal");
    }
    let t = text(&a.io.locale());
    let name = a.name_of(&p, true);
    log(a, device, &fill(t.send, &[("name", &name)]), Some(key));
    json!({ "ok": true, "submitted": true })
}

fn send_asleep(a: &mut Acts, device: &str, key: &str, raw: &str) -> Value {
    let Some(body) = clean_pane_prompt(raw) else { return fail("invalid") };
    let t = text(&a.io.locale());
    let name = a.pane(key).map(|p| a.name_of(p, true)).unwrap_or_default();
    let note = clean_note_text(&fill(t.phone_note, &[("device", device), ("text", &fill(t.send, &[("name", &name)]))]));
    match waking::send(a, key, &body, true, waking::After { note, toast: None }) {
        Ok(_) => json!({ "ok": true, "submitted": false, "queued": true }),
        Err(f) => fail(act_error(f.error)),
    }
}

pub fn parse_keys(v: &str) -> Option<KeyPress> {
    match v {
        "approve" | "deny" | "stop" | "esc" => Some(KeyPress { key: v.to_owned(), ..KeyPress::default() }),
        d if d.len() == 1 && matches!(d.as_bytes()[0], b'1'..=b'9') => Some(KeyPress { key: "option".into(), option: d.parse().ok(), ..KeyPress::default() }),
        _ => None,
    }
}

fn keys(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let press = parse_keys(s(cmd, "keys"));
    let key = s(cmd, "paneKey");
    let pane = agent_pane(a, key);
    let dir = pane.as_ref().and_then(dir_of);
    let (Some(mut press), Some(pane), Some(dir)) = (press, pane, dir) else { return fail(if parse_keys(s(cmd, "keys")).is_some() { "notFound" } else { "invalid" }) };
    press.since = cmd.get("since").and_then(Value::as_f64);
    let target = SessionTarget { project: dir, pane: Some(key.to_owned()), ..SessionTarget::default() };
    match a.press(&target, &press) {
        Err(Fail { error, .. }) => fail(act_error(error)),
        Ok(_) => {
            let t = text(&a.io.locale());
            let name = a.name_of(&pane, true);
            let shown = if press.key == "option" { press.option.unwrap_or(0).to_string() } else { press.key.clone() };
            log(a, device, &fill(t.keys, &[("name", &name), ("key", &shown)]), Some(key));
            json!({ "ok": true })
        }
    }
}

fn menu(a: &mut Acts, device: &str, cmd: &Value) -> Value {
    let key = s(cmd, "paneKey");
    let Some(p) = a.pane(key).filter(|p| p.is_term()).cloned() else { return fail("notFound") };
    let entry = a.io.menu_of(key);
    let index = cmd.get("index").and_then(Value::as_i64).unwrap_or(-1);
    let sig = s(cmd, "sig");
    match pick_for_phone(entry.as_ref(), sig, index) {
        PickOutcome::Error { error } => fail(match error {
            core_vm::remote::menu::RemoteErrorCode::NotFound => "notFound",
            core_vm::remote::menu::RemoteErrorCode::Stale => "stale",
            core_vm::remote::menu::RemoteErrorCode::Invalid => "invalid",
        }),
        PickOutcome::Item { item } => match a.io.answer_menu(key, sig, item.index as u8) {
            Err(_) => fail("stale"),
            Ok(()) => {
                let t = text(&a.io.locale());
                let name = a.name_of(&p, true);
                log(a, device, &fill(t.keys, &[("name", &name), ("key", &item.index.to_string())]), Some(key));
                json!({ "ok": true })
            }
        },
    }
}

fn reply(a: &mut Acts, device: &str, cmd: &Value, now: u64) -> Value {
    let key = s(cmd, "paneKey");
    let Some(p) = agent_pane(a, key) else { return fail("notFound") };
    let Some(body) = clean_pane_prompt(s(cmd, "text")) else { return fail("invalid") };
    if a.io.menu_of(key).is_some() {
        return fail("useMenu");
    }
    let Some(sess) = a.session_of(&p) else { return fail("notWaiting") };
    if sess.status != "waiting" {
        return fail("notWaiting");
    }
    if wait_reason(sess.waiting_for.as_deref()) == WaitReason::Permission {
        return fail("useMenu");
    }
    if core_vm::derive::remote_summary::question_of(sess.waiting_for.as_deref()).is_none() {
        return fail("notWaiting");
    }
    let since = sess.status_since.as_deref().and_then(core_prefs::parse_iso);
    if since.is_none_or(|s| now.saturating_sub(s) < REPLY_STABLE_MS) {
        return fail("busy");
    }
    if !Acts::is_idle_for_prompt(&p) {
        return fail("busy");
    }
    a.m.mutate(a.io, |m| {
        if let Some(x) = m.pane_mut(key) {
            x.prefill = Some(body.clone());
            x.prefill_submit = Some(true);
        }
    });
    if !a.deliver(key) {
        return fail("notWaiting");
    }
    let t = text(&a.io.locale());
    let name = a.name_of(&p, true);
    log(a, device, &fill(t.send, &[("name", &name)]), Some(key));
    json!({ "ok": true, "submitted": true })
}

pub fn snooze_kind(a: &Acts, key: &str, item: Option<&Value>) -> AttnKind {
    if let Some(i) = item {
        return match i.get("reason").and_then(Value::as_str) {
            Some("permission") => AttnKind::Permission,
            Some("menu" | "question") => AttnKind::Question,
            _ => AttnKind::Error,
        };
    }
    let sess = a.pane(key).and_then(|p| a.session_of(p));
    match sess {
        Some(t) if t.status == "error" => AttnKind::Error,
        Some(t) if t.status == "waiting" && wait_reason(t.waiting_for.as_deref()) == WaitReason::Permission => AttnKind::Permission,
        _ => AttnKind::Question,
    }
}

pub fn snooze_state(io: &dyn super::io::ServiceIo) -> RailSnooze {
    RailSnooze::from_saved(load_saved(io.pref(STORE_KEY).as_deref(), io.now_ms() as f64))
}

pub fn is_snoozed(io: &dyn super::io::ServiceIo, key: &str) -> bool {
    snooze_state(io).is_snoozed(key, io.now_ms() as f64)
}

pub fn snooze_op(a: &mut Acts, ex: &mut Extras, cmd: &Value) -> Value {
    let key = s(cmd, "paneKey");
    if !a.pane(key).is_some_and(|p| p.is_term()) {
        return fail("notFound");
    }
    let now = a.io.now_ms();
    let mut st = snooze_state(a.io);
    let minutes = cmd.get("minutes").and_then(Value::as_f64);
    let Some(minutes) = minutes else {
        match ex.undo.remove(key) {
            Some((at, u)) if now.saturating_sub(at) <= SNOOZE_UNDO_MS => st.undo(&u, now as f64),
            _ => {
                st.clear(key);
            }
        }
        a.io.set_pref(STORE_KEY, &saved_json(st.saved()));
        return json!({ "ok": true, "minutes": null });
    };
    let item = a.io.inbox_of(key);
    if item.is_none() && !st.is_snoozed(key, now as f64) {
        return fail("notWaiting");
    }
    let kind = snooze_kind(a, key, item.as_ref());
    let since = a.pane(key).and_then(|p| a.session_of(p)).and_then(|t| t.status_since).and_then(|x| core_prefs::parse_iso(&x)).map(|x| x as f64);
    let (held, undo) = st.snooze(key, kind, minutes, now as f64, since);
    ex.undo.insert(key.to_owned(), (now, undo));
    a.io.set_pref(STORE_KEY, &saved_json(st.saved()));
    json!({ "ok": true, "minutes": held, "until": now as f64 + held * 60_000.0 })
}

fn typed(a: &mut Acts, session_id: &str) -> Value {
    let Some(p) = a.term_by_session(session_id) else { return fail("notFound") };
    if p.preset_now() == "shell" && p.ran_command != Some(true) {
        let key = p.key.clone();
        a.m.mutate(a.io, |m| {
            if let Some(x) = m.pane_mut(&key) {
                x.ran_command = Some(true);
            }
        });
    }
    json!({ "ok": true })
}

fn logged(a: &mut Acts, device: &str, alias: &str) -> Value {
    let alias = alias.trim();
    let t = text(&a.io.locale());
    let body = if alias.is_empty() { t.alias_clear.to_owned() } else { fill(t.alias, &[("name", alias)]) };
    log(a, device, &body, None);
    json!({ "ok": true })
}
