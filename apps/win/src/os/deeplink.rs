use std::sync::Mutex;

use super::OsEvent;

pub const URL_MAX: usize = 1024;
pub const STARTUP_MAX: usize = 10;
pub const SCHEME: &str = "agent-monitor";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    Open,
    Focus,
    Menu,
    Snooze,
    Session,
    Adopt,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Startup {
    Os(OsEvent),
    Agent(String),
}

#[cfg(feature = "host")]
fn agent_kind(url: &str) -> Option<LinkKind> {
    use host_core::links::{Link, parse};
    Some(match parse(url, cfg!(windows))? {
        Link::Open { .. } => LinkKind::Open,
        Link::Focus { .. } => LinkKind::Focus,
        Link::Snooze { .. } => LinkKind::Snooze,
        Link::Menu { .. } => LinkKind::Menu,
    })
}

#[cfg(not(feature = "host"))]
fn agent_kind(url: &str) -> Option<LinkKind> {
    let rest = url.strip_prefix(SCHEME)?.strip_prefix("://")?;
    let host = rest.split(['?', '/', '#']).next()?;
    let has = |k: &str| rest.contains(&format!("{k}="));
    match host {
        "open" if has("cwd") => Some(LinkKind::Open),
        "focus" if has("k") => Some(LinkKind::Focus),
        "snooze" => Some(LinkKind::Snooze),
        "menu" => Some(LinkKind::Menu),
        _ => None,
    }
}

pub fn kind_of(url: &str) -> Option<LinkKind> {
    if url.is_empty() || url.len() > URL_MAX || url.chars().any(char::is_control) {
        return None;
    }
    if super::parse_session_url(url).is_some() {
        return Some(LinkKind::Session);
    }
    if super::parse_adopt_url(url).is_some() {
        return Some(LinkKind::Adopt);
    }
    agent_kind(url)
}

pub fn link_event(url: &str) -> Option<OsEvent> {
    match kind_of(url)? {
        LinkKind::Session => super::parse_session_url(url).map(|(machine, id)| OsEvent::OpenSession { machine, id }),
        LinkKind::Adopt => super::parse_adopt_url(url).map(|(machine, id)| OsEvent::Adopt { machine, id }),
        LinkKind::Open | LinkKind::Focus => Some(OsEvent::ShowMain),
        LinkKind::Menu | LinkKind::Snooze => None,
    }
}

pub fn plan_startup(args: &[String]) -> Vec<Startup> {
    args.iter()
        .filter(|a| a.as_str() != core_instance::compat::HIDDEN_ARG)
        .filter_map(|a| match kind_of(a)? {
            LinkKind::Session | LinkKind::Adopt => link_event(a).map(Startup::Os),
            _ => Some(Startup::Agent(a.clone())),
        })
        .take(STARTUP_MAX)
        .collect()
}

fn slot() -> &'static Mutex<Vec<String>> {
    static S: Mutex<Vec<String>> = Mutex::new(Vec::new());
    &S
}

pub fn set_startup(args: &[String]) {
    if let Ok(mut g) = slot().lock() {
        *g = args.to_vec();
    }
}

pub fn take_startup() -> Vec<Startup> {
    let args = slot().lock().map(|mut g| std::mem::take(&mut *g)).unwrap_or_default();
    plan_startup(&args)
}

