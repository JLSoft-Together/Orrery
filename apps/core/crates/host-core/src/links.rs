use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use url::Url;

use crate::agent_env::presets::{is_session_id, resolve_cwd};
use crate::config::{uuid, LINK_SCHEME};
use crate::core::HostCore;
use crate::serve::request;
use crate::sync::lock;
use crate::ui::{Confirm, DialogKind, Target};
use crate::workspace::{Asked, Caller, WorkspaceAction};

const CWD_MAX: usize = 1024;
const PANE_OPEN: Duration = Duration::from_secs(5);
const FOCUS_ASK: Duration = Duration::from_millis(1500);
const LINK_PRESETS: [&str; 3] = ["claude", "codex", "shell"];
pub(crate) const QUEUE_MAX: usize = 10;

pub struct Queue<T> {
    ready: bool,
    waiting: Vec<T>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self { ready: false, waiting: Vec::new() }
    }
}

impl<T> Queue<T> {
    pub fn offer(&mut self, item: T) -> Option<T> {
        if self.ready {
            return Some(item);
        }
        self.hold(item);
        None
    }

    pub fn hold(&mut self, item: T) {
        if self.waiting.len() >= QUEUE_MAX {
            self.waiting.remove(0);
        }
        self.waiting.push(item);
    }

    pub fn ready(&mut self) -> Vec<T> {
        self.ready = true;
        std::mem::take(&mut self.waiting)
    }

    pub fn started(&mut self) {
        self.ready = false;
    }
}

#[derive(Default)]
pub struct LinkGate {
    queue: Mutex<Queue<Link>>,
    focus_turn: Mutex<()>,
    line: Mutex<Line>,
}

#[derive(Default)]
struct Line {
    waiting: VecDeque<Link>,
    running: bool,
}

impl LinkGate {
    pub fn offer(&self, link: Link, workspace_ready: bool) -> Option<Link> {
        let mut q = lock(&self.queue);
        if !workspace_ready {
            q.hold(link);
            return None;
        }
        q.offer(link)
    }

    pub fn waiting(&self) -> usize {
        lock(&self.queue).waiting.len()
    }
}

#[derive(Debug, PartialEq)]
pub enum Link {
    Open { preset: String, cwd: String, resume: Option<String> },
    Focus { key: String, terminal: Option<String> },
    Snooze { query: String },
    Menu { raw: String },
}

fn win_absolute(cwd: &str) -> bool {
    let b = cwd.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

pub fn parse(raw: &str, windows: bool) -> Option<Link> {
    let url = Url::parse(raw).ok()?;
    if url.scheme() != LINK_SCHEME {
        return None;
    }
    let get = |k: &str| url.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());
    match url.host_str()? {
        "open" => {
            let preset = get("agent").unwrap_or_else(|| "claude".into());
            let cwd = get("cwd")?;
            let control = cwd.chars().any(|c| c.is_control());
            let unc = cwd.starts_with("\\\\") || cwd.starts_with("//");
            if !LINK_PRESETS.contains(&preset.as_str()) || cwd.is_empty() || cwd.chars().count() > CWD_MAX || control || unc {
                return None;
            }
            let absolute = if windows { win_absolute(&cwd) } else { cwd.starts_with('/') };
            if !absolute {
                return None;
            }
            match get("resume") {
                None => Some(Link::Open { preset, cwd, resume: None }),
                Some(r) if preset != "shell" && is_session_id(&r) => Some(Link::Open { preset, cwd, resume: Some(r) }),
                Some(_) => None,
            }
        }
        "focus" => {
            let key = get("k").filter(|k| !k.is_empty())?;
            Some(Link::Focus { key, terminal: get("t").filter(|t| !t.is_empty()) })
        }
        "snooze" => Some(Link::Snooze { query: url.query().unwrap_or("").to_owned() }),
        "menu" => Some(Link::Menu { raw: raw.to_owned() }),
        _ => None,
    }
}

const SESSION_PREFIX: &str = "orrery://session/";
const SESSION_URL_MAX: usize = 512;

fn decodes_clean(segment: &str) -> bool {
    let bytes = segment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let Some(hex) = segment.get(i + 1..i + 3) else { return false };
            let Ok(b) = u8::from_str_radix(hex, 16) else { return false };
            out.push(b);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).is_ok_and(|s| !s.is_empty() && !s.chars().any(char::is_control))
}

pub fn is_session_url(raw: &str) -> bool {
    if raw.len() > SESSION_URL_MAX || raw.chars().any(char::is_control) {
        return false;
    }
    let Some(rest) = raw.strip_prefix(SESSION_PREFIX) else { return false };
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let Some((machine, id)) = rest.split_once('/') else { return false };
    !id.contains('/') && !id.contains(['?', '#']) && !machine.contains(['?', '#']) && decodes_clean(machine) && decodes_clean(id)
}

pub fn link_in(args: &[String]) -> Option<String> {
    let prefix = format!("{LINK_SCHEME}://");
    args.iter().find(|a| a.starts_with(&prefix)).cloned()
}

fn warn(core: &HostCore, message: &str, detail: Option<&str>) {
    let req = Confirm { title: message.to_owned(), detail: detail.unwrap_or_default().to_owned(), buttons: Vec::new(), cancel: 0, kind: DialogKind::Warning };
    let ui = core.ui();
    background(move || {
        let _ = ui.confirm(&req);
    });
}

