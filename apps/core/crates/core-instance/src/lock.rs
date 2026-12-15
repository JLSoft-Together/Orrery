use std::fs::{File, OpenOptions, TryLockError};
use std::io;

use crate::paths::Layout;

#[cfg(windows)]
pub struct Mutex(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
unsafe impl Send for Mutex {}
#[cfg(windows)]
unsafe impl Sync for Mutex {}

#[cfg(windows)]
impl Drop for Mutex {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

#[cfg(windows)]
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
pub fn create_mutex(name: &str) -> io::Result<Option<Mutex>> {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    let w = wide(name);
    let h = unsafe { CreateMutexW(std::ptr::null(), 0, w.as_ptr()) };
    let last = unsafe { GetLastError() };
    if h.is_null() {
        return Err(io::Error::from_raw_os_error(last as i32));
    }
    if last == ERROR_ALREADY_EXISTS {
        unsafe { CloseHandle(h) };
        return Ok(None);
    }
    Ok(Some(Mutex(h)))
}

#[cfg(windows)]
pub fn mutex_exists(name: &str) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
    let w = wide(name);
    let h = unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, w.as_ptr()) };
    if h.is_null() {
        return false;
    }
    unsafe { CloseHandle(h) };
    true
}

pub struct Lock {
    _file: File,
    #[cfg(windows)]
    _mutex: Mutex,
}

fn open_lock_file(layout: &Layout) -> io::Result<File> {
    std::fs::create_dir_all(&layout.dir)?;
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.open(layout.lock())
}

fn lock_file(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

#[cfg(unix)]
pub fn try_lock(layout: &Layout) -> io::Result<Option<Lock>> {
    let file = open_lock_file(layout)?;
    Ok(lock_file(&file)?.then_some(Lock { _file: file }))
}

#[cfg(windows)]
pub fn try_lock(layout: &Layout) -> io::Result<Option<Lock>> {
    let Some(mutex) = create_mutex(&layout.mutex())? else { return Ok(None) };
    let file = open_lock_file(layout)?;
    Ok(lock_file(&file)?.then_some(Lock { _file: file, _mutex: mutex }))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::fd::AsRawFd;

    #[test]
    fn lock_is_exclusive_and_not_inherited() {
        let dir = crate::testdir::TempDir::new("lock");
        let layout = Layout::new(dir.path());
        let held = try_lock(&layout).unwrap().expect("first lock");
        let flags = unsafe { libc::fcntl(held._file.as_raw_fd(), libc::F_GETFD) };
        assert!(flags & libc::FD_CLOEXEC != 0);
        assert!(try_lock(&layout).unwrap().is_none());
        drop(held);
        assert!(try_lock(&layout).unwrap().is_some());
    }
}