pub fn deliver_os(plan: Vec<Startup>, tx: &async_channel::Sender<OsEvent>) -> Vec<String> {
    let mut agent = Vec::new();
    for item in plan {
        match item {
            Startup::Os(ev) => {
                let _ = tx.try_send(ev);
            }
            Startup::Agent(url) => agent.push(url),
        }
    }
    agent
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| (*x).to_owned()).collect()
    }

    fn open_url() -> String {
        let cwd = if cfg!(windows) { "C%3A%5Cwork" } else { "%2Fwork" };
        format!("agent-monitor://open?agent=claude&cwd={cwd}")
    }

    #[test]
    fn four_agent_kinds_and_session_are_told_apart() {
        assert_eq!(kind_of(&open_url()), Some(LinkKind::Open));
        assert_eq!(kind_of("agent-monitor://focus?k=abc&t=t1"), Some(LinkKind::Focus));
        assert_eq!(kind_of("agent-monitor://menu?x=1"), Some(LinkKind::Menu));
        assert_eq!(kind_of("agent-monitor://snooze?id=a&mins=15"), Some(LinkKind::Snooze));
        assert_eq!(kind_of("orrery://session/local/t1"), Some(LinkKind::Session));
        assert_eq!(kind_of("orrery://adopt/local/t1"), Some(LinkKind::Adopt));
        assert_eq!(link_event("orrery://adopt/local/t1"), Some(OsEvent::Adopt { machine: "local".into(), id: "t1".into() }));
        assert_eq!(plan_startup(&s(&["orrery://adopt/local/t2"])), vec![Startup::Os(OsEvent::Adopt { machine: "local".into(), id: "t2".into() })]);
        assert_eq!(kind_of("orrery://adopt/local"), None);
    }

    #[test]
    fn broken_links_are_dropped() {
        let long = format!("agent-monitor://focus?k={}", "a".repeat(URL_MAX));
        for bad in [
            "",
            "agent-monitor://",
            "agent-monitor://unknown?k=1",
            "agent-monitor://focus",
            "agent-monitor://focus?k=",
            "agent-monitor://open?agent=claude",
            "agent-monitor://open?agent=nope&cwd=%2Fwork",
            "agent-monitor://open?cwd=relative",
            "agent-monitor://focus?k=a\n",
            "agentmonitor://focus?k=a",
            "http://example.com",
            "--hidden",
            long.as_str(),
        ] {
            assert_eq!(kind_of(bad), None, "{bad}");
            assert_eq!(link_event(bad), None, "{bad}");
        }
    }

    #[test]
    fn events_follow_the_kind() {
        assert_eq!(link_event(&open_url()), Some(OsEvent::ShowMain));
        assert_eq!(link_event("agent-monitor://focus?k=a"), Some(OsEvent::ShowMain));
        assert_eq!(link_event("agent-monitor://menu?x=1"), None);
        assert_eq!(link_event("agent-monitor://snooze?id=a"), None);
        assert_eq!(link_event("orrery://session/m/1"), Some(OsEvent::OpenSession { machine: "m".into(), id: "1".into() }));
    }

    #[test]
    fn startup_keeps_valid_links_in_order_max_ten() {
        let mut args = s(&["C:\\o.exe", "--hidden", "http://evil", "orrery://session/m/1", "agent-monitor://focus?k=a", "agent-monitor://focus"]);
        args.extend((0..20).map(|i| format!("agent-monitor://focus?k=k{i}")));
        let plan = plan_startup(&args);
        assert_eq!(plan.len(), STARTUP_MAX);
        assert_eq!(plan[0], Startup::Os(OsEvent::OpenSession { machine: "m".into(), id: "1".into() }));
        assert_eq!(plan[1], Startup::Agent("agent-monitor://focus?k=a".into()));
        assert!(plan_startup(&s(&["--hidden"])).is_empty());
    }

    #[test]
    fn deliver_sends_session_events_and_returns_agent_links() {
        let (tx, rx) = async_channel::unbounded();
        let plan = plan_startup(&s(&["orrery://session/m/9", "agent-monitor://snooze?id=a"]));
        let agent = deliver_os(plan, &tx);
        assert_eq!(rx.try_recv().ok(), Some(OsEvent::OpenSession { machine: "m".into(), id: "9".into() }));
        assert!(rx.try_recv().is_err());
        assert_eq!(agent, s(&["agent-monitor://snooze?id=a"]));
    }

    #[test]
    fn startup_slot_is_taken_once() {
        set_startup(&s(&["agent-monitor://menu?x=1"]));
        assert_eq!(take_startup().len(), 1);
        assert!(take_startup().is_empty());
    }
}
