use serde::{Deserialize, Serialize};

use crate::collate::locale_compare;
use crate::text::strip_marks;

pub const BOTFATHER_URL: &str = "https://t.me/BotFather";
const GROUP_RIGHTS: &str = "manage_topics+pin_messages+delete_messages";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    pub thread_id: i64,
    pub name: String,
}

fn is_sep(c: char) -> bool {
    c == '\\' || c == '/'
}

pub fn project_label(dir: &str) -> String {
    let trimmed = dir.trim_end_matches(is_sep);
    let last = trimmed.rsplit(is_sep).next().unwrap_or("");
    if last.is_empty() {
        dir.to_string()
    } else {
        last.to_string()
    }
}

fn bot_ok(bot: &str) -> bool {
    let b = bot.as_bytes();
    (4..=32).contains(&b.len()) && b[0].is_ascii_alphabetic() && b[1..].iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

pub fn pair_link(bot: Option<&str>, code: Option<&str>) -> Option<String> {
    let (bot, code) = (bot.filter(|b| !b.is_empty())?, code.filter(|c| !c.is_empty())?);
    if bot_ok(bot) && code.len() == 6 && code.bytes().all(|c| c.is_ascii_digit()) {
        Some(format!("https://t.me/{bot}?start={code}"))
    } else {
        None
    }
}

pub fn group_link(bot: Option<&str>) -> Option<String> {
    let bot = bot.filter(|b| bot_ok(b))?;
    Some(format!("https://t.me/{bot}?startgroup=orrery&admin={GROUP_RIGHTS}"))
}

pub fn topic_text(chat_id: &str, thread_id: Option<i64>, location: Option<&str>, general: &str) -> String {
    match location {
        Some(w) => w.to_string(),
        None => match thread_id {
            None => format!("{chat_id}, {general}"),
            Some(t) => format!("{chat_id}, #{t}"),
        },
    }
}

pub fn countdown(until: Option<f64>, at: f64) -> Option<String> {
    let until = until?;
    let s = ((until - at) / 1000.0).ceil().max(0.0) as i64;
    Some(format!("{}:{:02}", s / 60, s % 60))
}

fn dir_key(d: &str) -> String {
    d.trim_end_matches(is_sep).to_lowercase()
}

pub fn project_choices(dirs: &[Option<String>], taken: &[String]) -> Vec<String> {
    let used: Vec<String> = taken.iter().map(|d| dir_key(d)).collect();
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for d in dirs.iter().flatten().filter(|d| !d.is_empty()) {
        let k = dir_key(d);
        if k.is_empty() || seen.contains(&k) || used.contains(&k) {
            continue;
        }
        seen.push(k);
        let t = d.trim_end_matches(is_sep);
        out.push(if t.is_empty() { d.clone() } else { t.to_string() });
    }
    out.sort_by(|a, b| locale_compare(&project_label(a), &project_label(b)));
    out
}

fn name_key(s: &str) -> String {
    let lowered = s.to_lowercase().replace('đ', "d");
    strip_marks(&lowered).chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}

pub fn suggest_topic<'a>(topics: &'a [Topic], project: &str) -> Option<&'a Topic> {
    let p = name_key(project);
    if p.is_empty() {
        return None;
    }
    topics.iter().find(|x| name_key(&x.name) == p).or_else(|| if p.len() >= 3 { topics.iter().find(|x| name_key(&x.name).contains(&p)) } else { None })
}

pub fn topic_url(chat_id: &str, thread_id: Option<i64>) -> Option<String> {
    let rest = chat_id.strip_prefix("-100")?;
    if rest.is_empty() || !rest.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(format!("https://t.me/c/{rest}/{}", thread_id.unwrap_or(1)))
}

pub fn suggest_topics<P>(projects: &[P], topics: &[Topic], name: impl Fn(&P) -> String) -> Vec<(usize, Topic)> {
    let mut left: Vec<Topic> = topics.to_vec();
    let mut out = Vec::new();
    for (i, p) in projects.iter().enumerate() {
        let Some(found) = suggest_topic(&left, &name(p)).cloned() else { continue };
        if let Some(pos) = left.iter().position(|t| *t == found) {
            left.remove(pos);
        }
        out.push((i, found));
    }
    out
}
