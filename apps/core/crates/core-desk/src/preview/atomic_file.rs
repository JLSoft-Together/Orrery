use std::io::Write;
use std::path::{Path, PathBuf};

fn temp_sibling(abs: &Path) -> PathBuf {
    let name = abs.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    abs.with_file_name(format!(".{name}.orrery-revert-{}-{nanos}", std::process::id()))
}

pub fn replace_atomically(abs: &Path, bytes: &[u8], perms: std::fs::Permissions) -> Result<(), String> {
    let tmp = temp_sibling(abs);
    let written = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::set_permissions(&tmp, perms)?;
        std::fs::rename(&tmp, abs)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}
