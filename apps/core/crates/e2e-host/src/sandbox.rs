use crate::config::SANDBOX_MARKER;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxError {
    NoDataDir,
    OutsideTemp,
    NoMarker,
}

pub fn verify(data_dir: &Path, temp_root: &Path) -> Result<(), SandboxError> {
    let data = data_dir.canonicalize().map_err(|_| SandboxError::NoDataDir)?;
    let temp = temp_root.canonicalize().map_err(|_| SandboxError::OutsideTemp)?;
    if data == temp || !data.starts_with(&temp) {
        return Err(SandboxError::OutsideTemp);
    }
    if !data.join(SANDBOX_MARKER).is_file() {
        return Err(SandboxError::NoMarker);
    }
    Ok(())
}
