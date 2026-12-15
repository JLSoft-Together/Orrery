use std::io::{self, ErrorKind, Read};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::{decode_mac, Inbox, PACKET_MAX};
use crate::sys_unix::{bind_private, my_uid, peer_uid};

const READ_TIMEOUT: Duration = Duration::from_secs(2);

pub enum Hold {
    Held(Listener),
    LegacyRunning,
}

pub struct Listener {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = UnixStream::connect(&self.path);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let _ = std::fs::remove_file(&self.path);
    }
}

pub fn legacy_alive(path: &Path) -> bool {
    UnixStream::connect(path).is_ok()
}

fn read_packet(stream: &mut UnixStream) -> Option<Vec<u8>> {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let mut buf = Vec::new();
    stream.take(PACKET_MAX as u64 + 1).read_to_end(&mut buf).ok()?;
    (buf.len() <= PACKET_MAX).then_some(buf)
}

pub fn hold(path: &Path, inbox: Arc<Inbox>) -> io::Result<Hold> {
    hold_as(path, my_uid(), inbox)
}

pub fn hold_as(path: &Path, expect_uid: u32, inbox: Arc<Inbox>) -> io::Result<Hold> {
    match UnixStream::connect(path) {
        Ok(_) => return Ok(Hold::LegacyRunning),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {}
        Err(e) => return Err(e),
    }
    let listener = bind_private(path)?;
    let stop = Arc::new(AtomicBool::new(false));
    let thread = std::thread::Builder::new().name("orrery-tauri-compat".into()).spawn({
        let stop = stop.clone();
        move || {
            for conn in listener.incoming() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = conn else { continue };
                if peer_uid(&stream) != Some(expect_uid) {
                    continue;
                }
                let packet = read_packet(&mut stream).and_then(|b| decode_mac(&b));
                inbox.deliver(packet, Instant::now());
            }
        }
    })?;
    Ok(Hold::Held(Listener { path: path.to_path_buf(), stop, thread: Some(thread) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compat::{default_link, encode_mac};
    use std::io::Write;
    use std::sync::Mutex;

    type Got = Arc<Mutex<Vec<Vec<String>>>>;

    fn inbox() -> (Arc<Inbox>, Got) {
        let got = Arc::new(Mutex::new(Vec::new()));
        let g = got.clone();
        (Arc::new(Inbox::new(Box::new(default_link), Box::new(move |a| g.lock().unwrap().push(a)))), got)
    }

    fn send(path: &Path, bytes: &[u8]) {
        let mut s = UnixStream::connect(path).unwrap();
        s.write_all(bytes).unwrap();
    }

    fn wait_for(got: &Got, n: usize) -> bool {
        let until = Instant::now() + Duration::from_secs(3);
        while Instant::now() < until {
            if got.lock().unwrap().len() >= n {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn compat_socket_accepts_same_uid_filtered_and_private() {
        let dir = crate::testdir::TempDir::new("compat-ok");
        let path = dir.path().join("si.sock");
        let (inbox, got) = inbox();
        let Hold::Held(listener) = hold(&path, inbox).unwrap() else { panic!("legacy?") };
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
        send(&path, &encode_mac("/Users/a", &args(&["/A/Orrery", "--hidden", "--inspect", "agent-monitor://focus?k=1"])));
        assert!(wait_for(&got, 1));
        assert_eq!(got.lock().unwrap()[0], args(&["--hidden", "agent-monitor://focus?k=1"]));
        send(&path, b"garbage-without-separator");
        send(&path, &vec![b'a'; PACKET_MAX + 10]);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(got.lock().unwrap().len(), 1);
        assert!(matches!(hold(&path, Arc::new(Inbox::new(Box::new(default_link), Box::new(|_| {})))).unwrap(), Hold::LegacyRunning));
        drop(listener);
        assert!(!path.exists());
    }

    #[test]
    fn compat_socket_rejects_other_uid() {
        let dir = crate::testdir::TempDir::new("compat-uid");
        let path = dir.path().join("si.sock");
        let (inbox, got) = inbox();
        let Hold::Held(_listener) = hold_as(&path, my_uid().wrapping_add(1), inbox).unwrap() else { panic!("legacy?") };
        send(&path, &encode_mac("/", &args(&["agent-monitor://focus?k=1"])));
        std::thread::sleep(Duration::from_millis(300));
        assert!(got.lock().unwrap().is_empty());
    }

    #[test]
    fn stale_socket_file_is_replaced() {
        let dir = crate::testdir::TempDir::new("compat-stale");
        let path = dir.path().join("si.sock");
        drop(std::os::unix::net::UnixListener::bind(&path).unwrap());
        assert!(path.exists());
        assert!(!legacy_alive(&path));
        let (inbox, _got) = inbox();
        assert!(matches!(hold(&path, inbox).unwrap(), Hold::Held(_)));
    }
}
