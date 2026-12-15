use super::pair::is_hidden;

pub struct RemoteText {
    pub unknown_title: &'static str,
    pub unknown_body: &'static str,
    pub connected_title: &'static str,
    vi: bool,
}

const EN: RemoteText = RemoteText {
    unknown_title: "Orrery Remote",
    unknown_body: "An unknown device tried to connect and was refused.",
    connected_title: "Orrery Remote",
    vi: false,
};

const VI: RemoteText = RemoteText {
    unknown_title: "Orrery Remote",
    unknown_body: "Một thiết bị lạ thử kết nối và đã bị từ chối.",
    connected_title: "Orrery Remote",
    vi: true,
};

pub fn remote_text(locale: &str) -> &'static RemoteText {
    if locale == "en" {
        &EN
    } else {
        &VI
    }
}

pub fn shown_name(name: &str) -> String {
    let kept: String = name
        .chars()
        .filter(|c| !c.is_control() && !is_hidden(*c) && !matches!(c, '«' | '»' | '“' | '”' | '‘' | '’' | '"' | '\'' | '`'))
        .collect();
    let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    if kept.is_empty() {
        "?".to_owned()
    } else {
        kept
    }
}

impl RemoteText {
    pub fn connected_body(&self, name: &str) -> String {
        if self.vi {
            format!("«{name}» đã kết nối.")
        } else {
            format!("“{name}” connected.")
        }
    }
}
