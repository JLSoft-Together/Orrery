use tokio::io::{AsyncRead, AsyncReadExt};

pub const MAGIC: [u8; 4] = *b"JNAG";
pub const VERSION: u8 = 1;
pub const PROTO: u16 = 1;
pub const HEADER_LEN: usize = 16;
pub const MAX_BODY: u32 = 32 * 1024 * 1024;
pub const FLAG_NO_REPLY: u8 = 1;
pub const REPLY_BIT: u8 = 0x80;
pub const TAG_ERROR: u8 = 0xFF;

pub mod tag {
    pub const HELLO: u8 = 0x01;
    pub const PING: u8 = 0x02;
    pub const SHUTDOWN: u8 = 0x03;
    pub const TAP: u8 = 0x10;
    pub const TOUCH: u8 = 0x11;
    pub const SWIPE: u8 = 0x12;
    pub const KEY: u8 = 0x13;
    pub const TEXT: u8 = 0x14;
    pub const SCROLL: u8 = 0x15;
    pub const DISPLAY_POWER: u8 = 0x16;
    pub const SET_CLIPBOARD: u8 = 0x18;
    pub const GET_CLIPBOARD: u8 = 0x19;
    pub const UI_TREE: u8 = 0x20;
    pub const UI_FIND: u8 = 0x21;
    pub const UI_WAIT_IDLE: u8 = 0x22;
    pub const UI_RELEASE: u8 = 0x23;
    pub const FRAME: u8 = 0x28;
    pub const SHELL: u8 = 0x30;
    pub const GETPROP: u8 = 0x31;
    pub const BATCH: u8 = 0x40;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    BadFrame,
    Unauthorized,
    UnknownTag,
    Unsupported,
    Timeout,
    Failed,
    Busy,
    Other(u16),
}

impl ErrorCode {
    pub fn from_u16(v: u16) -> Self {
        match v {
            1 => Self::BadFrame,
            2 => Self::Unauthorized,
            3 => Self::UnknownTag,
            4 => Self::Unsupported,
            5 => Self::Timeout,
            6 => Self::Failed,
            7 => Self::Busy,
            n => Self::Other(n),
        }
    }

    pub fn as_u16(self) -> u16 {
        match self {
            Self::BadFrame => 1,
            Self::Unauthorized => 2,
            Self::UnknownTag => 3,
            Self::Unsupported => 4,
            Self::Timeout => 5,
            Self::Failed => 6,
            Self::Busy => 7,
            Self::Other(n) => n,
        }
    }
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum ProtoError {
    #[error("connection closed")]
    Eof,
    #[error("truncated frame")]
    Truncated,
    #[error("bad magic {0:02x?}")]
    BadMagic([u8; 4]),
    #[error("bad version {0}")]
    BadVersion(u8),
    #[error("body too large: {0}")]
    TooLarge(u32),
    #[error("bad body: {0}")]
    Body(String),
    #[error("io: {0}")]
    Io(String),
}

#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    pub tag: u8,
    pub flags: u8,
    pub req_id: u32,
    pub body: Vec<u8>,
}

impl std::fmt::Debug for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Frame").field("tag", &self.tag).field("flags", &self.flags).field("req_id", &self.req_id).field("len", &self.body.len()).finish()
    }
}

impl Frame {
    pub fn new(tag: u8, req_id: u32, body: Vec<u8>) -> Self {
        Self { tag, flags: 0, req_id, body }
    }

    pub fn no_reply(&self) -> bool {
        self.flags & FLAG_NO_REPLY != 0
    }

    pub fn encode(&self) -> Result<Vec<u8>, ProtoError> {
        let mut out = Vec::with_capacity(HEADER_LEN + self.body.len());
        self.encode_into(&mut out)?;
        Ok(out)
    }

    pub fn encode_into(&self, out: &mut Vec<u8>) -> Result<(), ProtoError> {
        let len = u32::try_from(self.body.len()).map_err(|_| ProtoError::TooLarge(u32::MAX))?;
        if len > MAX_BODY {
            return Err(ProtoError::TooLarge(len));
        }
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&[VERSION, self.tag, self.flags, 0]);
        out.extend_from_slice(&self.req_id.to_be_bytes());
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&self.body);
        Ok(())
    }

    pub fn error(req_id: u32, code: ErrorCode, msg: &str) -> Self {
        let mut w = BodyWriter::new();
        w.u16(code.as_u16()).str(msg);
        Self::new(TAG_ERROR, req_id, w.finish())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub tag: u8,
    pub flags: u8,
    pub req_id: u32,
    pub len: u32,
}

pub fn parse_header(h: &[u8; HEADER_LEN]) -> Result<Header, ProtoError> {
    let magic = [h[0], h[1], h[2], h[3]];
    if magic != MAGIC {
        return Err(ProtoError::BadMagic(magic));
    }
    if h[4] != VERSION {
        return Err(ProtoError::BadVersion(h[4]));
    }
    let req_id = u32::from_be_bytes([h[8], h[9], h[10], h[11]]);
    let len = u32::from_be_bytes([h[12], h[13], h[14], h[15]]);
    if len > MAX_BODY {
        return Err(ProtoError::TooLarge(len));
    }
    Ok(Header { tag: h[5], flags: h[6], req_id, len })
}

