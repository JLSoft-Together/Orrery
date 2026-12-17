use std::time::{Duration, Instant};

use crate::compat::HIDDEN_ARG;
use crate::info::AppInfo;
use crate::peer::{Peer, QuitAnswer};
use crate::proto::HelloReply;
use crate::turnover::turning;
use crate::{Guard, Outcome};

pub const HELLO_TRIES: u32 = 5;
pub const HELLO_GAP: Duration = Duration::from_millis(200);
pub const TURN_WAIT: Duration = Duration::from_secs(20);
pub const QUIT_WAIT: Duration = Duration::from_secs(30);
pub const QUIT_POLL: Duration = Duration::from_millis(200);
pub const QUIT_REASON: &str = "channel-switch";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opened {
    Icon,
    Link(String),
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    Link(String),
    Show,
    AskQuit,
    Exit,
    LegacyRunning,
    NotResponding,
}

#[derive(Debug)]
pub enum Second {
    Done,
    Proceed(Guard),
    Declined,
    NotResponding,
    LegacyRunning,
}

pub fn opened_from(args: &[String], is_link: &dyn Fn(&str) -> bool) -> Opened {
    if let Some(url) = args.iter().find(|a| is_link(a)) {
        return Opened::Link(url.clone());
    }
    if args.iter().any(|a| a == HIDDEN_ARG) {
        return Opened::Hidden;
    }
    Opened::Icon
}

pub fn plan(me: &AppInfo, peer: Option<&HelloReply>, opened: &Opened, legacy: bool) -> Plan {
    let Some(peer) = peer else {
        return if legacy { Plan::LegacyRunning } else { Plan::NotResponding };
    };
    let same_channel = peer.channel == me.channel;
    match opened {
        Opened::Link(url) => Plan::Link(url.clone()),
        Opened::Hidden => Plan::Exit,
        Opened::Icon if same_channel => Plan::Show,
        Opened::Icon => Plan::AskQuit,
    }
}

enum Greeting {
    Hello(HelloReply),
    Free(Guard),
    Silent,
}

fn greet(peer: &Peer, legacy: bool, until: Instant) -> Greeting {
    let mut tries = 0;
    loop {
        let e = match peer.hello() {
            Ok(h) => return Greeting::Hello(h),
            Err(e) => e,
        };
        tries += 1;
        if !legacy && turning(&e) && Instant::now() < until {
            if let Ok(Outcome::Owner(g)) = crate::acquire(&peer.layout().dir) {
                return Greeting::Free(g);
            }
        } else if tries >= HELLO_TRIES {
            return Greeting::Silent;
        }
        std::thread::sleep(HELLO_GAP);
    }
}

fn quit_and_take(peer: &Peer) -> std::io::Result<Second> {
    Ok(match peer.quit(QUIT_REASON, QUIT_WAIT) {
        Ok(QuitAnswer::Quitting) => peer.wait_released(QUIT_WAIT, QUIT_POLL).map_or(Second::Declined, Second::Proceed),
        Err(e) if turning(&e) => return Err(e),
        Ok(QuitAnswer::Declined) | Err(_) => Second::Declined,
    })
}

pub fn second_instance(peer: &Peer, me: &AppInfo, opened: &Opened, legacy: bool, ask_quit: &dyn Fn(&HelloReply) -> bool) -> Second {
    let until = Instant::now() + TURN_WAIT;
    loop {
        let hello = match greet(peer, legacy, until) {
            Greeting::Free(g) => return Second::Proceed(g),
            Greeting::Hello(h) => Some(h),
            Greeting::Silent => None,
        };
        let told = match plan(me, hello.as_ref(), opened, legacy) {
            Plan::Link(url) => peer.link(&url).map(|()| Second::Done),
            Plan::Show => peer.show().map(|()| Second::Done),
            Plan::Exit => Ok(Second::Done),
            Plan::LegacyRunning => Ok(Second::LegacyRunning),
            Plan::NotResponding => Ok(Second::NotResponding),
            Plan::AskQuit if hello.as_ref().is_some_and(ask_quit) => quit_and_take(peer),
            Plan::AskQuit => Ok(Second::Done),
        };
        match told {
            Ok(second) => return second,
            Err(e) if turning(&e) && Instant::now() < until => std::thread::sleep(HELLO_GAP),
            Err(_) => return Second::NotResponding,
        }
    }
}

impl std::fmt::Debug for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Guard").field("dir", &self.data_dir()).field("published", &self.is_published()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(channel: &str, version: &str) -> HelloReply {
        HelloReply { channel: channel.into(), version: version.into(), pid: 1 }
    }

    #[test]
    fn truth_table_matches_spec_3_2() {
        let me = AppInfo::new("stable", "5.0.0");
        let link = Opened::Link("agent-monitor://focus?k=a".into());
        let rows: Vec<(Option<HelloReply>, Opened, bool, Plan)> = vec![
            (Some(hello("stable", "5.0.0")), Opened::Icon, false, Plan::Show),
            (Some(hello("stable", "5.0.0")), link.clone(), false, Plan::Link("agent-monitor://focus?k=a".into())),
            (Some(hello("stable", "4.9.0")), Opened::Icon, false, Plan::Show),
            (Some(hello("preview", "5.0.0-preview.3")), link.clone(), false, Plan::Link("agent-monitor://focus?k=a".into())),
            (Some(hello("preview", "5.0.0-preview.3")), Opened::Icon, false, Plan::AskQuit),
            (Some(hello("preview", "5.0.0-preview.3")), Opened::Hidden, false, Plan::Exit),
            (Some(hello("stable", "5.0.0")), Opened::Hidden, false, Plan::Exit),
            (None, Opened::Icon, true, Plan::LegacyRunning),
            (None, link.clone(), true, Plan::LegacyRunning),
            (None, Opened::Icon, false, Plan::NotResponding),
            (None, Opened::Hidden, false, Plan::NotResponding),
            (Some(hello("preview", "5.0.0-preview.3")), Opened::Icon, true, Plan::AskQuit),
        ];
        for (i, (peer, opened, legacy, want)) in rows.into_iter().enumerate() {
            assert_eq!(plan(&me, peer.as_ref(), &opened, legacy), want, "row {i}");
        }
    }

    #[test]
    fn opened_from_args() {
        let is_link = |a: &str| a.starts_with("agent-monitor://");
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(opened_from(&s(&["C:\\o.exe"]), &is_link), Opened::Icon);
        assert_eq!(opened_from(&s(&["--hidden"]), &is_link), Opened::Hidden);
        assert_eq!(opened_from(&s(&["--hidden", "agent-monitor://focus"]), &is_link), Opened::Link("agent-monitor://focus".into()));
        assert_eq!(opened_from(&s(&["http://x"]), &is_link), Opened::Icon);
    }
}
