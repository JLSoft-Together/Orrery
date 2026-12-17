use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::io::FromRawHandle;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, ERROR_PIPE_CONNECTED, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows_sys::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use crate::ctl::{read_line, spawn_conn, Server, Shared};
use crate::lock::wide;

const ERROR_PIPE_BUSY: i32 = 231;
const BUSY_WAIT: Duration = Duration::from_millis(50);

struct Owned(HANDLE);

unsafe impl Send for Owned {}

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            unsafe { CloseHandle(self.0) };
        }
    }
}

fn user_sid() -> Option<String> {
    let mut tok: HANDLE = std::ptr::null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok) } == 0 {
        return None;
    }
    let tok = Owned(tok);
    let mut buf = vec![0u8; std::mem::size_of::<TOKEN_USER>() + 256];
    let mut got = 0u32;
    if unsafe { GetTokenInformation(tok.0, TokenUser, buf.as_mut_ptr().cast(), buf.len() as u32, &mut got) } == 0 {
        return None;
    }
    let user = unsafe { std::ptr::read_unaligned(buf.as_ptr().cast::<TOKEN_USER>()) };
    let mut s: *mut u16 = std::ptr::null_mut();
    if unsafe { ConvertSidToStringSidW(user.User.Sid, &mut s) } == 0 || s.is_null() {
        return None;
    }
    let mut n = 0;
    while unsafe { *s.add(n) } != 0 {
        n += 1;
    }
    let out = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(s, n) });
    unsafe { LocalFree(s.cast()) };
    Some(out)
}

pub fn user_only_sddl(sid: &str) -> String {
    format!("D:P(A;;GA;;;{sid})")
}

fn create_pipe(name: &[u16], first: bool, sd: *mut c_void) -> io::Result<HANDLE> {
    let sa = SECURITY_ATTRIBUTES { nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: sd, bInheritHandle: 0 };
    let open = PIPE_ACCESS_DUPLEX | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    let h = unsafe { CreateNamedPipeW(name.as_ptr(), open, mode, PIPE_UNLIMITED_INSTANCES, 4096, 4096, 0, &sa) };
    if h == INVALID_HANDLE_VALUE {
        return Err(io::Error::from_raw_os_error(unsafe { GetLastError() } as i32));
    }
    Ok(h)
}

struct Descriptor(*mut c_void);

unsafe impl Send for Descriptor {}

impl Drop for Descriptor {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

fn descriptor() -> io::Result<Descriptor> {
    let sid = user_sid().ok_or_else(|| io::Error::other("no user sid"))?;
    let sddl = wide(&user_only_sddl(&sid));
    let mut sd: *mut c_void = std::ptr::null_mut();
    if unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut sd, std::ptr::null_mut()) } == 0 {
        return Err(io::Error::other("pipe acl"));
    }
    Ok(Descriptor(sd))
}

pub fn start(pipe: &str, shared: Arc<Shared>) -> io::Result<Server> {
    let sd = descriptor()?;
    let name = wide(pipe);
    let first = create_pipe(&name, true, sd.0)?;
    let first = Owned(first);
    let wake_name = pipe.to_owned();
    let thread = std::thread::Builder::new().name("orrery-ctl".into()).spawn({
        let shared = shared.clone();
        move || {
            let sd = sd;
            let mut next = Some(first);
            loop {
                let h = match next.take() {
                    Some(h) => h,
                    None => match create_pipe(&name, false, sd.0) {
                        Ok(h) => Owned(h),
                        Err(_) => break,
                    },
                };
                let ok = unsafe { ConnectNamedPipe(h.0, std::ptr::null_mut()) } != 0 || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED;
                if shared.stop.load(Ordering::SeqCst) {
                    break;
                }
                if !ok {
                    continue;
                }
                let raw = h.0;
                std::mem::forget(h);
                let file = unsafe { File::from_raw_handle(raw) };
                spawn_conn(file, &shared);
            }
        }
    })?;
    Ok(Server {
        shared,
        wake: Box::new(move || {
            let _ = OpenOptions::new().read(true).write(true).open(&wake_name);
        }),
        thread: Some(thread),
        cleanup: Vec::new(),
    })
}

fn open_client(pipe: &str, until: Instant) -> io::Result<File> {
    loop {
        match OpenOptions::new().read(true).write(true).open(pipe) {
            Ok(f) => return Ok(f),
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) && Instant::now() < until => std::thread::sleep(BUSY_WAIT),
            Err(e) => return Err(e),
        }
    }
}

pub fn allow_foreground(pid: u32) {
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid) };
}

pub fn exchange(pipe: &str, line: &str, _read: Duration) -> io::Result<String> {
    let mut f = open_client(pipe, Instant::now() + Duration::from_secs(2))?;
    f.write_all(line.as_bytes())?;
    f.write_all(b"\n")?;
    f.flush()?;
    read_line(&mut f)
}
