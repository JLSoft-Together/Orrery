#[cfg(unix)]
pub mod unix;
#[cfg(windows)]
pub mod windows;

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub const HIDDEN_ARG: &str = "--hidden";
pub const LINK_PREFIX: &str = "agent-monitor://";
pub const PACKET_MAX: usize = 8 * 1024;
pub const ARG_MAX: usize = 2048;
pub const RATE_MAX: usize = 10;
pub const RATE_WINDOW: Duration = Duration::from_secs(60);
pub const WM_COPYDATA_NUL: usize = 1543;
pub const RELEASE_ID: &str = "dev.ccm.monitor";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TauriNames {
    pub mutex: String,
    pub class: String,
    pub window: String,
    pub socket: String,
}

pub fn tauri_names(identifier: &str) -> TauriNames {
    TauriNames {
        mutex: format!("{identifier}-sim"),
        class: format!("{identifier}-sic"),
        window: format!("{identifier}-siw"),
        socket: format!("/tmp/{}_si.sock", identifier.replace(['.', '-'], "_")),
    }
}

pub fn default_link(arg: &str) -> bool {
    arg.starts_with(LINK_PREFIX)
}

pub fn filter_args(args: &[String], is_link: &dyn Fn(&str) -> bool) -> Vec<String> {
    args.iter()
        .filter(|a| !a.is_empty() && a.len() <= ARG_MAX && !a.chars().any(char::is_control))
        .filter(|a| a.as_str() == HIDDEN_ARG || is_link(a))
        .cloned()
        .collect()
}

fn split_args(rest: &str) -> Vec<String> {
    if rest.is_empty() {
        return Vec::new();
    }
    rest.split('\0').map(str::to_owned).collect()
}

