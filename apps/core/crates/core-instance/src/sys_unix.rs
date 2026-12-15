use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use crate::ctl::{read_line, spawn_conn, Server, Shared};

pub const READ_TIMEOUT: Duration = Duration::from_secs(5);

pub fn my_uid() -> u32 {
    unsafe { libc::getuid() }
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
pub fn peer_uid(stream: &UnixStream) -> Option<u32> {
    let (mut uid, mut gid) = (0, 0);
    let rc = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) };
    (rc == 0).then_some(uid)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn peer_uid(stream: &UnixStream) -> Option<u32> {
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    let rc = unsafe { libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut cred as *mut libc::ucred).cast(), &mut len) };
    (rc == 0).then_some(cred.uid)
}

pub fn bind_private(path: &Path) -> io::Result<UnixListener> {
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

pub fn start(path: &Path, shared: Arc<Shared>) -> io::Result<Server> {
    let listener = bind_private(path)?;
    let me = my_uid();
    let wake_path = path.to_path_buf();
    let thread = std::thread::Builder::new().name("orrery-ctl".into()).spawn({
        let shared = shared.clone();
        move || {
            for conn in listener.incoming() {
                if shared.stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = conn else { continue };
                if peer_uid(&stream) != Some(me) {
                    continue;
                }
                let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
                spawn_conn(stream, &shared);
            }
        }
    })?;
    Ok(Server {
        shared,
        wake: Box::new(move || {
            let _ = UnixStream::connect(&wake_path);
        }),
        thread: Some(thread),
        cleanup: vec![path.to_path_buf()],
    })
}

pub fn exchange(path: &Path, line: &str, read: Duration) -> io::Result<String> {
    let mut stream = UnixStream::connect(path)?;
    stream.set_read_timeout(Some(read))?;
    stream.set_write_timeout(Some(READ_TIMEOUT))?;
    stream.write_all(line.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()?;
    read_line(&mut stream)
}
