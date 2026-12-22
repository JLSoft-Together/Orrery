use std::fmt;

use crate::proto::{BodyReader, BodyWriter, ProtoError, tag};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchAction {
    Down = 0,
    Up = 1,
    Move = 2,
    Cancel = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Press = 0,
    Down = 1,
    Up = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameFormat {
    Jpeg = 0,
    Png = 1,
    Rgba = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayPowerMode {
    Off = 0,
    On = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextVia {
    Keys = 0,
    Paste = 1,
}

fn bad(what: &str, v: u8) -> ProtoError {
    ProtoError::Body(format!("bad {what} {v}"))
}

impl TouchAction {
    fn from_u8(v: u8) -> Result<Self, ProtoError> {
        Ok(match v {
            0 => Self::Down,
            1 => Self::Up,
            2 => Self::Move,
            3 => Self::Cancel,
            _ => return Err(bad("touch action", v)),
        })
    }
}

impl KeyAction {
    fn from_u8(v: u8) -> Result<Self, ProtoError> {
        Ok(match v {
            0 => Self::Press,
            1 => Self::Down,
            2 => Self::Up,
            _ => return Err(bad("key action", v)),
        })
    }
}

impl FrameFormat {
    pub(crate) fn from_u8(v: u8) -> Result<Self, ProtoError> {
        Ok(match v {
            0 => Self::Jpeg,
            1 => Self::Png,
            2 => Self::Rgba,
            _ => return Err(bad("frame format", v)),
        })
    }
}

impl DisplayPowerMode {
    fn from_u8(v: u8) -> Result<Self, ProtoError> {
        Ok(match v {
            0 => Self::Off,
            2 => Self::On,
            _ => return Err(bad("display power mode", v)),
        })
    }
}

impl TextVia {
    pub(crate) fn from_u8(v: u8) -> Result<Self, ProtoError> {
        Ok(match v {
            0 => Self::Keys,
            1 => Self::Paste,
            _ => return Err(bad("text via", v)),
        })
    }
}

pub const UI_VISIBLE_ONLY: u32 = 1;
pub const UI_INTERACTIVE_ONLY: u32 = 1 << 1;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct UiQuery {
    pub text: String,
    pub text_contains: String,
    pub resource_id: String,
    pub desc: String,
    pub desc_contains: String,
    pub class: String,
    pub clickable: Option<bool>,
    pub limit: i32,
}

impl fmt::Debug for UiQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiQuery")
            .field("resource_id", &self.resource_id)
            .field("class", &self.class)
            .field("clickable", &self.clickable)
            .field("limit", &self.limit)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq)]
pub enum Req {
    Hello { proto: u16, token: String },
    Ping { nonce: i64 },
    Shutdown,
    Tap { x: i32, y: i32 },
    Touch { action: TouchAction, pointer: i32, x: i32, y: i32, pressure: f32 },
    Swipe { x1: i32, y1: i32, x2: i32, y2: i32, ms: i32 },
    Key { keycode: i32, action: KeyAction, meta: i32, repeat: i32 },
    Text { text: String },
    Scroll { x: i32, y: i32, h: f32, v: f32 },
    DisplayPower { mode: DisplayPowerMode },
    SetClipboard { text: String, paste: bool },
    GetClipboard,
    UiTree { flags: u32, max_nodes: i32 },
    UiFind(UiQuery),
    UiWaitIdle { idle_ms: i32, timeout_ms: i32 },
    UiRelease,
    Frame { max_size: i32, format: FrameFormat, quality: u8 },
    Shell { cmd: String, timeout_ms: i32 },
    Getprop { key: String },
}

impl fmt::Debug for Req {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Req(tag {:#04x})", self.tag())
    }
}

impl Req {
    pub fn tag(&self) -> u8 {
        match self {
            Req::Hello { .. } => tag::HELLO,
            Req::Ping { .. } => tag::PING,
            Req::Shutdown => tag::SHUTDOWN,
            Req::Tap { .. } => tag::TAP,
            Req::Touch { .. } => tag::TOUCH,
            Req::Swipe { .. } => tag::SWIPE,
            Req::Key { .. } => tag::KEY,
            Req::Text { .. } => tag::TEXT,
            Req::Scroll { .. } => tag::SCROLL,
            Req::DisplayPower { .. } => tag::DISPLAY_POWER,
            Req::SetClipboard { .. } => tag::SET_CLIPBOARD,
            Req::GetClipboard => tag::GET_CLIPBOARD,
            Req::UiTree { .. } => tag::UI_TREE,
            Req::UiFind(_) => tag::UI_FIND,
            Req::UiWaitIdle { .. } => tag::UI_WAIT_IDLE,
            Req::UiRelease => tag::UI_RELEASE,
            Req::Frame { .. } => tag::FRAME,
            Req::Shell { .. } => tag::SHELL,
            Req::Getprop { .. } => tag::GETPROP,
        }
    }

    pub fn body(&self) -> Vec<u8> {
        let mut w = BodyWriter::new();
        match self {
            Req::Hello { proto, token } => w.u16(*proto).str(token),
            Req::Ping { nonce } => w.i64(*nonce),
            Req::Shutdown | Req::GetClipboard | Req::UiRelease => &mut w,
            Req::Tap { x, y } => w.i32(*x).i32(*y),
            Req::Touch { action, pointer, x, y, pressure } => w.u8(*action as u8).i32(*pointer).i32(*x).i32(*y).f32(*pressure),
            Req::Swipe { x1, y1, x2, y2, ms } => w.i32(*x1).i32(*y1).i32(*x2).i32(*y2).i32(*ms),
            Req::Key { keycode, action, meta, repeat } => w.i32(*keycode).u8(*action as u8).i32(*meta).i32(*repeat),
            Req::Text { text } => w.str(text),
            Req::Scroll { x, y, h, v } => w.i32(*x).i32(*y).f32(*h).f32(*v),
            Req::DisplayPower { mode } => w.u8(*mode as u8),
            Req::SetClipboard { text, paste } => w.str(text).bool(*paste),
            Req::UiTree { flags, max_nodes } => w.u32(*flags).i32(*max_nodes),
            Req::UiFind(q) => {
                let clickable = match q.clickable {
                    None => -1,
                    Some(b) => i32::from(b),
                };
                w.str(&q.text).str(&q.text_contains).str(&q.resource_id).str(&q.desc).str(&q.desc_contains).str(&q.class);
                w.i32(clickable).i32(q.limit)
            }
            Req::UiWaitIdle { idle_ms, timeout_ms } => w.i32(*idle_ms).i32(*timeout_ms),
            Req::Frame { max_size, format, quality } => w.i32(*max_size).u8(*format as u8).u8(*quality),
            Req::Shell { cmd, timeout_ms } => w.str(cmd).i32(*timeout_ms),
            Req::Getprop { key } => w.str(key),
        };
        w.finish()
    }

    pub fn decode(t: u8, body: &[u8]) -> Result<Self, ProtoError> {
        let mut r = BodyReader::new(body);
        Ok(match t {
            tag::HELLO => Req::Hello { proto: r.u16()?, token: r.str()? },
            tag::PING => Req::Ping { nonce: r.i64()? },
            tag::SHUTDOWN => Req::Shutdown,
            tag::TAP => Req::Tap { x: r.i32()?, y: r.i32()? },
            tag::TOUCH => Req::Touch {
                action: TouchAction::from_u8(r.u8()?)?,
                pointer: r.i32()?,
                x: r.i32()?,
                y: r.i32()?,
                pressure: r.f32()?,
            },
            tag::SWIPE => Req::Swipe { x1: r.i32()?, y1: r.i32()?, x2: r.i32()?, y2: r.i32()?, ms: r.i32()? },
            tag::KEY => Req::Key { keycode: r.i32()?, action: KeyAction::from_u8(r.u8()?)?, meta: r.i32()?, repeat: r.i32()? },
            tag::TEXT => Req::Text { text: r.str()? },
            tag::SCROLL => Req::Scroll { x: r.i32()?, y: r.i32()?, h: r.f32()?, v: r.f32()? },
            tag::DISPLAY_POWER => Req::DisplayPower { mode: DisplayPowerMode::from_u8(r.u8()?)? },
            tag::SET_CLIPBOARD => Req::SetClipboard { text: r.str()?, paste: r.bool()? },
            tag::GET_CLIPBOARD => Req::GetClipboard,
            tag::UI_TREE => Req::UiTree { flags: r.u32()?, max_nodes: r.i32()? },
            tag::UI_FIND => {
                let mut q = UiQuery {
                    text: r.str()?,
                    text_contains: r.str()?,
                    resource_id: r.str()?,
                    desc: r.str()?,
                    desc_contains: r.str()?,
                    class: r.str()?,
                    ..Default::default()
                };
                q.clickable = match r.i32()? {
                    v if v < 0 => None,
                    v => Some(v != 0),
                };
                q.limit = r.i32()?;
                Req::UiFind(q)
            }
            tag::UI_WAIT_IDLE => Req::UiWaitIdle { idle_ms: r.i32()?, timeout_ms: r.i32()? },
            tag::UI_RELEASE => Req::UiRelease,
            tag::FRAME => Req::Frame { max_size: r.i32()?, format: FrameFormat::from_u8(r.u8()?)?, quality: r.u8()? },
            tag::SHELL => Req::Shell { cmd: r.str()?, timeout_ms: r.i32()? },
            tag::GETPROP => Req::Getprop { key: r.str()? },
            other => return Err(ProtoError::Body(format!("unknown request tag {other:#04x}"))),
        })
    }
}
