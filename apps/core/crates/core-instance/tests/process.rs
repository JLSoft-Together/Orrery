use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

use core_instance::testdir::TempDir;
use core_instance::{acquire, read_info, AppInfo, Handler, Opened, Outcome, Second, INFO_FILE};

const HELPER_DIR: &str = "OCI_HELPER_DIR";
const HELPER_QUIT: &str = "OCI_HELPER_QUIT";
const WAIT: Duration = Duration::from_secs(15);

struct Printer {
    allow_quit: bool,
}

impl Handler for Printer {
    fn quit(&self, reason: &str, _timeout: Duration) -> bool {
        println!("OCI:quit:{reason}");
        if self.allow_quit {
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(150));
                std::process::exit(0);
            });
        }
        self.allow_quit
    }
    fn link(&self, url: &str) {
        println!("OCI:link:{url}");
    }
    fn show(&self) {
        println!("OCI:show");
    }
}

#[test]
fn helper_process() {
    let Ok(dir) = std::env::var(HELPER_DIR) else { return };
    let Ok(Outcome::Owner(mut guard)) = acquire(std::path::Path::new(&dir)) else {
        println!("OCI:not-owner");
        return;
    };
    let allow_quit = std::env::var(HELPER_QUIT).is_ok_and(|v| v == "1");
    guard.publish(AppInfo::new("preview", "5.0.0-preview.3"), Arc::new(Printer { allow_quit })).expect("publish");
    println!("OCI:ready");
    let mut sink = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut sink);
}

struct Helper {
    child: Child,
    lines: Receiver<String>,
}

impl Helper {
    fn start(dir: &std::path::Path, allow_quit: bool) -> Helper {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "helper_process", "--nocapture", "--test-threads=1"])
            .env(HELPER_DIR, dir)
            .env(HELPER_QUIT, if allow_quit { "1" } else { "0" })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn helper");
        let out = child.stdout.take().unwrap();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Some((_, rest)) = line.split_once("OCI:") {
                    let _ = tx.send(rest.to_owned());
                }
            }
        });
        let h = Helper { child, lines: rx };
        assert_eq!(h.next(), "ready");
        h
    }

    fn next(&self) -> String {
        self.lines.recv_timeout(WAIT).expect("helper line")
    }

    fn kill(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn peer_of(dir: &std::path::Path) -> core_instance::Peer {
    match acquire(dir).unwrap() {
        Outcome::Other(p) => p,
        Outcome::Owner(_) => panic!("expected another owner"),
    }
}

#[test]
fn two_processes_one_owner_and_lock_released_when_app_dies() {
    let dir = TempDir::new("proc-owner");
    let helper = Helper::start(dir.path(), false);
    let peer = peer_of(dir.path());
    let hello = peer.hello().unwrap();
    assert_eq!((hello.channel.as_str(), hello.pid), ("preview", helper.child.id()));
    peer.show().unwrap();
    assert_eq!(helper.next(), "show");
    peer.link("agent-monitor://focus?k=a&t=b").unwrap();
    assert_eq!(helper.next(), "link:agent-monitor://focus?k=a&t=b");
    let stale = read_info(&dir.path().join(INFO_FILE)).expect("info");
    helper.kill();
    let mut guard = match acquire(dir.path()).unwrap() {
        Outcome::Owner(g) => g,
        Outcome::Other(_) => panic!("lock not released after kill"),
    };
    assert_eq!(read_info(&dir.path().join(INFO_FILE)), Some(stale));
    guard.publish(AppInfo::new("stable", "5.0.0"), Arc::new(Printer { allow_quit: false })).unwrap();
    let fresh = read_info(&dir.path().join(INFO_FILE)).unwrap();
    assert_eq!(fresh.pid, std::process::id());
    drop(guard);
    assert!(read_info(&dir.path().join(INFO_FILE)).is_none());
}

#[test]
fn wrong_token_is_refused_across_processes() {
    let dir = TempDir::new("proc-token");
    let helper = Helper::start(dir.path(), false);
    let path = dir.path().join(INFO_FILE);
    let mut info = read_info(&path).unwrap();
    info.ctl_token = "0".repeat(64);
    std::fs::write(&path, serde_json::json!({"pid": info.pid, "channel": info.channel, "version": info.version, "ctlToken": info.ctl_token, "startedAt": info.started_at}).to_string()).unwrap();
    let peer = peer_of(dir.path());
    assert_eq!(peer.hello().unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    assert_eq!(peer.show().unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    assert!(helper.lines.recv_timeout(Duration::from_millis(300)).is_err());
}

#[test]
fn other_channel_icon_declined_then_accepted() {
    let me = AppInfo::new("stable", "5.0.0");
    let dir = TempDir::new("proc-decl");
    let helper = Helper::start(dir.path(), false);
    let peer = peer_of(dir.path());
    let asked = std::cell::Cell::new(0);
    let ask = |h: &core_instance::HelloReply| {
        asked.set(asked.get() + 1);
        h.channel == "preview"
    };
    assert!(matches!(core_instance::second_instance(&peer, &me, &Opened::Icon, false, &ask), Second::Declined));
    assert_eq!(helper.next(), "quit:channel-switch");
    assert!(matches!(core_instance::second_instance(&peer, &me, &Opened::Link("agent-monitor://focus".into()), false, &ask), Second::Done));
    assert_eq!(helper.next(), "link:agent-monitor://focus");
    assert_eq!(asked.get(), 1);
    drop(helper);

    let dir = TempDir::new("proc-quit");
    let helper = Helper::start(dir.path(), true);
    let peer = peer_of(dir.path());
    match core_instance::second_instance(&peer, &me, &Opened::Icon, false, &ask) {
        Second::Proceed(g) => assert_eq!(g.data_dir(), core_instance::Layout::new(dir.path()).dir),
        other => panic!("expected proceed, got {other:?}"),
    }
    assert_eq!(helper.next(), "quit:channel-switch");
}

#[test]
fn owner_without_ctl_is_not_responding() {
    let dir = TempDir::new("proc-silent");
    let Outcome::Owner(_guard) = acquire(dir.path()).unwrap() else { panic!("owner") };
    let Outcome::Other(peer) = acquire(dir.path()).unwrap() else { panic!("other") };
    let me = AppInfo::new("stable", "5.0.0");
    let started = std::time::Instant::now();
    assert!(matches!(core_instance::second_instance(&peer, &me, &Opened::Icon, false, &|_| true), Second::NotResponding));
    assert!(started.elapsed() >= Duration::from_millis(700));
    assert!(matches!(core_instance::second_instance(&peer, &me, &Opened::Icon, true, &|_| true), Second::LegacyRunning));
}
