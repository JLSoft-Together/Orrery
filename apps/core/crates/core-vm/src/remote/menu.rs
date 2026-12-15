use serde::{Deserialize, Serialize};

use crate::derive::inbox_answer::{menu_sig, AnswerMenu, AnswerMenuItem, MenuKind};
use crate::js::cut_utf16;

pub const REMOTE_MENU_ITEMS_MAX: usize = 12;
pub const REMOTE_MENU_LABEL_MAX: usize = 120;
pub const REMOTE_MENU_QUESTION_MAX: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TermMenuItem {
    pub index: i64,
    pub label: String,
    #[serde(default)]
    pub row: i64,
    #[serde(default)]
    pub selected: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_other: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_submit: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TermMenu {
    pub kind: MenuKind,
    pub agent: String,
    pub items: Vec<TermMenuItem>,
    pub numbered: bool,
    pub confident: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MenuLike {
    pub menu: TermMenu,
    pub question: String,
    pub since: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteMenuItem {
    pub index: i64,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submit: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteMenu {
    pub sig: String,
    pub kind: MenuKind,
    pub agent: String,
    pub question: String,
    pub items: Vec<RemoteMenuItem>,
    pub numbered: bool,
    pub confident: bool,
    pub since: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RemoteErrorCode {
    NotFound,
    Stale,
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum PickOutcome {
    Item { item: TermMenuItem },
    Error { error: RemoteErrorCode },
}

fn answer_menu(menu: &TermMenu) -> AnswerMenu {
    AnswerMenu {
        kind: menu.kind,
        agent: menu.agent.clone(),
        numbered: menu.numbered,
        items: menu
            .items
            .iter()
            .map(|i| AnswerMenuItem { index: i.index, label: i.label.clone(), row: i.row, is_other: i.is_other.unwrap_or(false), is_submit: i.is_submit.unwrap_or(false) })
            .collect(),
    }
}

fn clip(s: &str, max: usize) -> String {
    cut_utf16(s, max).to_string()
}

pub fn remote_menu_of(entry: Option<&MenuLike>) -> Option<RemoteMenu> {
    let entry = entry?;
    let menu = &entry.menu;
    if !menu.confident && menu.kind != MenuKind::Permission && menu.kind != MenuKind::CodexApproval {
        return None;
    }
    let items: Vec<RemoteMenuItem> = menu
        .items
        .iter()
        .take(REMOTE_MENU_ITEMS_MAX)
        .map(|i| RemoteMenuItem {
            index: i.index,
            label: clip(&i.label, REMOTE_MENU_LABEL_MAX),
            selected: i.selected.then_some(true),
            checked: i.checked,
            other: i.is_other.filter(|b| *b).map(|_| true),
            submit: i.is_submit.filter(|b| *b).map(|_| true),
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    Some(RemoteMenu {
        sig: menu_sig(&answer_menu(menu), &entry.question),
        kind: menu.kind,
        agent: menu.agent.clone(),
        question: clip(&entry.question, REMOTE_MENU_QUESTION_MAX),
        items,
        numbered: menu.numbered,
        confident: menu.confident,
        since: entry.since,
    })
}

pub fn pick_for_phone(entry: Option<&MenuLike>, sig: &str, index: i64) -> PickOutcome {
    let fail = |error| PickOutcome::Error { error };
    let Some(entry) = entry else { return fail(RemoteErrorCode::NotFound) };
    if menu_sig(&answer_menu(&entry.menu), &entry.question) != sig {
        return fail(RemoteErrorCode::Stale);
    }
    let Some(item) = entry.menu.items.iter().find(|i| i.index == index) else { return fail(RemoteErrorCode::NotFound) };
    if item.is_other == Some(true) {
        return fail(RemoteErrorCode::Invalid);
    }
    PickOutcome::Item { item: item.clone() }
}
