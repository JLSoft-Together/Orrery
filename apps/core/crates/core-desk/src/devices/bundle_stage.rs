use super::bundle::{Archive, BundleError};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const PREFIX: &str = "orrery-bundle-";
pub const STALE: Duration = Duration::from_secs(3600);
const MARGIN: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct Quota {
    pub total: u64,
    pub free: Option<u64>,
}

impl Quota {
    pub fn admit(&self, need: u64) -> Result<(), BundleError> {
        if need > self.total {
            return Err(BundleError::TooLarge);
        }
        if self.free.is_some_and(|free| need.saturating_add(MARGIN) > free) {
            return Err(BundleError::DiskFull);
        }
        Ok(())
    }
}

pub struct Staging {
    dir: PathBuf,
    used: u64,
    max: u64,
}

impl Staging {
    pub fn create(base: &Path, max: u64) -> Result<Staging, BundleError> {
        let mut raw = [0u8; 8];
        getrandom::fill(&mut raw).map_err(|_| BundleError::Io)?;
        let dir = base.join(format!("{PREFIX}{:016x}", u64::from_le_bytes(raw)));
        #[cfg(unix)]
        let builder = {
            let mut b = std::fs::DirBuilder::new();
            std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
            b
        };
        #[cfg(not(unix))]
        let builder = std::fs::DirBuilder::new();
        builder.create(&dir).map_err(|_| BundleError::Io)?;
        Ok(Staging { dir, used: 0, max })
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    pub fn take(&mut self, archive: &mut Archive, entry: &str, name: &str) -> Result<PathBuf, BundleError> {
        let size = archive.find(entry).ok_or(BundleError::Bad)?.size;
        if self.used.saturating_add(size) > self.max {
            return Err(BundleError::TooLarge);
        }
        let dest = self.dir.join(name);
        self.used += archive.extract(entry, &dest)?;
        Ok(dest)
    }

    pub fn alive(&self) {
        let marker = self.dir.join(".alive");
        let _ = std::fs::write(&marker, b"");
        let _ = std::fs::remove_file(marker);
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[cfg(unix)]
fn owned(meta: &std::fs::Metadata) -> bool {
    std::os::unix::fs::MetadataExt::uid(meta) == unsafe { libc::geteuid() }
}

#[cfg(not(unix))]
fn owned(_: &std::fs::Metadata) -> bool {
    true
}

fn ours(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|hex| hex.len() == 16 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

pub fn sweep(base: &Path, now: SystemTime) -> usize {
    let Ok(entries) = std::fs::read_dir(base) else { return 0 };
    entries
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(ours))
        .filter(|e| {
            std::fs::symlink_metadata(e.path())
                .is_ok_and(|m| m.is_dir() && owned(&m) && m.modified().ok().and_then(|at| now.duration_since(at).ok()).is_some_and(|age| age > STALE))
        })
        .filter(|e| std::fs::remove_dir_all(e.path()).is_ok())
        .count()
}

#[cfg(unix)]
pub fn free_space(path: &Path) -> Option<u64> {
    let c = std::ffi::CString::new(std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str())).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0).then(|| (s.f_bavail as u64).saturating_mul(s.f_frsize as u64))
}

#[cfg(windows)]
pub fn free_space(path: &Path) -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = std::os::windows::ffi::OsStrExt::encode_wide(path.as_os_str()).chain([0]).collect();
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    (unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) } != 0).then_some(avail)
}
