use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn plain(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    for pre in ["\\\\?\\", "\\??\\"] {
        if let Some(rest) = s.strip_prefix(pre) {
            let b = rest.as_bytes();
            if b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') {
                return PathBuf::from(rest);
            }
            if rest.len() >= 4 && rest[..3].eq_ignore_ascii_case("UNC") && (b[3] == b'\\' || b[3] == b'/') {
                return PathBuf::from(format!("\\\\{}", &rest[4..]));
            }
        }
    }
    p.to_path_buf()
}

pub fn path_key(p: &Path) -> String {
    let s = plain(p).to_string_lossy().into_owned();
    if cfg!(windows) {
        let s = s.replace('/', "\\").to_lowercase();
        s.trim_end_matches('\\').to_string()
    } else {
        s.trim_end_matches('/').to_string()
    }
}

pub fn same_path(a: &Path, b: &Path) -> bool {
    path_key(a) == path_key(b)
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn DeviceIoControl(h: *mut c_void, code: u32, inbuf: *const c_void, inlen: u32, outbuf: *mut c_void, outlen: u32, ret: *mut u32, ov: *mut c_void) -> i32;
    }
}

#[cfg(windows)]
fn drive_absolute(t: &str) -> bool {
    let b = t.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

#[cfg(windows)]
pub fn junction(target: &Path, link: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::CreateFileW;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const OPEN_EXISTING: u32 = 3;
    const FLAGS: u32 = 0x0020_0000 | 0x0200_0000;
    const FSCTL_SET_REPARSE_POINT: u32 = 0x0009_00A4;
    const TAG_MOUNT_POINT: u32 = 0xA000_0003;
    let t = plain(target).to_string_lossy().replace('/', "\\");
    if !drive_absolute(&t) || t.contains('\0') {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "junction target"));
    }
    let sub: Vec<u16> = format!("\\??\\{t}").encode_utf16().collect();
    let print: Vec<u16> = t.encode_utf16().collect();
    let (sub_bytes, print_bytes) = (sub.len() * 2, print.len() * 2);
    let data_len = 8 + sub_bytes + 2 + print_bytes + 2;
    if data_len > 16 * 1024 - 8 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "junction target"));
    }
    let mut buf: Vec<u8> = Vec::with_capacity(8 + data_len);
    buf.extend(TAG_MOUNT_POINT.to_le_bytes());
    buf.extend((data_len as u16).to_le_bytes());
    buf.extend(0u16.to_le_bytes());
    buf.extend(0u16.to_le_bytes());
    buf.extend((sub_bytes as u16).to_le_bytes());
    buf.extend(((sub_bytes + 2) as u16).to_le_bytes());
    buf.extend((print_bytes as u16).to_le_bytes());
    for u in sub.iter().chain(std::iter::once(&0u16)).chain(print.iter()).chain(std::iter::once(&0u16)) {
        buf.extend(u.to_le_bytes());
    }
    fs::create_dir(link)?;
    let wide: Vec<u16> = link.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let h = unsafe { CreateFileW(wide.as_ptr(), GENERIC_WRITE, 0, std::ptr::null(), OPEN_EXISTING, FLAGS, std::ptr::null_mut()) };
    if h == INVALID_HANDLE_VALUE {
        let e = io::Error::last_os_error();
        let _ = fs::remove_dir(link);
        return Err(e);
    }
    let mut ret = 0u32;
    let ok = unsafe { win::DeviceIoControl(h, FSCTL_SET_REPARSE_POINT, buf.as_ptr().cast(), buf.len() as u32, std::ptr::null_mut(), 0, &mut ret, std::ptr::null_mut()) };
    let e = io::Error::last_os_error();
    unsafe { CloseHandle(h) };
    if ok == 0 {
        let _ = fs::remove_dir(link);
        return Err(e);
    }
    Ok(())
}

#[cfg(unix)]
pub fn symlink_dir(target: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

pub fn dir_link(target: &Path, link: &Path) -> io::Result<()> {
    #[cfg(windows)]
    return junction(target, link);
    #[cfg(unix)]
    return symlink_dir(target, link);
}

pub fn hard_link(existing: &Path, link: &Path) -> io::Result<()> {
    fs::hard_link(existing, link)
}

#[cfg(windows)]
fn file_id(p: &Path) -> io::Result<(u32, u64)> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION};
    let f = fs::OpenOptions::new().access_mode(0).share_mode(7).custom_flags(0x0200_0000).open(p)?;
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetFileInformationByHandle(f.as_raw_handle() as _, &mut info) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((info.dwVolumeSerialNumber, (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow)))
}

#[cfg(unix)]
fn file_id(p: &Path) -> io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let m = fs::metadata(p)?;
    Ok((m.dev(), m.ino()))
}

pub fn same_file(a: &Path, b: &Path) -> io::Result<bool> {
    Ok(file_id(a)? == file_id(b)?)
}

#[cfg(windows)]
pub fn is_link_dir(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink() && m.file_attributes() & 0x10 != 0)
}

#[cfg(unix)]
pub fn is_link_dir(p: &Path) -> bool {
    let link = fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
    link && fs::metadata(p).map(|m| m.is_dir()).unwrap_or(true)
}

pub fn is_link(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink())
}

pub fn remove_link_dir(p: &Path) -> io::Result<()> {
    if !is_link_dir(p) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a link"));
    }
    #[cfg(windows)]
    return fs::remove_dir(p);
    #[cfg(unix)]
    return fs::remove_file(p);
}

pub fn remove_link(p: &Path) -> io::Result<()> {
    if is_link_dir(p) {
        return remove_link_dir(p);
    }
    if !is_link(p) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a link"));
    }
    fs::remove_file(p)
}

pub fn link_target(p: &Path) -> Option<PathBuf> {
    fs::read_link(p).ok().map(|t| plain(&t))
}

pub fn points_to(link: &Path, target: &Path) -> bool {
    link_target(link).is_some_and(|t| same_path(&t, target))
}
