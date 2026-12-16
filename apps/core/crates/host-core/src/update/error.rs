#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateError {
    BadFeed,
    WrongChannel,
    NoAsset,
    NotNewer,
    OsTooOld,
    BadUrl,
    BadName,
    NoKey,
    BadKey,
    BadSignature,
    KeyMismatch,
    SignatureMissing,
    ShaMissing,
    ShaMismatch,
    TooLarge,
    Io,
}

impl UpdateError {
    pub fn code(self) -> &'static str {
        match self {
            UpdateError::BadFeed => "feed",
            UpdateError::WrongChannel => "channel",
            UpdateError::NoAsset => "no-asset",
            UpdateError::NotNewer => "not-newer",
            UpdateError::OsTooOld => "min-os",
            UpdateError::BadUrl => "download",
            UpdateError::BadName => "asset-name",
            UpdateError::NoKey => "no-key",
            UpdateError::BadKey => "bad-key",
            UpdateError::BadSignature => "signature",
            UpdateError::KeyMismatch => "signature",
            UpdateError::SignatureMissing => "signature",
            UpdateError::ShaMissing => "no-digest",
            UpdateError::ShaMismatch => "digest",
            UpdateError::TooLarge => "download",
            UpdateError::Io => "install",
        }
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for UpdateError {}
