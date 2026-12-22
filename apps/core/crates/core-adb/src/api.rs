use std::time::Duration;

use crate::AgentError;
use crate::client::{AgentClient, DEFAULT_TIMEOUT};
use crate::msg::{DisplayPowerMode, FrameFormat, KeyAction, Req, TextVia, TouchAction, UiQuery};
use crate::proto::{PROTO, ProtoError};
use crate::reply::{FrameReply, HelloInfo, Reply, UiTreeReply, parse_nodes};
use crate::ui::UiNode;

const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(1);
const TEXT_PER_CHAR: Duration = Duration::from_millis(20);
const TEXT_MAX: Duration = Duration::from_secs(60);
const DISPLAY_POWER_TIMEOUT: Duration = Duration::from_secs(10);

fn unexpected(r: Reply) -> AgentError {
    AgentError::Proto(ProtoError::Body(format!("unexpected {r:?}")))
}

fn ms(d: Duration) -> i32 {
    i32::try_from(d.as_millis()).unwrap_or(i32::MAX)
}

impl AgentClient {
    pub async fn hello(&self, token: &str) -> Result<HelloInfo, AgentError> {
        self.hello_within(token, DEFAULT_TIMEOUT).await
    }

    pub async fn hello_within(&self, token: &str, timeout: Duration) -> Result<HelloInfo, AgentError> {
        match self.call(&Req::Hello { proto: PROTO, token: token.into() }, timeout).await? {
            Reply::Hello(h) => {
                self.set_info(h.clone());
                Ok(h)
            }
            r => Err(unexpected(r)),
        }
    }

    pub async fn ping(&self, nonce: i64) -> Result<i64, AgentError> {
        match self.call(&Req::Ping { nonce }, DEFAULT_TIMEOUT).await? {
            Reply::Pong(n) => Ok(n),
            r => Err(unexpected(r)),
        }
    }

    pub async fn shutdown(&self) -> Result<(), AgentError> {
        match self.call(&Req::Shutdown, SHUTDOWN_TIMEOUT).await {
            Ok(_) | Err(AgentError::Closed | AgentError::NotSent(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }

    async fn empty(&self, req: Req, timeout: Duration) -> Result<(), AgentError> {
        match self.call(&req, timeout).await? {
            Reply::Empty => Ok(()),
            r => Err(unexpected(r)),
        }
    }

    pub async fn tap(&self, x: i32, y: i32) -> Result<(), AgentError> {
        self.empty(Req::Tap { x, y }, DEFAULT_TIMEOUT).await
    }

    pub async fn touch(&self, action: TouchAction, pointer: i32, x: i32, y: i32, pressure: f32) -> Result<(), AgentError> {
        self.empty(Req::Touch { action, pointer, x, y, pressure }, DEFAULT_TIMEOUT).await
    }

    pub async fn swipe(&self, x1: i32, y1: i32, x2: i32, y2: i32, dur: Duration) -> Result<(), AgentError> {
        self.empty(Req::Swipe { x1, y1, x2, y2, ms: ms(dur) }, dur.saturating_add(DEFAULT_TIMEOUT)).await
    }

    pub async fn key(&self, keycode: i32, action: KeyAction, meta: i32, repeat: i32) -> Result<(), AgentError> {
        self.empty(Req::Key { keycode, action, meta, repeat }, DEFAULT_TIMEOUT).await
    }

    pub async fn text(&self, text: &str) -> Result<TextVia, AgentError> {
        let n = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
        let timeout = DEFAULT_TIMEOUT.saturating_add(TEXT_PER_CHAR.saturating_mul(n)).min(TEXT_MAX);
        match self.call(&Req::Text { text: text.into() }, timeout).await? {
            Reply::Text(v) => Ok(v),
            r => Err(unexpected(r)),
        }
    }

    pub async fn scroll(&self, x: i32, y: i32, h: f32, v: f32) -> Result<(), AgentError> {
        self.empty(Req::Scroll { x, y, h, v }, DEFAULT_TIMEOUT).await
    }

    pub async fn display_power(&self, mode: DisplayPowerMode) -> Result<(), AgentError> {
        self.empty(Req::DisplayPower { mode }, DISPLAY_POWER_TIMEOUT).await
    }

    pub async fn set_clipboard(&self, text: &str, paste: bool) -> Result<(), AgentError> {
        self.empty(Req::SetClipboard { text: text.into(), paste }, DEFAULT_TIMEOUT).await
    }

    pub async fn get_clipboard(&self) -> Result<Option<String>, AgentError> {
        match self.call(&Req::GetClipboard, DEFAULT_TIMEOUT).await? {
            Reply::Clipboard(t) => Ok(t),
            r => Err(unexpected(r)),
        }
    }

    pub async fn ui_tree(&self, flags: u32, max_nodes: i32, timeout: Duration) -> Result<UiTreeReply, AgentError> {
        match self.call(&Req::UiTree { flags, max_nodes }, timeout).await? {
            Reply::UiTree(t) => Ok(t),
            r => Err(unexpected(r)),
        }
    }

    pub async fn ui_find(&self, query: &UiQuery, timeout: Duration) -> Result<Vec<UiNode>, AgentError> {
        match self.call(&Req::UiFind(query.clone()), timeout).await? {
            Reply::UiFind(json) => Ok(parse_nodes(&json)?),
            r => Err(unexpected(r)),
        }
    }

    pub async fn ui_wait_idle(&self, idle: Duration, timeout: Duration) -> Result<bool, AgentError> {
        let req = Req::UiWaitIdle { idle_ms: ms(idle), timeout_ms: ms(timeout) };
        match self.call(&req, timeout.saturating_add(DEFAULT_TIMEOUT)).await? {
            Reply::Idle(b) => Ok(b),
            r => Err(unexpected(r)),
        }
    }

    pub async fn ui_release(&self, timeout: Duration) -> Result<(), AgentError> {
        self.empty(Req::UiRelease, timeout).await
    }

    pub async fn frame(&self, max_size: i32, format: FrameFormat, quality: u8, timeout: Duration) -> Result<FrameReply, AgentError> {
        match self.call(&Req::Frame { max_size, format, quality }, timeout).await? {
            Reply::Frame(f) => Ok(f),
            r => Err(unexpected(r)),
        }
    }
}
