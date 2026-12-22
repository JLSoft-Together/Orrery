use std::fmt;

use crate::msg::{FrameFormat, TextVia};
use crate::proto::{BodyReader, BodyWriter, ProtoError, tag};
use crate::ui::UiNode;

pub const CAP_INPUT: u32 = 1;
pub const CAP_CLIPBOARD: u32 = 1 << 1;
pub const CAP_UI: u32 = 1 << 2;
pub const CAP_FRAME: u32 = 1 << 3;
pub const CAP_SHELL: u32 = 1 << 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloInfo {
    pub agent_ver: String,
    pub sha: String,
    pub sdk: i32,
    pub caps: u32,
    pub screen_w: i32,
    pub screen_h: i32,
    pub rotation: i32,
}

impl HelloInfo {
    pub fn has(&self, cap: u32) -> bool {
        self.caps & cap == cap
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct UiTreeReply {
    pub package: String,
    pub cached: bool,
    pub json: String,
}

impl fmt::Debug for UiTreeReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiTreeReply").field("package", &self.package).field("cached", &self.cached).field("len", &self.json.len()).finish()
    }
}

impl UiTreeReply {
    pub fn nodes(&self) -> Result<Vec<UiNode>, ProtoError> {
        parse_nodes(&self.json)
    }
}

pub fn parse_nodes(json: &str) -> Result<Vec<UiNode>, ProtoError> {
    serde_json::from_str(json).map_err(|e| ProtoError::Body(format!("ui json: line {} column {}", e.line(), e.column())))
}

#[derive(Clone, PartialEq, Eq)]
pub struct FrameReply {
    pub w: i32,
    pub h: i32,
    pub format: FrameFormat,
    pub data: Vec<u8>,
}

impl fmt::Debug for FrameReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrameReply").field("w", &self.w).field("h", &self.h).field("format", &self.format).field("len", &self.data.len()).finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ShellReply {
    pub exit: i32,
    pub out: String,
    pub truncated: bool,
}

impl fmt::Debug for ShellReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShellReply").field("exit", &self.exit).field("len", &self.out.len()).finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum Reply {
    Hello(HelloInfo),
    Pong(i64),
    Empty,
    Text(TextVia),
    Clipboard(Option<String>),
    UiTree(UiTreeReply),
    UiFind(String),
    Idle(bool),
    Frame(FrameReply),
    Shell(ShellReply),
    Getprop(String),
}

impl fmt::Debug for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Reply::Hello(_) => "Hello",
            Reply::Pong(_) => "Pong",
            Reply::Empty => "Empty",
            Reply::Text(_) => "Text",
            Reply::Clipboard(_) => "Clipboard",
            Reply::UiTree(_) => "UiTree",
            Reply::UiFind(_) => "UiFind",
            Reply::Idle(_) => "Idle",
            Reply::Frame(_) => "Frame",
            Reply::Shell(_) => "Shell",
            Reply::Getprop(_) => "Getprop",
        };
        write!(f, "Reply::{kind}")
    }
}

impl Reply {
    pub fn body(&self) -> Vec<u8> {
        let mut w = BodyWriter::new();
        match self {
            Reply::Hello(h) => w
                .str(&h.agent_ver)
                .str(&h.sha)
                .i32(h.sdk)
                .u32(h.caps)
                .i32(h.screen_w)
                .i32(h.screen_h)
                .i32(h.rotation),
            Reply::Pong(n) => w.i64(*n),
            Reply::Empty => &mut w,
            Reply::Text(v) => w.u8(*v as u8),
            Reply::Clipboard(t) => w.bool(t.is_some()).str(t.as_deref().unwrap_or("")),
            Reply::UiTree(t) => w.str(&t.package).bool(t.cached).str(&t.json),
            Reply::UiFind(j) | Reply::Getprop(j) => w.str(j),
            Reply::Idle(b) => w.bool(*b),
            Reply::Frame(f) => w.i32(f.w).i32(f.h).u8(f.format as u8).bytes(&f.data),
            Reply::Shell(s) => w.i32(s.exit).str(&s.out).bool(s.truncated),
        };
        w.finish()
    }

    pub fn decode(req_tag: u8, body: &[u8]) -> Result<Self, ProtoError> {
        let mut r = BodyReader::new(body);
        Ok(match req_tag {
            tag::HELLO => Reply::Hello(HelloInfo {
                agent_ver: r.str()?,
                sha: r.str()?,
                sdk: r.i32()?,
                caps: r.u32()?,
                screen_w: r.i32()?,
                screen_h: r.i32()?,
                rotation: r.i32()?,
            }),
            tag::PING => Reply::Pong(r.i64()?),
            tag::SHUTDOWN | tag::TAP | tag::TOUCH | tag::SWIPE | tag::KEY | tag::SCROLL | tag::DISPLAY_POWER | tag::SET_CLIPBOARD | tag::UI_RELEASE => {
                Reply::Empty
            }
            tag::TEXT => Reply::Text(TextVia::from_u8(r.u8()?)?),
            tag::GET_CLIPBOARD => {
                let present = r.bool()?;
                let text = r.str()?;
                Reply::Clipboard(present.then_some(text))
            }
            tag::UI_TREE => Reply::UiTree(UiTreeReply { package: r.str()?, cached: r.bool()?, json: r.str()? }),
            tag::UI_FIND => Reply::UiFind(r.str()?),
            tag::UI_WAIT_IDLE => Reply::Idle(r.bool()?),
            tag::FRAME => Reply::Frame(FrameReply { w: r.i32()?, h: r.i32()?, format: FrameFormat::from_u8(r.u8()?)?, data: r.bytes()? }),
            tag::SHELL => Reply::Shell(ShellReply { exit: r.i32()?, out: r.str()?, truncated: r.bool()? }),
            tag::GETPROP => Reply::Getprop(r.str()?),
            other => return Err(ProtoError::Body(format!("unknown reply tag {other:#04x}"))),
        })
    }
}
