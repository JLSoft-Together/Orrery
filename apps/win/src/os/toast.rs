use super::deeplink::{LinkKind, kind_of};
use super::instance::fnv64;
use super::links::session_url;
use super::reply::{parse_reply_args, reply_args};
use crate::vm::notify::{Notification, clip};

pub const TEXT_MAX: usize = 120;
pub const TEXT_LINES: usize = 2;

pub fn payload_text_for(s: &str, home: &str) -> String {
    let masked = core_vm::text::mask_secrets(s, home, "win32");
    masked.lines().take(TEXT_LINES).map(|l| clip(l, TEXT_MAX)).collect::<Vec<_>>().join("\n")
}

pub fn payload_text(s: &str) -> String {
    let home = dirs::home_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    payload_text_for(s, &home)
}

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

pub const REPLY_INPUT_ID: &str = "reply";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplyUi {
    pub placeholder: String,
    pub send_label: String,
    pub arguments: String,
}

pub fn reply_ui(n: &Notification) -> Option<ReplyUi> {
    let r = n.reply.as_ref().filter(|_| !n.security)?;
    if n.actions.iter().any(|(_, url)| kind_of(url) == Some(LinkKind::Menu)) {
        return None;
    }
    let arguments = reply_args(&r.pane_key, &r.item_id, &r.stamp);
    parse_reply_args(&arguments)?;
    let send_label = if r.send_label.trim().is_empty() { "Send".to_owned() } else { r.send_label.clone() };
    Some(ReplyUi { placeholder: r.placeholder.clone(), send_label, arguments })
}

pub fn toast_xml(n: &Notification) -> String {
    toast_xml_with(n, reply_ui(n).as_ref())
}

pub fn toast_xml_with(n: &Notification, reply: Option<&ReplyUi>) -> String {
    let launch = escape(&session_url(&n.session.machine, &n.session.id));
    let open = escape(if n.open_label.trim().is_empty() { "Open" } else { n.open_label.as_str() });
    let scenario = if n.security { " scenario=\"reminder\"" } else { "" };
    let room = if reply.is_some() { ACTIONS_MAX - 1 } else { ACTIONS_MAX };
    let mut actions = String::new();
    if let Some(r) = reply {
        actions.push_str(&format!(
            "<input id=\"{REPLY_INPUT_ID}\" type=\"text\" placeHolderContent=\"{}\"/><action content=\"{}\" arguments=\"{}\" hint-inputId=\"{REPLY_INPUT_ID}\" activationType=\"foreground\"/>",
            escape(&r.placeholder),
            escape(&r.send_label),
            escape(&r.arguments)
        ));
    }
    if n.actions.is_empty() {
        actions.push_str(&format!("<action content=\"{open}\" arguments=\"{launch}\" activationType=\"protocol\"/>"));
    } else {
        for (label, url) in n.actions.iter().take(room) {
            actions.push_str(&format!("<action content=\"{}\" arguments=\"{}\" activationType=\"protocol\"/>", escape(label), escape(url)));
        }
    }
    format!(
        "<toast launch=\"{launch}\" activationType=\"protocol\"{scenario}><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual><actions>{actions}</actions></toast>",
        escape(&payload_text(&n.title)),
        escape(&payload_text(&n.body))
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
            reply: None,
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
    fn payload_masks_secrets_and_caps_each_line_at_120() {
        let secret = format!("ghp_{}", "a1B2c3D4e5".repeat(4));
        let n = note(&format!("proj: {secret}"), &format!("Waiting: token {secret} {}", "x".repeat(300)), "local", "abc");
        let xml = toast_xml(&n);
        assert!(!xml.contains(&secret));
        let long = payload_text_for(&"word ".repeat(100), "");
        assert_eq!(long.chars().count(), TEXT_MAX);
        assert!(long.ends_with('…'));
        assert_eq!(payload_text_for("a\nb\nc", ""), "a\nb");
        assert_eq!(payload_text_for("C:\\Users\\me\\app", "C:\\Users\\me"), "~\\app");
    }

    #[test]
    fn reply_toast_has_input_and_foreground_send_within_five_actions() {
        let ui = ReplyUi { placeholder: "Reply <now>".into(), send_label: "Send".into(), arguments: crate::os::reply::reply_args("p1", "i&1", "s1") };
        let mut n = note("Waiting", "Pick one", "local", "abc");
        let xml = toast_xml_with(&n, Some(&ui));
        assert!(xml.contains("<input id=\"reply\" type=\"text\" placeHolderContent=\"Reply &lt;now&gt;\"/>"));
        assert!(xml.contains("<action content=\"Send\" arguments=\"reply?pane=p1&amp;item=i%261&amp;stamp=s1\" hint-inputId=\"reply\" activationType=\"foreground\"/>"));
        assert!(xml.contains("<action content=\"Open\""));
        n.actions = (0..9).map(|i| (format!("a{i}"), format!("agent-monitor://menu?k={i}&p=p&s=s"))).collect();
        let xml = toast_xml_with(&n, Some(&ui));
        assert_eq!(xml.matches("<action ").count(), ACTIONS_MAX);
        assert_eq!(xml.matches("activationType=\"protocol\"/>").count(), ACTIONS_MAX - 1);
        assert!(!toast_xml(&n).contains("<input"));
    }

    #[test]
    fn reply_box_only_for_a_plain_waiting_notice() {
        let mut n = note("Waiting", "Deploy?", "local", "abc");
        let reply = crate::vm::notify::NotifyReply { pane_key: "p1".into(), item_id: "i1".into(), stamp: "s1".into(), placeholder: "Type".into(), send_label: " ".into() };
        n.reply = Some(reply.clone());
        let ui = reply_ui(&n).expect("reply");
        assert_eq!(parse_reply_args(&ui.arguments), Some(("p1".into(), "i1".into(), "s1".into())));
        assert_eq!(ui.send_label, "Send");
        let xml = toast_xml(&n);
        assert!(xml.contains("<input id=\"reply\""));
        assert!(xml.starts_with("<toast launch=\"orrery://session/local/abc\" activationType=\"protocol\">"));
        assert!(xml.contains("arguments=\"orrery://session/local/abc\" activationType=\"protocol\"/>"));
        n.security = true;
        assert!(!toast_xml(&n).contains("<input"));
        n.security = false;
        n.actions = vec![("Yes".into(), "agent-monitor://menu?k=a&p=p&s=s".into())];
        assert!(!toast_xml(&n).contains("<input"));
        n.actions.clear();
        for broken in [String::new(), "p".repeat(2_000)] {
            n.reply = Some(crate::vm::notify::NotifyReply { pane_key: broken, ..reply.clone() });
            assert!(!toast_xml(&n).contains("<input"));
        }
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
