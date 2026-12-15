use super::instance::fnv64;
use super::links::session_url;
use crate::vm::notify::Notification;

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\n' | '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

pub fn tag_of(id: &str) -> String {
    format!("{:016x}", fnv64(id.as_bytes()))
}

pub fn toast_tag(n: &Notification) -> String {
    tag_of(&n.id)
}

pub fn toast_group(n: &Notification) -> String {
    tag_of(&n.thread)
}

pub const ACTIONS_MAX: usize = 5;

pub fn toast_xml(n: &Notification) -> String {
    let launch = escape(&session_url(&n.session.machine, &n.session.id));
    let open = escape(if n.open_label.trim().is_empty() { "Open" } else { n.open_label.as_str() });
    let scenario = if n.security { " scenario=\"reminder\"" } else { "" };
    let actions = if n.actions.is_empty() {
        format!("<action content=\"{open}\" arguments=\"{launch}\" activationType=\"protocol\"/>")
    } else {
        n.actions.iter().take(ACTIONS_MAX).map(|(label, url)| format!("<action content=\"{}\" arguments=\"{}\" activationType=\"protocol\"/>", escape(label), escape(url))).collect()
    };
    format!(
        "<toast launch=\"{launch}\" activationType=\"protocol\"{scenario}><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual><actions>{actions}</actions></toast>",
        escape(&n.title),
        escape(&n.body)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::machines::SessionRef;

    fn note(title: &str, body: &str, machine: &str, id: &str) -> Notification {
        Notification {
            id: format!("session:{machine}/{id}"),
            thread: "project:p".into(),
            title: title.into(),
            body: body.into(),
            session: SessionRef::new(machine, id),
            security: false,
            open_label: String::new(),
            actions: Vec::new(),
        }
    }

    #[test]
    fn xml_has_launch_text_and_one_open_action() {
        let xml = toast_xml(&note("Waiting", "Bash ls", "local", "abc"));
        assert!(xml.starts_with("<toast launch=\"orrery://session/local/abc\" activationType=\"protocol\">"));
        assert!(xml.contains("<text>Waiting</text><text>Bash ls</text>"));
        assert_eq!(xml.matches("<action ").count(), 1);
        assert!(xml.contains("<action content=\"Open\" arguments=\"orrery://session/local/abc\" activationType=\"protocol\"/>"));
        assert!(!xml.contains("<input"));
    }

    #[test]
    fn host_actions_replace_the_default_open_button_and_are_escaped() {
        let mut n = note("Waiting", "Run it?", "local", "abc");
        n.actions = vec![("Yes".into(), "agent-monitor://menu?k=a&p=p&s=s".into()), ("<No>".into(), "agent-monitor://menu?k=a&p=p&s=t".into())];
        let xml = toast_xml(&n);
        assert_eq!(xml.matches("<action ").count(), 2);
        assert!(xml.contains("<action content=\"Yes\" arguments=\"agent-monitor://menu?k=a&amp;p=p&amp;s=s\" activationType=\"protocol\"/>"));
        assert!(xml.contains("content=\"&lt;No&gt;\""));
        assert!(!xml.contains("content=\"Open\""));
        n.actions = (0..9).map(|i| (format!("a{i}"), format!("agent-monitor://menu?k={i}&p=p&s=s"))).collect();
        assert_eq!(toast_xml(&n).matches("<action ").count(), ACTIONS_MAX);
    }

    #[test]
    fn security_toast_stays_on_screen() {
        let mut n = note("Permission", "Bash", "local", "abc");
        assert!(!toast_xml(&n).contains("scenario"));
        n.open_label = "Mở <pane>".into();
        assert!(toast_xml(&n).contains("<action content=\"Mở &lt;pane&gt;\""));
        n.security = true;
        assert!(toast_xml(&n).starts_with("<toast launch=\"orrery://session/local/abc\" activationType=\"protocol\" scenario=\"reminder\">"));
    }

    #[test]
    fn xml_escapes_everything() {
        let xml = toast_xml(&note("<b>&\"'</b>", "a\u{7}b</text><action/>", "m&1", "x\"y"));
        assert!(xml.contains("<text>&lt;b&gt;&amp;&quot;&apos;&lt;/b&gt;</text>"));
        assert!(xml.contains("<text>ab&lt;/text&gt;&lt;action/&gt;</text>"));
        assert!(xml.contains("launch=\"orrery://session/m%261/x%22y\""));
        assert_eq!(xml.matches("<action ").count(), 1);
    }

    #[test]
    fn tag_and_group_are_stable_hex() {
        let n = note("t", "b", "local", "abc");
        assert_eq!(toast_tag(&n).len(), 16);
        assert_eq!(toast_tag(&n), toast_tag(&n.clone()));
        assert_ne!(toast_tag(&n), toast_tag(&note("t", "b", "local", "abd")));
        assert_eq!(toast_group(&n), toast_group(&note("x", "y", "z", "w")));
    }
}
