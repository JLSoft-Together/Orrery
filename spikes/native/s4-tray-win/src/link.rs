pub const SCHEME: &str = "orrery-s4";
pub const PREFIX: &str = "orrery-s4://";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Menu { pane: String, key: String },
    Focus { pane: String },
    Snooze { pane: String, minutes: u32 },
    Reply { pane: String },
    Other(String),
}

pub fn is_link(arg: &str) -> bool {
    arg.starts_with(PREFIX)
}

pub fn query(url: &str, name: &str) -> Option<String> {
    let q = url.split_once('?')?.1;
    q.split('&').filter_map(|kv| kv.split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v.to_owned())
}

pub fn parse(url: &str) -> Option<Link> {
    let rest = url.strip_prefix(PREFIX)?;
    let host = rest.split(['?', '/']).next().unwrap_or("");
    let pane = query(url, "pane").unwrap_or_default();
    Some(match host {
        "menu" => Link::Menu { pane, key: query(url, "key").unwrap_or_default() },
        "focus" => Link::Focus { pane },
        "snooze" => Link::Snooze { pane, minutes: query(url, "m").and_then(|m| m.parse().ok()).unwrap_or(30) },
        "reply" => Link::Reply { pane },
        _ => Link::Other(host.to_owned()),
    })
}

pub fn menu_url(pane: &str, key: &str) -> String {
    format!("{PREFIX}menu?pane={pane}&key={key}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_link_round_trips() {
        assert_eq!(parse(&menu_url("p1", "2")), Some(Link::Menu { pane: "p1".into(), key: "2".into() }));
    }

    #[test]
    fn other_schemes_are_rejected() {
        assert_eq!(parse("agent-monitor://menu?pane=p"), None);
        assert!(!is_link("agent-monitor://focus"));
        assert!(is_link("orrery-s4://focus?pane=a"));
    }

    #[test]
    fn snooze_defaults_to_thirty_minutes() {
        assert_eq!(parse("orrery-s4://snooze?pane=p"), Some(Link::Snooze { pane: "p".into(), minutes: 30 }));
        assert_eq!(parse("orrery-s4://snooze?pane=p&m=5"), Some(Link::Snooze { pane: "p".into(), minutes: 5 }));
    }

    #[test]
    fn unknown_host_is_kept() {
        assert_eq!(parse("orrery-s4://zzz"), Some(Link::Other("zzz".into())));
    }
}
