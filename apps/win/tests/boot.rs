use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use core_instance::compat::{HIDDEN_ARG, PACKET_MAX, WM_COPYDATA_NUL, decode_win, encode_win, filter_args};
use orrery_win::boot::args::{SourceKind, parse};
use orrery_win::boot::{crash, fatal, log, single, tauri_compat};
use orrery_win::os::OsEvent;
use ui_base::i18n::Locale;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("orrery-win-boot-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn args_parse_flags_and_ignore_unknown() {
    let o = parse(s(&["--fixture", "--theme=galaxy", "--locale=vi", "--size=1200x800", "--open=a,b", "--hidden", "--bogus"]));
    assert_eq!(o.source, SourceKind::Fixture);
    assert_eq!(o.size, (1200.0, 800.0));
    assert_eq!(o.open, ["a", "b"]);
    assert_eq!(parse(s(&["--size=9x9"])).size, (640.0, 400.0));
    assert_eq!(parse(s(&["--size=bad"])).size, (1440.0, 900.0));
    assert_eq!(parse(s(&["--core=127.0.0.1:9"])).source, SourceKind::DevCore(Some("127.0.0.1:9".into())));
    assert_eq!(parse(s(&["--load=999x99"])).source, SourceKind::Load { sessions: 200, agents: 20 });
}

#[test]
fn mutex_names_follow_release_identifier_and_channel() {
    let n = tauri_compat::names();
    assert_eq!(n.mutex, "dev.ccm.monitor-sim");
    assert_eq!(n.class, "dev.ccm.monitor-sic");
    assert_eq!(n.window, "dev.ccm.monitor-siw");
    assert_ne!(n.mutex, core_instance::compat::tauri_names("dev.ccm.orrery.shell").mutex);
    assert!(tauri_compat::enabled_for(true, false));
    assert!(!tauri_compat::enabled_for(false, false));
    assert!(!tauri_compat::enabled_for(true, true));
}

#[test]
fn copydata_roundtrip_and_limits() {
    assert_eq!(WM_COPYDATA_NUL, 1543);
    let argv = s(&["C:\\Orrery.exe", "--hidden", "orrery://session/m/1"]);
    let bytes = encode_win("C:\\Users\\a", &argv);
    let mut expected = b"C:\\Users\\a".to_vec();
    for a in &argv {
        expected.push(0);
        expected.extend_from_slice(a.as_bytes());
    }
    assert_eq!(bytes, expected);
    assert_eq!(decode_win(&bytes), Some(("C:\\Users\\a".to_owned(), argv)));
    assert_eq!(decode_win(&vec![b'a'; PACKET_MAX + 1]), None);
    assert_eq!(decode_win(b"no-nul"), None);
}

#[test]
fn arg_filter_keeps_only_links_and_hidden() {
    let kept = filter_args(&s(&["C:\\o.exe", "--hidden", "orrery://session/m/1", "http://evil", "--inspect=9229"]), &single::is_link);
    assert!(kept.contains(&HIDDEN_ARG.to_owned()));
    assert!(kept.contains(&"orrery://session/m/1".to_owned()));
    assert!(!kept.iter().any(|a| a.starts_with("http") || a.starts_with("--inspect")));
    assert_eq!(tauri_compat::links_in(&s(&["x", "--hidden", "orrery://session/m/1", "ftp://z"])), s(&["orrery://session/m/1"]));
    assert_eq!(tauri_compat::event_for(&s(&["x"])), Some(OsEvent::ShowMain));
    assert_eq!(tauri_compat::event_for(&s(&["x", "--hidden"])), None);
    assert_eq!(tauri_compat::event_for(&s(&["x", "--inspect=1", "http://evil"])), Some(OsEvent::ShowMain));
    assert_eq!(tauri_compat::event_for(&s(&["--hidden", "orrery://session/m/2"])), Some(OsEvent::OpenSession { machine: "m".into(), id: "2".into() }));
}

#[test]
fn log_lines_carry_the_win_tag() {
    assert_eq!(log::format("hello"), "[win] hello");
}

#[test]
fn port_messages_name_the_port_and_reason() {
    for locale in [Locale::En, Locale::Vi] {
        assert!(fatal::port_message(locale, 4437).contains("4437"));
        assert!(fatal::start_message(locale, "boom").contains("boom"));
    }
}

#[test]
fn port_free_sees_a_held_port() {
    let l = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = l.local_addr().unwrap().port();
    assert!(!fatal::port_free(port));
    drop(l);
    assert!(fatal::port_free(port));
}

