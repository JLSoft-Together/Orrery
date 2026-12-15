use std::sync::Mutex;

use core_remote_proto::frame::{Chunker, Frame, Kind, Reassembler};
use core_remote_proto::Transport;

use crate::RemoteError;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct InboundMessage {
    pub kind: u8,
    pub stream: u32,
    pub payload: Vec<u8>,
}

pub(crate) struct ChannelState {
    pub(crate) transport: Transport,
    reassembler: Reassembler,
}

#[derive(uniffi::Object)]
pub struct SecureChannel {
    pub(crate) inner: Mutex<ChannelState>,
}

impl SecureChannel {
    pub(crate) fn new(transport: Transport) -> Self {
        Self {
            inner: Mutex::new(ChannelState {
                transport,
                reassembler: Reassembler::new(),
            }),
        }
    }

    pub(crate) fn state(&self) -> Result<std::sync::MutexGuard<'_, ChannelState>, RemoteError> {
        self.inner.lock().map_err(|_| RemoteError::Closed)
    }
}

#[uniffi::export]
impl SecureChannel {
    pub fn seal(&self, kind: u8, stream: u32, payload: Vec<u8>, claim: bool) -> Result<Vec<Vec<u8>>, RemoteError> {
        let kind = Kind::try_from(kind)?;
        let mut state = self.state()?;
        let mut out = Vec::new();
        for frame in Chunker::new(kind, stream, &payload)?.claiming(claim && kind == Kind::PtyIn)? {
            out.push(state.transport.seal(&frame.encode()?)?);
        }
        Ok(out)
    }

    pub fn open(&self, ciphertext: Vec<u8>) -> Result<Option<InboundMessage>, RemoteError> {
        let mut state = self.state()?;
        let plain = state.transport.open(&ciphertext)?;
        let frame = Frame::decode(&plain)?;
        let message = state.reassembler.push(frame)?;
        Ok(message.map(|m| InboundMessage {
            kind: m.kind as u8,
            stream: m.stream,
            payload: m.payload,
        }))
    }

    pub fn is_closed(&self) -> bool {
        self.inner.lock().map(|s| s.transport.is_closed()).unwrap_or(true)
    }
}
