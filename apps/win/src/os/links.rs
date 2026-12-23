use super::OsEvent;

const SESSION_PREFIX: &str = "orrery://session/";
const ADOPT_PREFIX: &str = "orrery://adopt/";
const URL_MAX: usize = 512;

fn unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~')
}

pub(super) fn encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if unreserved(b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(super) fn decode_segment(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn session_url(machine: &str, id: &str) -> String {
    format!("{SESSION_PREFIX}{}/{}", encode_segment(machine), encode_segment(id))
}

pub fn adopt_url(machine: &str, id: &str) -> String {
    format!("{ADOPT_PREFIX}{}/{}", encode_segment(machine), encode_segment(id))
}

pub fn parse_adopt_url(url: &str) -> Option<(String, String)> {
    parse_pair(ADOPT_PREFIX, url)
}

pub fn parse_session_url(url: &str) -> Option<(String, String)> {
    parse_pair(SESSION_PREFIX, url)
}

fn parse_pair(prefix: &str, url: &str) -> Option<(String, String)> {
    if url.len() > URL_MAX || url.chars().any(char::is_control) {
        return None;
    }
    let rest = url.strip_prefix(prefix)?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let (machine, id) = rest.split_once('/')?;
    if id.contains('/') || id.contains(['?', '#']) || machine.contains(['?', '#']) {
        return None;
    }
    let (machine, id) = (decode_segment(machine)?, decode_segment(id)?);
    if machine.is_empty() || id.is_empty() || machine.chars().chain(id.chars()).any(char::is_control) {
        return None;
    }
    Some((machine, id))
}

pub const PROTOCOL: &str = "orrery";
pub const PROTOCOL_KEY: &str = "Software\\Classes\\orrery";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegValue {
    pub key: String,
    pub name: &'static str,
    pub value: String,
}

pub fn protocol_values(exe: &str) -> Option<Vec<RegValue>> {
    scheme_values(PROTOCOL_KEY, "URL:Orrery", exe)
}

pub fn scheme_values(base: &str, label: &str, exe: &str) -> Option<Vec<RegValue>> {
    if exe.is_empty() || exe.contains('"') || exe.chars().any(char::is_control) {
        return None;
    }
    let v = |key: &str, name: &'static str, value: String| RegValue { key: format!("{base}{key}"), name, value };
    Some(vec![
        v("", "", label.to_owned()),
        v("", "URL Protocol", String::new()),
        v("\\DefaultIcon", "", format!("\"{exe}\",0")),
        v("\\shell\\open\\command", "", format!("\"{exe}\" \"%1\"")),
    ])
}

pub fn should_register(release: bool, env: Option<&str>) -> bool {
    match env {
        Some("1") => true,
        Some("0") => false,
        _ => release,
    }
}

pub fn event_for_args(args: &[String]) -> OsEvent {
    args.iter().find_map(|a| parse_session_url(a)).map(|(machine, id)| OsEvent::OpenSession { machine, id }).unwrap_or(OsEvent::ShowMain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adopt_urls_round_trip_and_never_parse_as_session_links() {
        let url = adopt_url("local", "t 1");
        assert_eq!(url, "orrery://adopt/local/t%201");
        assert_eq!(parse_adopt_url(&url), Some(("local".into(), "t 1".into())));
        assert_eq!(parse_session_url(&url), None);
        assert_eq!(parse_adopt_url(&session_url("local", "t1")), None);
        assert_eq!(parse_adopt_url("orrery://adopt/local/a/b"), None);
    }

    #[test]
    fn parses_valid_urls() {
        assert_eq!(parse_session_url("orrery://session/local/abc-1"), Some(("local".into(), "abc-1".into())));
        assert_eq!(parse_session_url("orrery://session/local/abc/"), Some(("local".into(), "abc".into())));
        let url = session_url("my box", "a/b?c");
        assert_eq!(url, "orrery://session/my%20box/a%2Fb%3Fc");
        assert_eq!(parse_session_url(&url), Some(("my box".into(), "a/b?c".into())));
    }

    #[test]
    fn rejects_bad_urls() {
        for bad in [
            "",
            "orrery://session/",
            "orrery://session/local",
            "orrery://session/local/",
            "orrery://session//id",
            "orrery://session/a/b/c",
            "orrery://session/a/b?x=1",
            "orrery://other/a/b",
            "agent-monitor://session/a/b",
            "orrery://session/a/b\n",
            "orrery://session/a/%0A",
            "orrery://session/a/%zz",
            "orrery://session/a/%4",
        ] {
            assert_eq!(parse_session_url(bad), None, "{bad}");
        }
        let long = format!("orrery://session/m/{}", "x".repeat(600));
        assert_eq!(parse_session_url(&long), None);
    }

    #[test]
    fn protocol_values_point_at_exe() {
        let v = protocol_values("C:\\Program Files\\Orrery\\orrery-win.exe").expect("values");
        assert_eq!(v.len(), 4);
        assert_eq!(v[0].key, PROTOCOL_KEY);
        assert_eq!((v[1].name, v[1].value.as_str()), ("URL Protocol", ""));
        assert_eq!(v[3].key, "Software\\Classes\\orrery\\shell\\open\\command");
        assert_eq!(v[3].value, "\"C:\\Program Files\\Orrery\\orrery-win.exe\" \"%1\"");
        assert!(protocol_values("a\"b").is_none() && protocol_values("").is_none());
        assert!(session_url("m", "i").starts_with(PROTOCOL));
        assert!(should_register(true, None) && !should_register(false, None));
        assert!(should_register(false, Some("1")) && !should_register(true, Some("0")));
    }

    #[test]
    fn args_pick_first_session() {
        let args = vec!["--hidden".to_string(), "orrery://session/m/1".to_string(), "orrery://session/m/2".to_string()];
        assert_eq!(event_for_args(&args), OsEvent::OpenSession { machine: "m".into(), id: "1".into() });
        assert_eq!(event_for_args(&["agent-monitor://focus?k=a".to_string()]), OsEvent::ShowMain);
        assert_eq!(event_for_args(&[]), OsEvent::ShowMain);
    }
}
