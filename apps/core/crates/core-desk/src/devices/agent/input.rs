use super::Wait;
use crate::devices::manager::DeviceManager;
use crate::devices::toggles::sh_quote;
use core_adb::{AgentError, DeviceAgent};
use std::time::Duration;

const INPUT_MS: u64 = 10_000;

#[derive(Clone, PartialEq)]
pub enum Input {
    Tap { x: i32, y: i32 },
    LongPress { x: i32, y: i32, ms: u64 },
    Swipe { from: (i32, i32), to: (i32, i32), ms: u64 },
    Key(i32),
    Text(String),
}

pub type Code = &'static str;

impl Input {
    pub fn kind(&self) -> &'static str {
        match self {
            Input::Tap { .. } => "tap",
            Input::LongPress { .. } => "long_press",
            Input::Swipe { .. } => "swipe",
            Input::Key(_) => "key",
            Input::Text(_) => "text",
        }
    }

    pub fn wait_ms(&self) -> u64 {
        match self {
            Input::LongPress { ms, .. } | Input::Swipe { ms, .. } => *ms,
            _ => 0,
        }
    }

    fn typeable(&self) -> bool {
        !matches!(self, Input::Text(t) if !typeable(t))
    }

    fn send(&self, a: &DeviceAgent) -> Result<(), AgentError> {
        match self {
            Input::Tap { x, y } => a.tap(*x, *y),
            Input::LongPress { x, y, ms } => a.swipe(*x, *y, *x, *y, Duration::from_millis(*ms)),
            Input::Swipe { from, to, ms } => a.swipe(from.0, from.1, to.0, to.1, Duration::from_millis(*ms)),
            Input::Key(code) => a.key(*code),
            Input::Text(t) => a.text(t).map(|_| ()),
        }
    }

    pub fn shell(&self) -> Option<String> {
        Some(match self {
            Input::Tap { x, y } => format!("input tap {x} {y}"),
            Input::LongPress { x, y, ms } => format!("input swipe {x} {y} {x} {y} {ms}"),
            Input::Swipe { from, to, ms } => format!("input swipe {} {} {} {} {ms}", from.0, from.1, to.0, to.1),
            Input::Key(code) => format!("input keyevent {code}"),
            Input::Text(t) => shell_text(t)?,
        })
    }
}

pub fn typeable(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| (0x20..0x7f).contains(&b))
}

pub fn shell_text(text: &str) -> Option<String> {
    if !typeable(text) {
        return None;
    }
    let mut parts = vec![String::new()];
    let mut prev = '\0';
    for c in text.chars() {
        if prev == '%' && c == 's' {
            parts.push(String::new());
        }
        if let Some(last) = parts.last_mut() {
            match c {
                ' ' => last.push_str("%s"),
                c => last.push(c),
            }
        }
        prev = c;
    }
    Some(parts.iter().map(|p| format!("input text {}", sh_quote(p))).collect::<Vec<_>>().join(" && "))
}

fn sent_code(e: &AgentError) -> Code {
    match e {
        AgentError::Remote { .. } => "input-failed",
        _ => "not-confirmed",
    }
}

impl DeviceManager {
    pub fn send_input(&self, id: &str, input: &Input) -> Result<&'static str, Code> {
        self.adb.used(id);
        let wait = if input.typeable() { Wait::Short } else { Wait::Long };
        match self.agent.call(id, wait, |a| input.send(a)) {
            Ok(()) => return Ok("agent"),
            Err(e) if !e.may_fallback() => return Err(sent_code(&e)),
            Err(_) => {}
        }
        let line = input.shell().ok_or("text-needs-agent")?;
        match self.adb.shell(id, &[line], Some(INPUT_MS + input.wait_ms())) {
            None => Err("adb-missing"),
            Some(r) if r.timed_out => Err("not-confirmed"),
            Some(r) if r.code != Some(0) => Err("input-failed"),
            Some(_) => Ok("adb"),
        }
    }

    pub fn screen_power(&self, id: &str, on: bool) -> Result<&'static str, Code> {
        self.adb.used(id);
        self.agent.panel(id, on).map(|_| "agent").map_err(|e| agent_only(&e))
    }

    pub fn clipboard_get(&self, id: &str) -> Result<Option<String>, Code> {
        self.adb.used(id);
        self.agent.call(id, Wait::Long, |a| a.clipboard()).map_err(|e| match agent_only(&e) {
            "not-confirmed" => "timeout",
            c => c,
        })
    }

    pub fn clipboard_set(&self, id: &str, text: &str, paste: bool) -> Result<&'static str, Code> {
        self.adb.used(id);
        self.agent.call(id, Wait::Long, |a| a.set_clipboard(text, paste)).map(|_| "agent").map_err(|e| agent_only(&e))
    }

    pub fn settle(&self, id: &str) {
        let automation = self.agent.automation(id);
        let _held = automation.lock().unwrap_or_else(|e| e.into_inner());
        let _ = self.agent.read(id, |a| a.ui_wait_idle(Duration::from_millis(200), Duration::from_millis(2_000)));
    }
}

fn agent_only(e: &AgentError) -> Code {
    if e.is_unsupported() {
        "unsupported"
    } else if e.is_not_sent() {
        "needs-agent"
    } else {
        sent_code(e)
    }
}
