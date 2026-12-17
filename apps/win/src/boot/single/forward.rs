use std::path::Path;

use core_instance::{AppInfo, Layout, Opened, Peer, Second};

use super::*;

pub fn deliver_link(url: &str) -> Result<(), String> {
    if !is_link(url) {
        return Err(format!("not an Orrery link: {url}"));
    }
    backend::deliver(url);
    Ok(())
}

pub fn forward_second_in(dir: &Path, args: &[String]) -> i32 {
    let peer = Peer::new(Layout::new(dir));
    let is = |a: &str| is_link(a);
    let opened = core_instance::opened_from(&core_instance::compat::filter_args(args, &is), &is);
    if peer.hello().is_ok() {
        let me = AppInfo::new(channel_id(), VERSION);
        return match core_instance::second_instance(&peer, &me, &opened, false, &|_| false) {
            Second::Done => 0,
            _ => 1,
        };
    }
    match opened {
        Opened::Link(url) => backend::deliver(&url),
        Opened::Icon => {
            let _ = sender().try_send(OsEvent::ShowMain);
        }
        Opened::Hidden => {}
    }
    0
}

pub fn forward_second(args: &[String]) -> i32 {
    forward_second_in(&data_dir(), args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_instance::{Guard, Handler, Outcome};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    struct Spy(Mutex<Vec<String>>);

    impl Handler for Spy {
        fn quit(&self, _: &str, _: Duration) -> bool {
            false
        }

        fn link(&self, url: &str) {
            self.0.lock().unwrap().push(url.to_owned());
        }

        fn show(&self) {
            self.0.lock().unwrap().push("show".into());
        }
    }

    fn dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("orr-fwd-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn owner(d: &Path, spy: Arc<Spy>) -> Guard {
        let Outcome::Owner(mut g) = core_instance::acquire(d).unwrap() else { panic!("not owner") };
        g.publish(AppInfo::new(channel_id(), VERSION), spy).unwrap();
        g
    }

    fn gate() -> std::sync::MutexGuard<'static, ()> {
        static G: Mutex<()> = Mutex::new(());
        G.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn drain() {
        while events().try_recv().is_ok() {}
    }

    #[test]
    fn a_published_instance_gets_the_link_through_the_peer_path() {
        let d = dir("peer");
        let spy = Arc::new(Spy(Mutex::new(Vec::new())));
        let guard = owner(&d, spy.clone());
        assert_eq!(forward_second_in(&d, &["orrery://session/m/1".to_owned()]), 0);
        assert_eq!(forward_second_in(&d, &[]), 0);
        assert_eq!(*spy.0.lock().unwrap(), vec!["orrery://session/m/1".to_owned(), "show".to_owned()]);
        drop(guard);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn without_a_published_instance_the_link_goes_to_the_os_events() {
        let _g = gate();
        let d = dir("local");
        drain();
        assert_eq!(forward_second_in(&d, &["orrery://session/m/2".to_owned()]), 0);
        assert_eq!(sender_next(), Some(OsEvent::OpenSession { machine: "m".into(), id: "2".into() }));
        assert_eq!(forward_second_in(&d, &[]), 0);
        assert_eq!(sender_next(), Some(OsEvent::ShowMain));
        assert_eq!(forward_second_in(&d, &["--hidden".to_owned()]), 0);
        assert_eq!(sender_next(), None);
        let _ = std::fs::remove_dir_all(d);
    }

    fn sender_next() -> Option<OsEvent> {
        events().try_recv().ok()
    }

    #[test]
    fn only_links_are_delivered() {
        let _g = gate();
        drain();
        assert!(deliver_link("http://evil").is_err());
        assert!(deliver_link("agent-monitor://snooze?id=a").is_ok());
        assert!(deliver_link("orrery://session/m/3").is_ok());
        assert_eq!(sender_next(), Some(OsEvent::OpenSession { machine: "m".into(), id: "3".into() }));
    }
}
