use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Instant;

use serde_json::json;

use super::*;
use crate::core::ShellKind;
use crate::testing::{temp_core, FakeUi, FakeWorkspace};

const LINK: &str = "agent-monitor://focus?k=a";

fn opts(dir: &Path, channel: &str, args: &[&str]) -> InstanceOptions {
    InstanceOptions {
        data_dir: dir.to_path_buf(),
        app: AppInfo::new(channel, "5.0.0"),
        args: args.iter().map(|a| a.to_string()).collect(),
        legacy_running: false,
        compat_socket: None,
        no_single: false,
    }
}

fn never(_: &HelloReply) -> bool {
    false
}

fn yes(_: &HelloReply) -> bool {
    true
}

fn owner(start: InstanceStart) -> Instance {
    match start {
        InstanceStart::Owner(i) => *i,
        other => panic!("not owner: {}", other.kind()),
    }
}

fn events() -> (CtlSink, mpsc::Receiver<CtlEvent>) {
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    (
        Arc::new(move |e| {
            let _ = lock(&tx).send(e);
        }),
        rx,
    )
}

fn next(rx: &mpsc::Receiver<CtlEvent>) -> CtlEvent {
    rx.recv_timeout(Duration::from_secs(10)).expect("ctl event")
}

fn instance_dir(tag: &str) -> PathBuf {
    let dir = crate::config::test_temp_dir().join(format!("hc-inst-{tag}-{}-{}", std::process::id(), crate::config::random_hex(3)));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn second_instance_show_and_link_reach_the_core() {
    let (core, cdir) = temp_core("inst-show");
    let ui = Arc::new(FakeUi::new().with_main(false));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    let dir = instance_dir("show");
    let first = owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap());
    assert!(first.is_held() && !first.is_published() && !first.compat_held());
    let (sink, rx) = events();
    first.publish(&core, sink.clone()).unwrap();
    first.publish(&core, sink).unwrap();
    assert!(first.is_published());
    assert_eq!(acquire(&opts(&dir, "stable", &[]), &never).unwrap().kind(), "done");
    assert_eq!(next(&rx), CtlEvent::Show);
    assert!(ui.shown.load(Ordering::SeqCst) >= 1);
    assert_eq!(acquire(&opts(&dir, "preview", &["--hidden", LINK]), &never).unwrap().kind(), "done");
    assert_eq!(next(&rx), CtlEvent::Link(LINK.into()));
    assert_eq!(core.links.waiting(), 1);
    assert_eq!(acquire(&opts(&dir, "stable", &["--hidden"]), &never).unwrap().kind(), "done");
    assert_eq!(acquire(&opts(&dir, "preview", &[]), &never).unwrap().kind(), "done");
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    first.release();
    assert!(!first.is_held() && !first.is_published());
    assert!(first.publish(&core, events().0).is_err());
    let again = owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap());
    drop(again);
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(cdir);
}

#[test]
fn quit_from_another_channel_goes_through_confirm_quit() {
    if std::env::var(crate::hosts::confirm::E2E_CONFIRM).is_ok() {
        return;
    }
    let (core, cdir) = temp_core("inst-quit");
    std::fs::create_dir_all(&cdir).unwrap();
    let ui = Arc::new(FakeUi::new().with_main(true));
    ui.answer_confirm(Some(2));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new().online())));
    let host: crate::desk_wire::HostCall = Arc::new(|_, method, _| Err(format!("no host for {method}")));
    crate::desk_wire::wire(&core, crate::desk_wire::boot(&crate::desk_wire::env_for(&cdir, "9.9.9")), host, Arc::new(|_, _| {}));
    core.editor_dirty("main", &json!([{"name": "a.ts", "path": "/w/a.ts"}]), &json!(false));
    let dir = instance_dir("quit");
    let first = Arc::new(owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap()));
    let (sink, rx) = events();
    first.publish(&core, sink).unwrap();
    assert_eq!(acquire(&opts(&dir, "preview", &[]), &yes).unwrap().kind(), "declined");
    assert!(!crate::testing::lock(&ui.confirms).is_empty());
    assert!(rx.try_recv().is_err());
    core.editor_dirty("main", &json!([]), &json!(false));
    let releaser = std::thread::spawn({
        let first = first.clone();
        move || {
            let ev = next(&rx);
            first.release();
            ev
        }
    });
    let started = Instant::now();
    let second = owner(acquire(&opts(&dir, "preview", &[]), &yes).unwrap());
    assert_eq!(releaser.join().unwrap(), CtlEvent::Quit);
    assert!(second.is_held());
    assert!(started.elapsed() < Duration::from_secs(20));
    drop(second);
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(cdir);
}