#[test]
fn crash_file_names_and_render() {
    assert_eq!(crash::file_name(100, 0), "crash-100.txt");
    assert_eq!(crash::file_name(100, 2), "crash-100-2.txt");
    assert!(crash::is_crash_file("crash-100.txt"));
    assert!(!crash::is_crash_file("shell.log"));
    assert!(!crash::is_crash_file("crash-.txt"));
    let body = crash::render("1.2.3", 100, "main", "a.rs:1", "boom", &"x".repeat(20000));
    assert!(body.starts_with("Orrery 1.2.3\npanic at 100\nthread main\na.rs:1\nboom\n"));
    assert!(body.len() < 9000);
}

#[test]
fn record_writes_log_and_crash_file_and_flushes_prefs() {
    let dir = temp("record");
    let seen = Arc::new(Mutex::new(None));
    let sink = seen.clone();
    let flush: crash::Flush = Box::new(move |d| *sink.lock().unwrap() = Some(d));
    let path = crash::record(&dir, "9.9.9", "worker", "x.rs:7", "kaput", Some(&flush)).unwrap();
    assert!(path.starts_with(dir.join(crash::DIR)));
    assert!(crash::is_crash_file(path.file_name().unwrap().to_str().unwrap()));
    let body = std::fs::read_to_string(&path).unwrap();
    assert!(body.contains("Orrery 9.9.9") && body.contains("kaput") && body.contains("x.rs:7"));
    let log = std::fs::read_to_string(dir.join(crash::LOG_FILE)).unwrap();
    assert!(log.contains("[win] panic") && log.contains("worker") && log.contains("kaput"));
    assert_eq!(*seen.lock().unwrap(), Some(Duration::from_millis(200)));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn crash_files_are_pruned_to_keep() {
    let dir = temp("prune");
    for i in 0..15u32 {
        crash::write(&dir, &crash::file_name(1000 + u64::from(i), 0), "x").unwrap();
        std::thread::sleep(Duration::from_millis(2));
    }
    let left = std::fs::read_dir(dir.join(crash::DIR)).unwrap().count();
    assert_eq!(left, crash::KEEP);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn panic_while_prefs_locked_still_finishes_within_300ms() {
    let dir = temp("locked");
    let prefs = Arc::new(Mutex::new(0u8));
    let (held_tx, held_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel::<()>();
    let holder = prefs.clone();
    let t = std::thread::spawn(move || {
        let _g = holder.lock().unwrap();
        held_tx.send(()).unwrap();
        let _ = done_rx.recv();
    });
    held_rx.recv().unwrap();
    let probe = prefs.clone();
    let flush: crash::Flush = Box::new(move |d| {
        let _ = crash::try_lock_until(&probe, d);
    });
    let start = Instant::now();
    let path = crash::record(&dir, "1", "main", "l.rs:1", "m", Some(&flush));
    let took = start.elapsed();
    assert!(path.is_some());
    assert!(took >= Duration::from_millis(150), "{took:?}");
    assert!(took <= Duration::from_millis(300), "{took:?}");
    done_tx.send(()).unwrap();
    t.join().unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn try_lock_until_gets_a_free_or_poisoned_lock() {
    let m = Arc::new(Mutex::new(1u8));
    assert!(crash::try_lock_until(&m, Duration::from_millis(10)).is_some());
    let p = m.clone();
    let _ = std::thread::spawn(move || {
        let _g = p.lock().unwrap();
        panic!("poison");
    })
    .join();
    assert!(crash::try_lock_until(&m, Duration::from_millis(10)).is_some());
}

#[test]
fn a_port_still_held_by_the_copy_that_just_quit_is_waited_for() {
    let l = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = l.local_addr().unwrap().port();
    let t = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(900));
        drop(l);
    });
    let start = Instant::now();
    assert!(fatal::port_frees(port, fatal::port_wait(true)));
    assert!(start.elapsed() >= Duration::from_millis(600) && start.elapsed() < Duration::from_secs(5));
    t.join().unwrap();
}

#[test]
fn a_port_held_by_another_app_is_still_reported_at_once() {
    let l = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = l.local_addr().unwrap().port();
    let start = Instant::now();
    assert!(!fatal::port_frees(port, fatal::port_wait(false)));
    assert!(start.elapsed() < Duration::from_secs(2));
    drop(l);
}
