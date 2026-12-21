use super::channels::{list_of, str_of};
use core_vm::telegram::{project_label, topic_text};
use serde_json::{Value, json};

pub const ROUTE_SET: &str = "ccm:telegram-route-set";
pub const ROUTE_REMOVE: &str = "ccm:telegram-route-remove";
pub const DISCOVER: &str = "ccm:telegram-discover";
pub const CREATE_TOPIC: &str = "ccm:telegram-create-topic";
pub const LINK_MAX: usize = 300;
pub const TOPIC_NAME_MAX: usize = 128;
pub const TEMPLATES_MAX: usize = 8;
pub const LABEL_MAX: usize = 24;
pub const TEXT_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub project: String,
    pub label: String,
    pub place: String,
    pub broken: bool,
    pub error: Option<String>,
}

pub fn routes(state: &Value, general: &str) -> Vec<Route> {
    list_of(state, "routes")
        .iter()
        .filter_map(|r| {
            let project = str_of(r, "project")?.to_owned();
            let chat = str_of(r, "chatId").unwrap_or("");
            let thread = r.get("threadId").and_then(Value::as_f64).map(|n| n as i64);
            Some(Route {
                label: str_of(r, "label").map_or_else(|| project_label(&project), str::to_owned),
                place: topic_text(chat, thread, str_of(r, "where"), general),
                broken: r.get("broken").and_then(Value::as_bool).unwrap_or(false),
                error: str_of(r, "lastError").map(|e| e.chars().take(80).collect()),
                project,
            })
        })
        .collect()
}

pub fn route_args(project: &str, link: &str) -> Result<Vec<Value>, &'static str> {
    let (project, link) = (project.trim(), link.trim());
    if project.is_empty() {
        return Err("w9.tele.err.project");
    }
    if link.is_empty() || link.len() > LINK_MAX || link.chars().any(char::is_whitespace) {
        return Err("w9.tele.err.link");
    }
    Ok(vec![json!({ "project": project, "link": link })])
}

pub fn remove_args(project: &str) -> Vec<Value> {
    vec![json!(project)]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: String,
    pub title: String,
    pub ready: bool,
}

pub fn forum_chats(reply: &Value) -> Vec<Chat> {
    list_of(reply, "chats")
        .iter()
        .filter(|c| c.get("isForum").and_then(Value::as_bool).unwrap_or(false))
        .filter_map(|c| {
            let id = str_of(c, "chatId")?.to_owned();
            let flag = |k: &str| c.get(k).and_then(Value::as_bool).unwrap_or(false);
            Some(Chat { title: str_of(c, "title").unwrap_or(&id).to_owned(), ready: flag("botAdmin") && flag("canManageTopics"), id })
        })
        .collect()
}

pub fn topic_args(chat: &str, project: &str) -> Result<Vec<Value>, &'static str> {
    let project = project.trim();
    if project.is_empty() {
        return Err("w9.tele.err.project");
    }
    let name: String = project_label(project).chars().take(TOPIC_NAME_MAX).collect();
    Ok(vec![json!({ "chatId": chat, "project": project, "name": name })])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    pub id: String,
    pub label: String,
    pub text: String,
}

pub fn templates(state: &Value) -> Vec<Template> {
    list_of(state, "templates")
        .iter()
        .filter_map(|t| Some(Template { id: str_of(t, "id")?.to_owned(), label: str_of(t, "label")?.to_owned(), text: str_of(t, "text")?.to_owned() }))
        .collect()
}

fn ctl(c: char) -> bool {
    let n = c as u32;
    n <= 0x1f || (0x7f..=0x9f).contains(&n) || matches!(n, 0x200b..=0x200f | 0x202a..=0x202e | 0x2066..=0x2069)
}

pub fn clean_label(s: &str) -> String {
    s.chars().map(|c| if ctl(c) { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn clean_text(s: &str) -> String {
    let flat = s.replace("\r\n", "\n").replace('\r', "\n");
    flat.chars().filter(|c| *c == '\n' || !ctl(*c)).collect::<String>().trim().to_owned()
}

fn next_id(list: &[Template]) -> String {
    (1..).map(|n| format!("t{n}")).find(|id| !list.iter().any(|t| &t.id == id)).unwrap_or_default()
}

fn templates_args(list: &[Template]) -> Vec<Value> {
    let arr: Vec<Value> = list.iter().map(|t| json!({ "id": t.id, "label": t.label, "text": t.text })).collect();
    vec![json!({ "templates": arr })]
}

pub fn template_add(list: &[Template], label: &str, text: &str) -> Result<Vec<Value>, &'static str> {
    if list.len() >= TEMPLATES_MAX {
        return Err("w9.tele.tpl.err.full");
    }
    let (label, text) = (clean_label(label), clean_text(text));
    if !(1..=LABEL_MAX).contains(&label.chars().count()) {
        return Err("w9.tele.tpl.err.label");
    }
    if !(1..=TEXT_MAX).contains(&text.chars().count()) {
        return Err("w9.tele.tpl.err.text");
    }
    let mut out = list.to_vec();
    out.push(Template { id: next_id(list), label, text });
    Ok(templates_args(&out))
}

pub fn template_remove(list: &[Template], id: &str) -> Vec<Value> {
    let out: Vec<Template> = list.iter().filter(|t| t.id != id).cloned().collect();
    templates_args(&out)
}

#[cfg(test)]
#[path = "setup_tele_routes_tests.rs"]
mod tests;
