use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::derive::inbox::{InboxItem, InboxReason};
use crate::js::{collapse_space, cut_utf16, js_trim};

pub const MENU_TOAST_MAX_ANSWERS: usize = 3;
pub const ANSWER_TEXT_MAX: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MenuKind {
    Ask,
    AskMulti,
    Permission,
    Plan,
    Picker,
    CodexApproval,
}

impl MenuKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MenuKind::Ask => "ask",
            MenuKind::AskMulti => "ask-multi",
            MenuKind::Permission => "permission",
            MenuKind::Plan => "plan",
            MenuKind::Picker => "picker",
            MenuKind::CodexApproval => "codex-approval",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerMenuItem {
    pub index: i64,
    pub label: String,
    pub row: i64,
    #[serde(default)]
    pub is_other: bool,
    #[serde(default)]
    pub is_submit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerMenu {
    pub kind: MenuKind,
    pub agent: String,
    pub items: Vec<AnswerMenuItem>,
    pub numbered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxAnswerEntry {
    pub menu: AnswerMenu,
    pub question: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastOption {
    pub index: i64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxAnswerOption {
    pub index: i64,
    pub label: String,
    pub primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum InboxAnswerPlan {
    Options { sig: String, stamp: String, options: Vec<InboxAnswerOption> },
    Text { stamp: String },
}

pub fn menu_layout_key(menu: &AnswerMenu) -> String {
    let items: Vec<String> = menu.items.iter().map(|i| format!("{}:{}:{}", i.row, i.index, i.label)).collect();
    format!("{}|{}|{}", menu.kind.as_str(), menu.agent, items.join("|"))
}

pub fn menu_sig(menu: &AnswerMenu, question: &str) -> String {
    let text = format!("{}|{}", menu_layout_key(menu), question);
    let mut h: u32 = 0x811c_9dc5;
    for unit in text.encode_utf16() {
        h ^= u32::from(unit);
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("{h:08x}")
}

pub fn toast_options(menu: &AnswerMenu) -> Option<Vec<ToastOption>> {
    if menu.kind == MenuKind::AskMulti || !menu.numbered {
        return None;
    }
    let items = &menu.items;
    if items.is_empty() || items.len() > MENU_TOAST_MAX_ANSWERS {
        return None;
    }
    if items.iter().any(|i| i.is_submit || i.is_other || i.index < 1 || i.index > 9) {
        return None;
    }
    if items.iter().map(|i| i.index).collect::<HashSet<_>>().len() != items.len() {
        return None;
    }
    Some(items.iter().map(|i| ToastOption { index: i.index, label: i.label.clone() }).collect())
}

pub fn inbox_answer_plan(item: &InboxItem, entry: Option<&InboxAnswerEntry>, pane_running: bool, screen_clear: bool) -> Option<InboxAnswerPlan> {
    if item.pane_key.as_deref().is_none_or(str::is_empty) || !pane_running {
        return None;
    }
    match (item.reason, entry) {
        (InboxReason::Menu, Some(e)) => {
            let options = toast_options(&e.menu)?;
            Some(InboxAnswerPlan::Options {
                sig: menu_sig(&e.menu, &e.question),
                stamp: item.stamp.clone(),
                options: options.into_iter().enumerate().map(|(n, o)| InboxAnswerOption { index: o.index, label: o.label, primary: n == 0 }).collect(),
            })
        }
        (InboxReason::Question, None) if screen_clear => Some(InboxAnswerPlan::Text { stamp: item.stamp.clone() }),
        _ => None,
    }
}

pub fn option_label(kind: MenuKind, index: i64, label: &str) -> String {
    match kind {
        MenuKind::Permission | MenuKind::CodexApproval => label.to_string(),
        _ => format!("{index} {label}"),
    }
}

pub fn clean_answer_text(raw: &str) -> String {
    let mut spaced = String::with_capacity(raw.len());
    let mut run = false;
    for c in raw.chars() {
        if matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}') {
            if !run {
                spaced.push(' ');
                run = true;
            }
        } else {
            spaced.push(c);
            run = false;
        }
    }
    let text = collapse_space(&spaced);
    cut_utf16(js_trim(&text), ANSWER_TEXT_MAX).to_string()
}
