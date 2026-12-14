use sha1::{Digest, Sha1};

pub const MAX_ANSWERS: usize = 3;
pub const MAX_ACTIONS_WINRT: usize = 5;
pub const GROUP: &str = "ccm";
pub const REPLY_INPUT_ID: &str = "reply";

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub placeholder: String,
    pub send_label: String,
    pub send_args: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    pub tag: String,
    pub title: String,
    pub body: String,
    pub url: String,
    pub open: String,
    pub dismiss: String,
    pub persistent: bool,
    pub snooze: Option<(String, String)>,
    pub answers: Vec<Answer>,
    pub reply: Option<Reply>,
}

pub fn tag_of(key: &str) -> String {
    Sha1::digest(key.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn esc(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for c in v.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

fn protocol_action(label: &str, args: &str) -> String {
    format!("<action content='{}' arguments='{}' activationType='protocol'/>", esc(label), esc(args))
}

pub fn action_count(t: &Toast) -> usize {
    let snooze = t.snooze.as_ref().filter(|(u, _)| !u.is_empty()).is_some() as usize;
    t.answers.len().min(MAX_ANSWERS) + 1 + snooze + 1 + t.reply.is_some() as usize
}

pub fn xml(t: &Toast) -> String {
    let url = esc(&t.url);
    let scenario = if t.persistent { " scenario='reminder'" } else { "" };
    let answers: String = t.answers.iter().take(MAX_ANSWERS).map(|a| protocol_action(&a.label, &a.url)).collect();
    let snooze = t.snooze.as_ref().filter(|(u, _)| !u.is_empty()).map_or(String::new(), |(u, l)| protocol_action(l, u));
    let reply = t.reply.as_ref().map_or(String::new(), |r| {
        format!(
            "<input id='{REPLY_INPUT_ID}' type='text' placeHolderContent='{}'/><action content='{}' arguments='{}' activationType='foreground' hint-inputId='{REPLY_INPUT_ID}'/>",
            esc(&r.placeholder),
            esc(&r.send_label),
            esc(&r.send_args)
        )
    });
    format!(
        "<toast{scenario} activationType='protocol' launch='{url}'><visual><binding template='ToastGeneric'><text>{}</text><text>{}</text></binding></visual><actions>{reply}{answers}<action content='{}' arguments='{url}' activationType='protocol'/>{snooze}<action content='{}' arguments='dismiss' activationType='system'/></actions></toast>",
        esc(&t.title),
        esc(&t.body),
        esc(&t.open),
        esc(&t.dismiss)
    )
}

pub fn sample(tag_key: &str, pane: &str) -> Toast {
    Toast {
        tag: tag_of(tag_key),
        title: "Orrery spike S4 test".into(),
        body: "Neutral test toast, safe to dismiss".into(),
        url: crate::link::PREFIX.to_owned() + "focus?pane=" + pane,
        open: "Open".into(),
        dismiss: "Dismiss".into(),
        persistent: false,
        snooze: Some((format!("{}snooze?pane={pane}&m=30", crate::link::PREFIX), "Snooze".into())),
        answers: (1..=3).map(|i| Answer { label: format!("Choice {i}"), url: crate::link::menu_url(pane, &i.to_string()) }).collect(),
        reply: None,
    }
}

pub fn sample_reply(tag_key: &str, pane: &str) -> Toast {
    Toast {
        answers: Vec::new(),
        snooze: None,
        reply: Some(Reply { placeholder: "Type a reply".into(), send_label: "Send".into(), send_args: format!("send:{pane}") }),
        ..sample(tag_key, pane)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Toast {
        Toast {
            tag: "abc".into(),
            title: "T <1>".into(),
            body: "B & 'q'".into(),
            url: "agent-monitor://focus?k=a&t=b".into(),
            open: "Open".into(),
            dismiss: "Dismiss".into(),
            persistent: true,
            snooze: None,
            answers: Vec::new(),
            reply: None,
        }
    }

    #[test]
    fn tag_is_the_sha1_prefix_of_the_tauri_shell() {
        assert_eq!(tag_of("test"), "a94a8fe5ccb19ba6");
        assert_eq!(tag_of("waiting:t1").len(), 16);
    }

    #[test]
    fn xml_matches_the_tauri_shell_byte_for_byte() {
        assert_eq!(
            xml(&base()),
            "<toast scenario='reminder' activationType='protocol' launch='agent-monitor://focus?k=a&amp;t=b'><visual><binding template='ToastGeneric'><text>T &lt;1&gt;</text><text>B &amp; &apos;q&apos;</text></binding></visual><actions><action content='Open' arguments='agent-monitor://focus?k=a&amp;t=b' activationType='protocol'/><action content='Dismiss' arguments='dismiss' activationType='system'/></actions></toast>"
        );
    }

    #[test]
    fn at_most_three_answers_then_open_snooze_dismiss() {
        let mut t = base();
        t.persistent = false;
        t.snooze = Some(("agent-monitor://snooze?m=30".into(), "Later".into()));
        t.answers = (0..5).map(|i| Answer { label: format!("A{i}"), url: format!("agent-monitor://menu?i={i}") }).collect();
        let x = xml(&t);
        assert!(x.starts_with("<toast activationType='protocol'"));
        assert!(x.contains("A2") && !x.contains("A3"));
        assert!(x.contains("<action content='Later' arguments='agent-monitor://snooze?m=30' activationType='protocol'/><action content='Dismiss'"));
        assert_eq!(action_count(&t), 6);
    }

    #[test]
    fn empty_snooze_url_drops_the_snooze_button() {
        let mut t = base();
        t.snooze = Some((String::new(), "Later".into()));
        assert!(!xml(&t).contains("Later"));
        assert_eq!(action_count(&t), 2);
    }

    #[test]
    fn reply_toast_has_input_and_foreground_send_bound_to_it() {
        let x = xml(&sample_reply("k", "p1"));
        assert!(x.contains("<input id='reply' type='text' placeHolderContent='Type a reply'/>"));
        assert!(x.contains("<action content='Send' arguments='send:p1' activationType='foreground' hint-inputId='reply'/>"));
        let input_at = x.find("<input").unwrap();
        let send_at = x.find("content='Send'").unwrap();
        assert!(input_at < send_at);
    }

    #[test]
    fn reply_toast_keeps_the_other_buttons_inside_the_winrt_limit() {
        let t = sample_reply("k", "p1");
        assert_eq!(action_count(&t), 3);
        assert!(action_count(&t) <= MAX_ACTIONS_WINRT);
    }

    #[test]
    fn full_sample_has_six_actions_which_is_over_the_winrt_limit() {
        assert_eq!(action_count(&sample("k", "p1")), 6);
        assert!(action_count(&sample("k", "p1")) > MAX_ACTIONS_WINRT);
    }

    #[test]
    fn xml_is_well_formed_for_hostile_text() {
        let mut t = base();
        t.title = "<&>\"'".into();
        let x = xml(&t);
        assert!(x.contains("&lt;&amp;&gt;&quot;&apos;"));
    }
}
