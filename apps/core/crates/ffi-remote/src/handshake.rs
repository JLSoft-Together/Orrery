use std::sync::{Arc, Mutex};

use core_remote_proto::pair::{PairInitiator, QrPayload};
use core_remote_proto::session::SessionInitiator;
use core_remote_proto::StaticKeypair;

use crate::{RemoteError, SecureChannel};

#[derive(uniffi::Object)]
pub struct PairingHandshake {
    pub(crate) inner: Mutex<Option<PairInitiator>>,
}

#[derive(uniffi::Record)]
pub struct PairingStart {
    pub handshake: Arc<PairingHandshake>,
    pub msg1: Vec<u8>,
}

#[derive(uniffi::Record)]
pub struct PairingDone {
    pub machine_id: String,
    pub desktop_key: Vec<u8>,
    pub msg3: Vec<u8>,
    pub channel: Arc<SecureChannel>,
}

#[uniffi::export]
pub fn pair_start(private: Vec<u8>, qr_text: String, device_id: String, device_name: String, now: u64) -> Result<PairingStart, RemoteError> {
    let key = StaticKeypair::from_private(&private)?;
    let qr = QrPayload::decode(&qr_text)?;
    let (initiator, msg1) = PairInitiator::start_on(&key, &qr, &device_id, &device_name, "android", now)?;
    Ok(PairingStart::of(initiator, msg1))
}

impl PairingStart {
    pub(crate) fn of(initiator: PairInitiator, msg1: Vec<u8>) -> Self {
        Self {
            handshake: Arc::new(PairingHandshake { inner: Mutex::new(Some(initiator)) }),
            msg1,
        }
    }
}

#[uniffi::export]
impl PairingHandshake {
    pub fn finish(&self, msg2: Vec<u8>) -> Result<PairingDone, RemoteError> {
        let initiator = self.inner.lock().map_err(|_| RemoteError::Closed)?.take().ok_or(RemoteError::Busy)?;
        let (desktop, msg3) = initiator.finish(&msg2)?;
        Ok(PairingDone {
            machine_id: desktop.machine_id,
            desktop_key: desktop.desktop_static.to_vec(),
            msg3,
            channel: Arc::new(SecureChannel::new(desktop.transport)),
        })
    }
}

#[derive(uniffi::Object)]
pub struct SessionHandshake {
    pub(crate) inner: Mutex<Option<SessionInitiator>>,
}

#[derive(uniffi::Record)]
pub struct SessionStart {
    pub handshake: Arc<SessionHandshake>,
    pub msg1: Vec<u8>,
}

impl SessionStart {
    pub(crate) fn of(initiator: SessionInitiator, msg1: Vec<u8>) -> Self {
        Self {
            handshake: Arc::new(SessionHandshake { inner: Mutex::new(Some(initiator)) }),
            msg1,
        }
    }
}

pub(crate) fn desktop_key(raw: &[u8]) -> Result<[u8; 32], RemoteError> {
    raw.try_into().map_err(|_| RemoteError::BadKey)
}

#[uniffi::export]
pub fn session_start(private: Vec<u8>, desktop_key: Vec<u8>, device_id: String) -> Result<SessionStart, RemoteError> {
    let key = StaticKeypair::from_private(&private)?;
    let desktop = self::desktop_key(&desktop_key)?;
    let (initiator, msg1) = SessionInitiator::start(&key, &desktop, &device_id)?;
    Ok(SessionStart::of(initiator, msg1))
}

#[uniffi::export]
impl SessionHandshake {
    pub fn finish(&self, msg2: Vec<u8>) -> Result<Arc<SecureChannel>, RemoteError> {
        let initiator = self.inner.lock().map_err(|_| RemoteError::Closed)?.take().ok_or(RemoteError::Busy)?;
        let transport = initiator.finish(&msg2)?;
        Ok(Arc::new(SecureChannel::new(transport)))
    }
}
