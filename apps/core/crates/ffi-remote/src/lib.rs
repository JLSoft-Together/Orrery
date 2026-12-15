#![deny(unsafe_op_in_unsafe_fn)]

mod channel;
mod error;
mod handshake;
mod keys;
mod push;
#[cfg(feature = "testkit")]
mod testkit;

pub use channel::{InboundMessage, SecureChannel};
pub use error::RemoteError;
pub use handshake::{pair_start, session_start, PairingDone, PairingHandshake, PairingStart, SessionHandshake, SessionStart};
pub use keys::{decode_qr, generate_static_key, static_public_key, QrInfo};
pub use push::push_open;

uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn proto_version() -> u16 {
    core_remote_proto::PROTO
}