pub fn decode_win(bytes: &[u8]) -> Option<(String, Vec<String>)> {
    if bytes.is_empty() || bytes.len() > PACKET_MAX {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let (cwd, rest) = text.split_once('\0')?;
    Some((cwd.to_owned(), split_args(rest)))
}

pub fn encode_win(cwd: &str, args: &[String]) -> Vec<u8> {
    let mut data = cwd.to_owned();
    for a in args {
        data.push('\0');
        data.push_str(a);
    }
    data.into_bytes()
}

pub fn decode_mac(bytes: &[u8]) -> Option<(String, Vec<String>)> {
    if bytes.is_empty() || bytes.len() > PACKET_MAX {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let (cwd, rest) = text.split_once("\0\0")?;
    Some((cwd.to_owned(), split_args(rest)))
}

pub fn encode_mac(cwd: &str, args: &[String]) -> Vec<u8> {
    let mut data = cwd.as_bytes().to_vec();
    data.extend_from_slice(b"\0\0");
    data.extend_from_slice(args.join("\0").as_bytes());
    data
}

#[derive(Debug, Default)]
pub struct LinkRate {
    hits: VecDeque<Instant>,
}

impl LinkRate {
    pub fn allow(&mut self, now: Instant) -> bool {
        while self.hits.front().is_some_and(|t| now.duration_since(*t) >= RATE_WINDOW) {
            self.hits.pop_front();
        }
        if self.hits.len() >= RATE_MAX {
            return false;
        }
        self.hits.push_back(now);
        true
    }
}

pub struct Inbox {
    rate: std::sync::Mutex<LinkRate>,
    is_link: Box<dyn Fn(&str) -> bool + Send + Sync>,
    sink: Box<dyn Fn(Vec<String>) + Send + Sync>,
}

impl Inbox {
    pub fn new(is_link: Box<dyn Fn(&str) -> bool + Send + Sync>, sink: Box<dyn Fn(Vec<String>) + Send + Sync>) -> Inbox {
        Inbox { rate: std::sync::Mutex::new(LinkRate::default()), is_link, sink }
    }

    pub fn deliver(&self, packet: Option<(String, Vec<String>)>, now: Instant) -> bool {
        let Some((_cwd, args)) = packet else { return false };
        let kept = filter_args(&args, &*self.is_link);
        if !self.rate.lock().map(|mut r| r.allow(now)).unwrap_or(false) {
            return false;
        }
        (self.sink)(kept);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn tauri_names_match_plugin_2_5_5() {
        let n = tauri_names(RELEASE_ID);
        assert_eq!(n.mutex, "dev.ccm.monitor-sim");
        assert_eq!(n.class, "dev.ccm.monitor-sic");
        assert_eq!(n.window, "dev.ccm.monitor-siw");
        assert_eq!(n.socket, "/tmp/dev_ccm_monitor_si.sock");
        assert_eq!(tauri_names("dev.ccm.orrery.shell").socket, "/tmp/dev_ccm_orrery_shell_si.sock");
    }

    #[test]
    fn compat_args_filter() {
        let args = s(&["C:\\Orrery\\Orrery.exe", "--hidden", "agent-monitor://focus?k=a", "--evil", "http://x", "agent-monitor://a\u{7}b", "", "orrery://session/m/1"]);
        assert_eq!(filter_args(&args, &default_link), s(&["--hidden", "agent-monitor://focus?k=a"]));
        let strict = |a: &str| a == "agent-monitor://focus?k=a";
        assert_eq!(filter_args(&s(&["agent-monitor://open?bad", "agent-monitor://focus?k=a"]), &strict), s(&["agent-monitor://focus?k=a"]));
        let long = format!("{LINK_PREFIX}{}", "a".repeat(ARG_MAX));
        assert!(filter_args(&[long], &default_link).is_empty());
    }

    #[test]
    fn win_packet_round_trip_and_malformed() {
        let args = s(&["C:\\Orrery\\Orrery.exe", "agent-monitor://focus?k=đ"]);
        let bytes = encode_win("C:\\Users\\a", &args);
        assert_eq!(decode_win(&bytes), Some(("C:\\Users\\a".into(), args)));
        assert_eq!(decode_win(b"C:\\\0"), Some(("C:\\".into(), vec![])));
        assert_eq!(decode_win(b"no-separator"), None);
        assert_eq!(decode_win(&[]), None);
        assert_eq!(decode_win(&[b'a', 0, 0xff]), None);
        assert_eq!(decode_win(&vec![b'a'; PACKET_MAX + 1]), None);
        let mut ok = vec![b'a'; PACKET_MAX - 1];
        ok.push(0);
        assert!(decode_win(&ok).is_some());
    }

    #[test]
    fn mac_packet_round_trip_and_malformed() {
        let args = s(&["/Applications/Orrery.app/Contents/MacOS/Orrery", "--hidden"]);
        let bytes = encode_mac("/Users/a", &args);
        assert_eq!(decode_mac(&bytes), Some(("/Users/a".into(), args)));
        assert_eq!(decode_mac(b"/\0\0"), Some(("/".into(), vec![])));
        assert_eq!(decode_mac(b"/only\0one"), None);
        assert_eq!(decode_mac(&vec![b'a'; PACKET_MAX + 1]), None);
    }

    #[test]
    fn link_rate_allows_ten_per_minute() {
        let mut r = LinkRate::default();
        let t0 = Instant::now();
        for i in 0..RATE_MAX {
            assert!(r.allow(t0 + Duration::from_secs(i as u64)), "{i}");
        }
        assert!(!r.allow(t0 + Duration::from_secs(30)));
        assert!(r.allow(t0 + RATE_WINDOW));
        assert!(!r.allow(t0 + RATE_WINDOW));
    }

    #[test]
    fn inbox_filters_then_rates() {
        let got = Arc::new(Mutex::new(Vec::new()));
        let g = got.clone();
        let inbox = Inbox::new(Box::new(default_link), Box::new(move |a| g.lock().unwrap().push(a)));
        let now = Instant::now();
        assert!(!inbox.deliver(None, now));
        assert!(inbox.deliver(decode_win(&encode_win("C:\\", &s(&["x.exe", "--rm", "agent-monitor://focus"]))), now));
        assert_eq!(got.lock().unwrap().as_slice(), &[s(&["agent-monitor://focus"])]);
        for _ in 1..RATE_MAX {
            assert!(inbox.deliver(Some((String::new(), vec![])), now));
        }
        assert!(!inbox.deliver(Some((String::new(), vec![])), now));
    }
}