pub fn decode_frame(buf: &[u8]) -> Result<(Frame, usize), ProtoError> {
    let head: &[u8; HEADER_LEN] = buf.get(..HEADER_LEN).and_then(|s| s.try_into().ok()).ok_or(ProtoError::Truncated)?;
    let h = parse_header(head)?;
    let end = HEADER_LEN + h.len as usize;
    let body = buf.get(HEADER_LEN..end).ok_or(ProtoError::Truncated)?;
    Ok((Frame { tag: h.tag, flags: h.flags, req_id: h.req_id, body: body.to_vec() }, end))
}

pub async fn read_frame<R: AsyncRead + Unpin>(r: &mut R) -> Result<Frame, ProtoError> {
    let mut head = [0u8; HEADER_LEN];
    let mut got = 0;
    while got < HEADER_LEN {
        let n = r.read(&mut head[got..]).await.map_err(|e| ProtoError::Io(e.to_string()))?;
        if n == 0 {
            return Err(if got == 0 { ProtoError::Eof } else { ProtoError::Truncated });
        }
        got += n;
    }
    let h = parse_header(&head)?;
    let mut body = vec![0u8; h.len as usize];
    r.read_exact(&mut body).await.map_err(|e| match e.kind() {
        std::io::ErrorKind::UnexpectedEof => ProtoError::Truncated,
        _ => ProtoError::Io(e.to_string()),
    })?;
    Ok(Frame { tag: h.tag, flags: h.flags, req_id: h.req_id, body })
}

#[derive(Debug, Default)]
pub struct BodyWriter {
    buf: Vec<u8>,
}

impl BodyWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.buf.push(v);
        self
    }

    pub fn u16(&mut self, v: u16) -> &mut Self {
        self.buf.extend_from_slice(&v.to_be_bytes());
        self
    }

    pub fn i32(&mut self, v: i32) -> &mut Self {
        self.buf.extend_from_slice(&v.to_be_bytes());
        self
    }

    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.buf.extend_from_slice(&v.to_be_bytes());
        self
    }

    pub fn i64(&mut self, v: i64) -> &mut Self {
        self.buf.extend_from_slice(&v.to_be_bytes());
        self
    }

    pub fn f32(&mut self, v: f32) -> &mut Self {
        self.buf.extend_from_slice(&v.to_bits().to_be_bytes());
        self
    }

    pub fn bool(&mut self, v: bool) -> &mut Self {
        self.u8(u8::from(v))
    }

    pub fn bytes(&mut self, v: &[u8]) -> &mut Self {
        self.u32(v.len() as u32);
        self.buf.extend_from_slice(v);
        self
    }

    pub fn str(&mut self, v: &str) -> &mut Self {
        self.bytes(v.as_bytes())
    }

    pub fn raw(&mut self, v: &[u8]) -> &mut Self {
        self.buf.extend_from_slice(v);
        self
    }

    pub fn finish(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buf)
    }
}

pub struct BodyReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> BodyReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], ProtoError> {
        let end = self.pos.checked_add(n).ok_or(ProtoError::Truncated)?;
        let s = self.buf.get(self.pos..end).ok_or_else(|| ProtoError::Body(format!("truncated at {} need {n}", self.pos)))?;
        self.pos = end;
        Ok(s)
    }

    fn arr<const N: usize>(&mut self) -> Result<[u8; N], ProtoError> {
        let s = self.take(N)?;
        s.try_into().map_err(|_| ProtoError::Truncated)
    }

    pub fn rest(&self) -> &'a [u8] {
        &self.buf[self.pos.min(self.buf.len())..]
    }

    pub fn advance(&mut self, n: usize) -> Result<(), ProtoError> {
        self.take(n).map(|_| ())
    }

    pub fn is_done(&self) -> bool {
        self.pos >= self.buf.len()
    }

    pub fn u8(&mut self) -> Result<u8, ProtoError> {
        Ok(self.arr::<1>()?[0])
    }

    pub fn u16(&mut self) -> Result<u16, ProtoError> {
        Ok(u16::from_be_bytes(self.arr()?))
    }

    pub fn i32(&mut self) -> Result<i32, ProtoError> {
        Ok(i32::from_be_bytes(self.arr()?))
    }

    pub fn u32(&mut self) -> Result<u32, ProtoError> {
        Ok(u32::from_be_bytes(self.arr()?))
    }

    pub fn i64(&mut self) -> Result<i64, ProtoError> {
        Ok(i64::from_be_bytes(self.arr()?))
    }

    pub fn f32(&mut self) -> Result<f32, ProtoError> {
        Ok(f32::from_bits(u32::from_be_bytes(self.arr()?)))
    }

    pub fn bool(&mut self) -> Result<bool, ProtoError> {
        Ok(self.u8()? != 0)
    }

    pub fn bytes(&mut self) -> Result<Vec<u8>, ProtoError> {
        let n = self.u32()?;
        if n > MAX_BODY {
            return Err(ProtoError::TooLarge(n));
        }
        Ok(self.take(n as usize)?.to_vec())
    }

    pub fn str(&mut self) -> Result<String, ProtoError> {
        String::from_utf8(self.bytes()?).map_err(|e| ProtoError::Body(format!("utf8: {e}")))
    }
}

pub fn decode_error(body: &[u8]) -> Result<(ErrorCode, String), ProtoError> {
    let mut r = BodyReader::new(body);
    Ok((ErrorCode::from_u16(r.u16()?), r.str()?))
}

#[cfg(test)]
#[path = "proto_tests.rs"]
mod tests;