#[test]
fn quitting_core_answers_quitting_without_asking() {
    let (core, cdir) = temp_core("inst-quitting");
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    core.quitting.store(true, Ordering::SeqCst);
    let (sink, rx) = events();
    let ctl = Ctl::with_core(&core, sink);
    assert!(ctl.quit("channel-switch", Duration::from_secs(1)));
    assert!(rx.try_recv().is_err());
    assert!(crate::testing::lock(&ui.confirms).is_empty());
    let (sink, rx) = events();
    let gone = Ctl { core: Weak::new(), sink, headless: false, quit_ask: None };
    assert!(!gone.quit("channel-switch", Duration::from_secs(1)));
    gone.show();
    gone.link(LINK);
    assert!(rx.try_recv().is_err());
    let _ = std::fs::remove_dir_all(cdir);
}

#[test]
fn legacy_and_no_single_outcomes() {
    let dir = instance_dir("legacy");
    let mut o = opts(&dir, "stable", &[]);
    o.legacy_running = true;
    assert_eq!(acquire(&o, &never).unwrap().kind(), "legacy-running");
    let first = owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap());
    let mut ns = opts(&dir, "stable", &[]);
    ns.no_single = true;
    assert_eq!(acquire(&ns, &never).unwrap().kind(), "in-use");
    assert_eq!(acquire(&opts(&dir, "stable", &[]), &never).unwrap().kind(), "not-responding");
    let mut legacy_other = opts(&dir, "stable", &[]);
    legacy_other.legacy_running = true;
    assert_eq!(acquire(&legacy_other, &never).unwrap().kind(), "legacy-running");
    drop(first);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn gates_and_link_filter() {
    assert!(no_single_gate(true, Some("1")));
    for (iso, flag) in [(false, Some("1")), (true, None), (true, Some("0"))] {
        assert!(!no_single_gate(iso, flag));
    }
    assert_eq!(compat_socket_for(false, false), None);
    assert_eq!(compat_socket_for(true, true), None);
    if cfg!(target_os = "macos") {
        assert_eq!(compat_socket_for(true, false), Some(PathBuf::from("/tmp/dev_ccm_monitor_si.sock")));
    }
    assert!(InstanceOptions::new(PathBuf::from("/x"), "dev", "1", vec![], false).compat_socket.is_none());
    assert!(is_link(LINK));
    assert!(!is_link("agent-monitor://nope"));
    assert!(!is_link("--hidden"));
    assert!(is_link("orrery://session/m/1"));
    assert!(!is_link("orrery://other/m/1"));
    assert!(!is_link("http://x"));
}