fn background(job: impl FnOnce() + Send + 'static) -> bool {
    match std::thread::Builder::new().name("deep-link".into()).spawn(job) {
        Ok(_) => true,
        Err(e) => {
            eprintln!("[host] deep link: {e}");
            false
        }
    }
}

fn open(core: &HostCore, preset: String, cwd: String, resume: Option<String>) {
    let ui = core.ui();
    if !core.take_link_slot(Instant::now()) || !ui.has_main() {
        return;
    }
    ui.show_main();
    let t = core.t();
    let home = std::env::temp_dir();
    let Some(real) = resolve_cwd(Some(&cwd), &home) else { return warn(core, t.link_bad_folder, Some(&cwd)) };
    let mut args = json!({ "id": uuid(), "preset": preset, "cwd": real.to_string_lossy() });
    if let Some(r) = resume {
        args["resume"] = json!(r);
    }
    let result = match core.workspace().ask(WorkspaceAction::SessionOpen, args, &Caller::Url, PANE_OPEN) {
        Asked::Reply(v) => v,
        Asked::Offline => Value::Null,
    };
    let ok = result.get("ok") == Some(&Value::Bool(true)) && result.get("paneKey").is_some_and(Value::is_string);
    let error = result.get("error").and_then(Value::as_str).unwrap_or("failed");
    if !ok && error != "setup" {
        warn(core, if error == "live" { t.link_live } else { t.link_failed }, None);
    }
}

pub fn native_pane_of(core: &HostCore, terminal: &str) -> Option<String> {
    let vm = core.vm();
    let panes = vm.inputs().board.panes();
    panes.into_iter().find(|p| vm.terminal_of_pid(p.pid).as_deref() == Some(terminal)).map(|p| p.id)
}

fn focus_native(core: &HostCore, terminal: Option<&str>) -> bool {
    let fx = core.effects();
    let ui = core.ui();
    let Some(terminal) = terminal else {
        ui.show_main();
        fx.focus_window();
        return true;
    };
    let Some(pane) = native_pane_of(core, terminal) else { return false };
    ui.show_main();
    fx.focus_window();
    fx.reveal_pane(&pane, true);
    true
}

fn focus(core: &HostCore, key: String, terminal: Option<String>) {
    let ui = core.ui();
    if core.is_native() && focus_native(core, terminal.as_deref()) {
        return;
    }
    let Some(terminal) = terminal else { return ui.show_main() };
    let handled = {
        let _turn = lock(&core.links.focus_turn);
        core.workspace().focus_terminal(&terminal, FOCUS_ASK)
    };
    if handled {
        return ui.show_main();
    }
    let body = json!({ "t": terminal, "k": key }).to_string();
    let reply = request(core.port, "POST", "/focus", Some(&core.key), Some(&body));
    let result = reply.and_then(|r| serde_json::from_str::<Value>(&r.body).ok()).and_then(|v| v.get("result").and_then(Value::as_str).map(str::to_owned));
    if result.as_deref() == Some("ok") {
        return;
    }
    ui.show_main();
    ui.emit(Target::Main, "ccm:select", json!(terminal));
}

pub fn page_started(core: &HostCore) {
    lock(&core.links.queue).started();
}

pub fn page_ready(core: &Arc<HostCore>) {
    let waiting = lock(&core.links.queue).ready();
    for link in waiting {
        run(core, link);
    }
}

pub fn handle(core: &Arc<HostCore>, raw: &str) {
    let Some(link) = parse(raw, cfg!(windows)) else { return };
    let link = match link {
        Link::Snooze { .. } | Link::Menu { .. } => link,
        Link::Focus { .. } if core.is_native() => link,
        other => match core.links.offer(other, core.workspace().ready()) {
            Some(link) => link,
            None => return,
        },
    };
    run(core, link);
}

fn run(core: &Arc<HostCore>, link: Link) {
    let me = core.clone();
    if !matches!(link, Link::Open { .. } | Link::Focus { .. }) {
        background(move || act(&me, link));
        return;
    }
    {
        let mut line = lock(&core.links.line);
        line.waiting.push_back(link);
        if std::mem::replace(&mut line.running, true) {
            return;
        }
    }
    if !background(move || drain(&me)) {
        lock(&core.links.line).running = false;
    }
}

fn drain(core: &HostCore) {
    loop {
        let next = {
            let mut line = lock(&core.links.line);
            let next = line.waiting.pop_front();
            line.running = next.is_some();
            next
        };
        let Some(link) = next else { return };
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act(core, link))).is_err() {
            eprintln!("[host] deep link failed");
        }
    }
}

fn act(core: &HostCore, link: Link) {
    match link {
        Link::Open { preset, cwd, resume } => open(core, preset, cwd, resume),
        Link::Focus { key, terminal } => focus(core, key, terminal),
        Link::Menu { raw } => crate::menu_toast::activate(core, &raw),
        Link::Snooze { query } => {
            let _ = request(core.port, "GET", &format!("/snooze?{query}"), Some(&core.key), None);
        }
    }
}

#[cfg(test)]
mod tests;
