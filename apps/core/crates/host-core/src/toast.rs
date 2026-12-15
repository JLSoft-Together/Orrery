use std::path::Path;

use serde_json::Value;
use sha1::{Digest, Sha1};

use crate::core::HostCore;
use crate::ui::{Notice, ToastAction};

const MAX_TEXT: usize = 4096;
const MAX_ID: usize = 200;
pub const MAX_ANSWERS: usize = 3;
pub const GROUP: &str = "ccm";
pub const POWERSHELL_APP_ID: &str = "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe";

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub label: String,
    pub url: String,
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
}

pub fn tag_of(key: &str) -> String {
    Sha1::digest(key.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn text(v: &Value, max: usize) -> Option<&str> {
    v.as_str().filter(|s| js_len(s) <= max)
}

pub fn parse_full(v: &Value) -> Option<Toast> {
    if v.get("type").and_then(Value::as_str) != Some("toast.show") {
        return None;
    }
    let tag = text(&v["tag"], MAX_ID).filter(|t| !t.is_empty())?;
    let persistent = v.get("persistent").and_then(Value::as_bool)?;
    let (title, body, url) = (text(&v["title"], MAX_TEXT)?, text(&v["body"], MAX_TEXT)?, text(&v["url"], MAX_TEXT)?);
    let (open, dismiss) = (text(&v["open"], MAX_ID)?, text(&v["dismiss"], MAX_ID)?);
    let snooze_url = match v.get("snoozeUrl") {
        None => None,
        Some(s) => Some(text(s, MAX_TEXT)?),
    };
    let snooze_label = match v.get("snoozeLabel") {
        None => None,
        Some(s) => Some(text(s, MAX_ID)?),
    };
    Some(Toast {
        tag: tag.into(),
        title: title.into(),
        body: body.into(),
        url: url.into(),
        open: open.into(),
        dismiss: dismiss.into(),
        persistent,
        snooze: snooze_url.zip(snooze_label).map(|(u, l)| (u.to_owned(), l.to_owned())),
        answers: Vec::new(),
    })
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

pub fn notice_of(t: &Toast) -> Notice {
    let mut actions: Vec<ToastAction> = t.answers.iter().take(MAX_ANSWERS).map(|a| ToastAction { id: a.url.clone(), label: a.label.clone() }).collect();
    actions.push(ToastAction { id: t.url.clone(), label: t.open.clone() });
    if let Some((url, label)) = t.snooze.as_ref().filter(|(u, _)| !u.is_empty()) {
        actions.push(ToastAction { id: url.clone(), label: label.clone() });
    }
    Notice {
        tag: Some(t.tag.clone()),
        title: t.title.clone(),
        body: t.body.clone(),
        actions,
        reply: None,
        link: Some(t.url.clone()),
        silent: false,
        persistent: t.persistent,
        dismiss: Some(t.dismiss.clone()),
    }
}

pub fn notice_xml(n: &Notice) -> String {
    let url = esc(n.link.as_deref().unwrap_or_default());
    let scenario = if n.persistent { " scenario='reminder'" } else { "" };
    let actions: String = n.actions.iter().map(|a| format!("<action content='{}' arguments='{}' activationType='protocol'/>", esc(&a.label), esc(&a.id))).collect();
    let dismiss = n.dismiss.as_ref().map_or(String::new(), |d| format!("<action content='{}' arguments='dismiss' activationType='system'/>", esc(d)));
    format!(
        "<toast{scenario} activationType='protocol' launch='{url}'><visual><binding template='ToastGeneric'><text>{}</text><text>{}</text></binding></visual><actions>{actions}{dismiss}</actions></toast>",
        esc(&n.title),
        esc(&n.body)
    )
}

pub fn xml(t: &Toast) -> String {
    notice_xml(&notice_of(t))
}

pub fn dev_build(exe_dir: &Path) -> bool {
    exe_dir.ends_with(Path::new("target").join("debug")) || exe_dir.ends_with(Path::new("target").join("release"))
}

pub fn app_id(identifier: &str, exe_dir: Option<&Path>) -> String {
    if exe_dir.is_none_or(dev_build) {
        POWERSHELL_APP_ID.to_owned()
    } else {
        identifier.to_owned()
    }
}

pub fn enabled(core: &HostCore) -> bool {
    core.serve_cfg.toast.is_some()
}

pub fn refresh_health(core: &HostCore) {
    if cfg!(windows) && enabled(core) {
        core.bridge().refresh_toast_health();
    }
}

pub fn handle(core: &HostCore, msg: &Value) {
    if !enabled(core) {
        return;
    }
    if !cfg!(windows) {
        crate::attention::handle(core, msg);
        return;
    }
    match msg.get("type").and_then(Value::as_str) {
        Some("toast.hide") => {
            if let Some(tag) = text(&msg["tag"], MAX_ID).filter(|t| !t.is_empty()) {
                core.ui().withdraw(tag);
            }
        }
        Some("toast.show") => {
            let Some(t) = parse_full(msg) else { return };
            let test = t.tag == tag_of("test");
            core.ui().notify(&notice_of(&t));
            if test {
                refresh_health(core);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
