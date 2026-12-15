use core_remote_proto::pair::{PairInitiator, QrPayload};
use core_remote_proto::session::SessionInitiator;
use core_remote_proto::StaticKeypair;

use crate::handshake::desktop_key;
use crate::{PairingStart, RemoteError, SecureChannel, SessionStart};

fn ephemeral(raw: &[u8]) -> Result<[u8; 32], RemoteError> {
    raw.try_into().map_err(|_| RemoteError::BadKey)
}

#[uniffi::export]
pub fn testkit_pair_start_fixed(private: Vec<u8>, qr_text: String, device_id: String, device_name: String, now: u64, ephemeral_private: Vec<u8>) -> Result<PairingStart, RemoteError> {
    let key = StaticKeypair::from_private(&private)?;
    let qr = QrPayload::decode(&qr_text)?;
    let e = ephemeral(&ephemeral_private)?;
    let (initiator, msg1) = PairInitiator::start_fixed(&key, &qr, &device_id, &device_name, now, &e)?;
    Ok(PairingStart::of(initiator, msg1))
}

#[uniffi::export]
pub fn testkit_session_start_fixed(private: Vec<u8>, desktop: Vec<u8>, device_id: String, ephemeral_private: Vec<u8>) -> Result<SessionStart, RemoteError> {
    let key = StaticKeypair::from_private(&private)?;
    let desktop = desktop_key(&desktop)?;
    let e = ephemeral(&ephemeral_private)?;
    let (initiator, msg1) = SessionInitiator::start_fixed(&key, &desktop, &device_id, &e)?;
    Ok(SessionStart::of(initiator, msg1))
}

#[uniffi::export]
pub fn testkit_seal_raw(channel: std::sync::Arc<SecureChannel>, plain: Vec<u8>) -> Result<Vec<u8>, RemoteError> {
    Ok(channel.state()?.transport.seal(&plain)?)
}
