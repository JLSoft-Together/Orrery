use super::qr::b64_decode;
use std::path::PathBuf;

pub fn write_png(dir: &std::path::Path, serial: &str, b64: &str) -> Option<PathBuf> {
    let bytes = b64_decode(b64)?;
    std::fs::create_dir_all(dir).ok()?;
    let safe: String = serial.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let path = dir.join(format!("{safe}-{}.png", jiff::Timestamp::now().as_millisecond()));
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}
