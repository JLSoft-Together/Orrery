use crate::cmd::{Cmd, WaitCond, PROTO_VERSION};
use crate::error::ErrorBody;
use crate::ext::{check_mcp, seed_phone, seed_telegram, seed_workspace};
use crate::node::ROLES;

pub const FIXTURES: [&str; 9] = ["monitor", "workspace", "prefs", "git-repo", "files", "telegram", "phone", "agent", "telegram-route"];
const MODS: [&str; 5] = ["ctrl", "shift", "alt", "cmd", "meta"];
const METRIC_OPS: [&str; 5] = ["<", "<=", ">", ">=", "=="];
const MAX_TEXT: usize = 64 * 1024;
const MAX_WAIT_MS: u64 = 600_000;

type Check = Result<(), ErrorBody>;

fn bad(message: impl Into<String>) -> Check {
    Err(ErrorBody::bad_args(message))
}

fn nonempty(name: &str, value: &str) -> Check {
    if value.is_empty() {
        return bad(format!("{name} empty"));
    }
    Ok(())
}

fn one_of(name: &str, value: &str, set: &[&str]) -> Check {
    if set.contains(&value) {
        return Ok(());
    }
    bad(format!("{name} must be one of {}", set.join("|")))
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 120
        && !name.starts_with('.')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn combo(value: &str) -> Check {
    let parts: Vec<&str> = value.split('+').collect();
    let Some((key, mods)) = parts.split_last() else { return bad("combo empty") };
    if key.is_empty() {
        return bad("combo has no key");
    }
    for m in mods {
        if !MODS.contains(&m.to_ascii_lowercase().as_str()) {
            return bad(format!("combo modifier {m}"));
        }
    }
    Ok(())
}

fn wait_cond(cond: &WaitCond) -> Check {
    match cond {
        WaitCond::Idle { idle } => {
            if *idle == 0 || *idle > MAX_WAIT_MS {
                return bad("idle out of range");
            }
            Ok(())
        }
        WaitCond::Metric { metric, op, value } => {
            nonempty("metric", metric)?;
            one_of("op", op, &METRIC_OPS)?;
            if !value.is_finite() {
                return bad("value not finite");
            }
            Ok(())
        }
        WaitCond::Node(c) => {
            nonempty("id", &c.id)?;
            let set = [c.visible.is_some(), c.hidden.is_some(), c.enabled.is_some(), c.text.is_some(), c.count.is_some()];
            if set.iter().filter(|x| **x).count() != 1 {
                return bad("cond needs exactly one of visible|hidden|enabled|text|count");
            }
            Ok(())
        }
    }
}

pub fn validate(cmd: &Cmd) -> Check {
    match cmd {
        Cmd::Hello { client, proto } => {
            nonempty("client", client)?;
            if *proto != PROTO_VERSION {
                return bad(format!("proto {proto} unsupported, want {PROTO_VERSION}"));
            }
            Ok(())
        }
        Cmd::Tree { depth, .. } => match depth {
            Some(d) if *d > 64 => bad("depth > 64"),
            _ => Ok(()),
        },
        Cmd::Find { id, role, text, .. } => {
            if id.is_none() && role.is_none() && text.is_none() {
                return bad("find needs id, role or text");
            }
            match role {
                Some(r) => one_of("role", r, &ROLES),
                None => Ok(()),
            }
        }
        Cmd::Click { id, node, button, count, mods } => {
            if id.is_some() == node.is_some() {
                return bad("click needs exactly one of id|node");
            }
            if let Some(b) = button {
                one_of("button", b, &["left", "right", "middle"])?;
            }
            if matches!(count, Some(0) | Some(4..)) {
                return bad("count must be 1..3");
            }
            for m in mods {
                one_of("mods", &m.to_ascii_lowercase(), &MODS)?;
            }
            Ok(())
        }
        Cmd::Type { text, .. } => {
            nonempty("text", text)?;
            if text.len() > MAX_TEXT {
                return bad("text too long");
            }
            Ok(())
        }
        Cmd::Key { combo: c, .. } => combo(c),
        Cmd::Scroll { id, dx, dy, to } => {
            nonempty("id", id)?;
            if !dx.is_finite() || !dy.is_finite() {
                return bad("dx/dy not finite");
            }
            if to.is_none() && *dx == 0.0 && *dy == 0.0 {
                return bad("scroll needs dx, dy or to");
            }
            Ok(())
        }
        Cmd::Text { id } => nonempty("id", id),
        Cmd::Screenshot { target, id, scale, name } => {
            one_of("target", target, &["window", "element"])?;
            if target == "element" && id.is_none() {
                return bad("element screenshot needs id");
            }
            if !safe_name(name) {
                return bad("name must be [A-Za-z0-9._-]+ and not start with .");
            }
            match scale {
                Some(s) if !(*s > 0.0 && *s <= 4.0) => bad("scale must be in (0,4]"),
                _ => Ok(()),
            }
        }
        Cmd::WaitFor { cond, timeout_ms } => {
            if *timeout_ms == 0 || *timeout_ms > MAX_WAIT_MS {
                return bad("timeoutMs must be 1..600000");
            }
            wait_cond(cond)
        }
        Cmd::Metrics { window } => match window {
            Some(w) if *w > MAX_WAIT_MS => bad("window too long"),
            _ => Ok(()),
        },
        Cmd::PrefsGet { key } | Cmd::PrefsSet { key, .. } => nonempty("key", key),
        Cmd::Seed { fixture, args } => {
            one_of("fixture", fixture, &FIXTURES)?;
            match fixture.as_str() {
                "telegram" => seed_telegram(args).map(drop),
                "phone" => seed_phone(args).map(drop),
                "workspace" => seed_workspace(args).map(drop),
                _ => Ok(()),
            }
        }
        Cmd::Mcp { tool, args } => check_mcp(tool, args),
        Cmd::Window { op, w, h } => {
            one_of("op", op, &["hide", "show", "minimize", "resize"])?;
            if op == "resize" && (w.is_none() || h.is_none() || *w == Some(0) || *h == Some(0)) {
                return bad("resize needs w and h > 0");
            }
            Ok(())
        }
        Cmd::TerminalText { pane_id, .. } | Cmd::TerminalGrid { pane_id } => nonempty("paneId", pane_id),
        Cmd::TerminalFeed { pane_id, base64, .. } => {
            nonempty("paneId", pane_id)?;
            if !base64.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=')) {
                return bad("base64 invalid");
            }
            Ok(())
        }
        Cmd::LatencyKey { pane_id, text, n } => {
            nonempty("paneId", pane_id)?;
            nonempty("text", text)?;
            if *n == 0 || *n > 1000 {
                return bad("n must be 1..1000");
            }
            Ok(())
        }
        Cmd::App { op, at, ms } => {
            one_of("op", op, &["quit", "restart", "crash", "lag", "evict", "clock"])?;
            if let Some(a) = at {
                one_of("where", a, &["ui", "host-thread", "ffi"])?;
            }
            if op == "clock" && ms.is_none() {
                return bad("clock needs ms");
            }
            Ok(())
        }
        Cmd::ImeReplay { id, pane_id, .. } => {
            if id.is_some() == pane_id.is_some() {
                return bad("ime.replay needs exactly one of id|paneId");
            }
            Ok(())
        }
        Cmd::Vm { slice } => nonempty("slice", slice),
        Cmd::Menu { path } => {
            if path.is_empty() || path.iter().any(String::is_empty) {
                return bad("menu path empty");
            }
            Ok(())
        }
        Cmd::StatusItem { op, id } => {
            one_of("op", op, &["read", "click"])?;
            if op == "click" && id.is_none() {
                return bad("click needs id");
            }
            Ok(())
        }
        Cmd::Answer { dialog, .. } => nonempty("dialog", dialog),
        Cmd::NotifyLog { .. } => Ok(()),
        Cmd::ToastReply { id, text, op } => {
            nonempty("id", id)?;
            if let Some(o) = op {
                one_of("op", o, &["send", "close-pane"])?;
            }
            if op.as_deref() != Some("close-pane") {
                nonempty("text", text)?;
            }
            Ok(())
        }
    }
}
