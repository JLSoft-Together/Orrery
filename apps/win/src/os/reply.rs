#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Send(String),
    Ignored,
    PaneGone,
}

const ARGS_PREFIX: &str = "reply?";
const ARGS_MAX: usize = 1024;

pub fn reply_args(pane: &str, item: &str, stamp: &str) -> String {
    format!("{ARGS_PREFIX}pane={}&item={}&stamp={}", super::links::encode_segment(pane), super::links::encode_segment(item), super::links::encode_segment(stamp))
}

pub fn parse_reply_args(args: &str) -> Option<(String, String, String)> {
    if args.len() > ARGS_MAX || args.chars().any(char::is_control) {
        return None;
    }
    let rest = args.strip_prefix(ARGS_PREFIX)?;
    let (mut pane, mut item, mut stamp) = (None, None, None);
    for part in rest.split('&') {
        let (k, v) = part.split_once('=')?;
        let v = super::links::decode_segment(v)?;
        match k {
            "pane" => pane = Some(v),
            "item" => item = Some(v),
            "stamp" => stamp = Some(v),
            _ => return None,
        }
    }
    Some((pane.filter(|s| !s.is_empty())?, item.filter(|s| !s.is_empty())?, stamp?))
}

pub fn plan(typed: &str, pane_alive: bool) -> Reply {
    if typed.trim().is_empty() {
        return Reply::Ignored;
    }
    if !pane_alive {
        return Reply::PaneGone;
    }
    Reply::Send(typed.to_owned())
}

pub fn log_line(reply: &Reply) -> String {
    match reply {
        Reply::Send(text) => format!("toast reply: send ({} chars)", text.chars().count()),
        Reply::Ignored => "toast reply: ignored (empty)".to_owned(),
        Reply::PaneGone => "toast reply: refused (pane gone)".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_round_trip_and_reject_garbage() {
        let a = reply_args("p 1", "i&1", "s=1");
        assert_eq!(parse_reply_args(&a), Some(("p 1".into(), "i&1".into(), "s=1".into())));
        for bad in ["", "reply?", "reply?pane=p&item=i", "reply?pane=&item=i&stamp=s", "reply?pane=p&item=i&stamp=s&x=1", "orrery://session/a/b", "reply?pane=%zz&item=i&stamp=s"] {
            assert_eq!(parse_reply_args(bad), None, "{bad}");
        }
    }

    #[test]
    fn reply_empty_ignored() {
        assert_eq!(plan("", true), Reply::Ignored);
        assert_eq!(plan("  \n", true), Reply::Ignored);
        assert_eq!(plan("", false), Reply::Ignored);
    }

    #[test]
    fn reply_refused_when_pane_gone() {
        assert_eq!(plan("yes", false), Reply::PaneGone);
        assert_eq!(plan("yes", true), Reply::Send("yes".into()));
    }

    #[test]
    fn reply_text_never_logged() {
        let typed = "my secret answer 42";
        for r in [plan(typed, true), plan(typed, false), plan("", true)] {
            assert!(!log_line(&r).contains("secret"));
            assert!(!log_line(&r).contains("42"));
        }
        assert_eq!(log_line(&plan(typed, true)), "toast reply: send (19 chars)");
    }
}
