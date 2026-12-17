use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use core_instance::testdir::TempDir;
use core_instance::{acquire, begin_close, closed_within, second_instance, AppInfo, Guard, Handler, Opened, Outcome, Peer, Second};

#[derive(Default)]
struct Spy(Mutex<Vec<String>>);

impl Handler for Spy {
    fn quit(&self, _reason: &str, _timeout: Duration) -> bool {
        false
    }
    fn link(&self, url: &str) {
        self.0.lock().unwrap().push(url.to_owned());
    }
    fn show(&self) {
        self.0.lock().unwrap().push("show".into());
    }
}

fn me() -> AppInfo {
    AppInfo::new("stable", "5.0.0")
}

fn owner(dir: &Path) -> Guard {
    match acquire(dir).unwrap() {
        Outcome::Owner(g) => g,
        Outcome::Other(_) => panic!("held by another owner"),
    }
}

fn peer(dir: &Path) -> Peer {
    match acquire(dir).unwrap() {
        Outcome::Other(p) => p,
        Outcome::Owner(_) => panic!("nobody holds it"),
    }
}

fn open(dir: &Path, opened: Opened) -> Second {
    second_instance(&peer(dir), &me(), &opened, false, &|_| false)
}

#[test]
fn opening_again_while_the_first_still_starts_waits_then_shows_it() {
    let dir = TempDir::new("turn-start");
    let mut guard = owner(dir.path());
    let spy = Arc::new(Spy::default());
    let late = std::thread::spawn({
        let spy = spy.clone();
        move || {
            std::thread::sleep(Duration::from_secs(3));
            guard.publish(me(), spy).unwrap();
            guard
        }
    });
    assert!(matches!(open(dir.path(), Opened::Icon), Second::Done));
    assert_eq!(*spy.0.lock().unwrap(), ["show"]);
    drop(late.join().unwrap());
}

#[test]
fn opening_again_while_the_first_quits_takes_over_instead_of_vanishing() {
    for opened in [Opened::Icon, Opened::Link("agent-monitor://focus?k=a".into())] {
        let dir = TempDir::new("turn-quit");
        let mut guard = owner(dir.path());
        let spy = Arc::new(Spy::default());
        guard.publish(me(), spy.clone()).unwrap();
        begin_close(dir.path());
        let quitting = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(2));
            drop(guard);
        });
        let started = Instant::now();
        match open(dir.path(), opened) {
            Second::Proceed(g) => assert!(!g.is_published()),
            other => panic!("{other:?}"),
        }
        assert!(started.elapsed() >= Duration::from_secs(1));
        assert!(spy.0.lock().unwrap().is_empty());
        assert!(closed_within(dir.path(), Duration::from_secs(10)));
        quitting.join().unwrap();
    }
}

#[test]
fn closing_one_data_dir_leaves_the_others_open() {
    let (a, b) = (TempDir::new("turn-a"), TempDir::new("turn-b"));
    let (mut ga, mut gb) = (owner(a.path()), owner(b.path()));
    let (sa, sb) = (Arc::new(Spy::default()), Arc::new(Spy::default()));
    ga.publish(me(), sa.clone()).unwrap();
    gb.publish(me(), sb.clone()).unwrap();
    begin_close(a.path());
    assert!(peer(a.path()).show().is_err());
    assert!(peer(a.path()).hello().is_err());
    peer(b.path()).show().unwrap();
    assert!(sa.0.lock().unwrap().is_empty());
    assert_eq!(*sb.0.lock().unwrap(), ["show"]);
}