#[test]
fn second_instance_forwards_session_links() {
    let dir = instance_dir("session-link");
    let first = owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap());
    let (sink, rx) = events();
    first.publish_headless(sink, None).unwrap();
    let url = "orrery://session/m/1";
    assert_eq!(acquire(&opts(&dir, "stable", &["--hidden", url, "http://evil"]), &never).unwrap().kind(), "done");
    assert_eq!(next(&rx), CtlEvent::Link(url.into()));
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    drop(first);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn second_instance_forwards_every_link_in_order_and_keeps_the_newest_ten() {
    let dir = instance_dir("many-links");
    let first = owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap());
    let (sink, rx) = events();
    first.publish_headless(sink, None).unwrap();
    let urls: Vec<String> = (0..12).map(|i| format!("agent-monitor://focus?k={i}")).collect();
    let three: Vec<&str> = urls.iter().take(3).map(String::as_str).collect();
    assert_eq!(acquire(&opts(&dir, "preview", &[&["--hidden"], &three[..]].concat()), &never).unwrap().kind(), "done");
    for url in &urls[..3] {
        assert_eq!(next(&rx), CtlEvent::Link(url.clone()));
    }
    let all: Vec<&str> = urls.iter().map(String::as_str).collect();
    assert_eq!(acquire(&opts(&dir, "stable", &all), &never).unwrap().kind(), "done");
    for url in &urls[2..] {
        assert_eq!(next(&rx), CtlEvent::Link(url.clone()));
    }
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    drop(first);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn headless_publish_forwards_show_and_link_without_a_core() {
    let dir = instance_dir("headless");
    let first = owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap());
    let (sink, rx) = events();
    first.publish_headless(sink.clone(), None).unwrap();
    first.publish_headless(sink, None).unwrap();
    assert!(first.is_published());
    assert_eq!(acquire(&opts(&dir, "stable", &[]), &never).unwrap().kind(), "done");
    assert_eq!(next(&rx), CtlEvent::Show);
    assert_eq!(acquire(&opts(&dir, "preview", &[LINK]), &never).unwrap().kind(), "done");
    assert_eq!(next(&rx), CtlEvent::Link(LINK.into()));
    drop(first);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn headless_quit_answers_without_confirm_quit_or_through_the_callback() {
    let (sink, rx) = events();
    let plain = Ctl::headless(sink, None);
    assert!(plain.quit("channel-switch", Duration::from_secs(1)));
    assert_eq!(next(&rx), CtlEvent::Quit);
    let (sink, rx) = events();
    let refuse = Ctl::headless(sink, Some(Arc::new(|_| false)));
    assert!(!refuse.quit("channel-switch", Duration::from_secs(1)));
    assert!(rx.try_recv().is_err());
    let (sink, rx) = events();
    let asked = Arc::new(Mutex::new(None));
    let seen = asked.clone();
    let accept = Ctl::headless(sink, Some(Arc::new(move |t| {
        *lock(&seen) = Some(t);
        true
    })));
    assert!(accept.quit("channel-switch", Duration::from_secs(5)));
    assert_eq!(next(&rx), CtlEvent::Quit);
    assert_eq!(*lock(&asked), Some(Duration::from_secs(5)));
}

#[test]
fn headless_quit_from_another_channel_reaches_the_sink() {
    let dir = instance_dir("headless-quit");
    let first = Arc::new(owner(acquire(&opts(&dir, "stable", &[]), &never).unwrap()));
    let (sink, rx) = events();
    first.publish_headless(sink, None).unwrap();
    let releaser = std::thread::spawn({
        let first = first.clone();
        move || {
            let ev = next(&rx);
            first.release();
            ev
        }
    });
    let second = owner(acquire(&opts(&dir, "preview", &[]), &yes).unwrap());
    assert_eq!(releaser.join().unwrap(), CtlEvent::Quit);
    assert!(second.is_held());
    drop(second);
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn compat_socket_forwards_filtered_args() {
    use core_instance::compat::encode_mac;
    use std::io::Write;
    use std::os::unix::net::{UnixListener, UnixStream};
    let (core, cdir) = temp_core("inst-compat");
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    let dir = instance_dir("compat");
    let sock = std::env::temp_dir().join(format!("oc-{}-{}.sock", std::process::id(), crate::config::random_hex(3)));
    let _ = std::fs::remove_file(&sock);
    let mut o = opts(&dir, "stable", &[]);
    o.compat_socket = Some(sock.clone());
    let first = owner(acquire(&o, &never).unwrap());
    let (sink, rx) = events();
    first.publish(&core, sink).unwrap();
    assert!(first.compat_held());
    let send = |args: &[&str]| {
        let mut s = UnixStream::connect(&sock).unwrap();
        s.write_all(&encode_mac("/tmp", &args.iter().map(|a| a.to_string()).collect::<Vec<_>>())).unwrap();
    };
    send(&["--hidden", LINK, "--evil", "agent-monitor://nope"]);
    assert_eq!(next(&rx), CtlEvent::Link(LINK.into()));
    send(&["--hidden"]);
    send(&[]);
    assert_eq!(next(&rx), CtlEvent::Show);
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    first.release();
    assert!(!first.compat_held() && !sock.exists());
    let dir2 = instance_dir("compat-legacy");
    let held = UnixListener::bind(&sock).unwrap();
    let mut legacy = opts(&dir2, "stable", &[]);
    legacy.compat_socket = Some(sock.clone());
    assert_eq!(acquire(&legacy, &never).unwrap().kind(), "legacy-running");
    drop(held);
    let _ = std::fs::remove_file(&sock);
    for d in [dir, dir2, cdir] {
        let _ = std::fs::remove_dir_all(d);
    }
}
