use std::fmt;

use core_remote_proto::Error;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum RemoteError {
    Crypto,
    KeyMismatch,
    Unauthorized,
    ProtoTooOld { min: u16 },
    ProtoTooNew { max: u16 },
    BadMessage,
    BadPayload,
    BadKey,
    BadQr,
    Expired,
    Frame,
    TooLarge,
    Closed,
    Rng,
    Busy,
}

impl fmt::Display for RemoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl std::error::Error for RemoteError {}

impl From<Error> for RemoteError {
    fn from(error: Error) -> Self {
        match error {
            Error::ProtoTooOld { min } => Self::ProtoTooOld { min },
            Error::ProtoTooNew { max } => Self::ProtoTooNew { max },
            Error::Noise => Self::Crypto,
            Error::KeyMismatch => Self::KeyMismatch,
            Error::Unauthorized => Self::Unauthorized,
            Error::BadMessage => Self::BadMessage,
            Error::BadPayload => Self::BadPayload,
            Error::BadKey => Self::BadKey,
            Error::BadQr | Error::BadToken => Self::BadQr,
            Error::Expired => Self::Expired,
            Error::UnknownKind(_) | Error::BadFrame => Self::Frame,
            Error::TooLarge => Self::TooLarge,
            Error::Closed => Self::Closed,
            Error::Rng => Self::Rng,
            _ => Self::Crypto,
        }
    }
}
