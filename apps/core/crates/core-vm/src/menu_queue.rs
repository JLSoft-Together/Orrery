use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::collate::locale_compare;
use crate::derive::inbox_answer::{menu_layout_key, menu_sig, toast_options, AnswerMenu, AnswerMenuItem, ToastOption};
use crate::remote::ser_num;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuToastRow {
    pub pane_key: String,
    pub menu: AnswerMenu,
    pub question: String,
    pub title: String,
    pub place: String,
    #[serde(default)]
    pub terminal_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuToastEntry {
    pub pane_key: String,
    pub sig: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_id: Option<String>,
    pub title: String,
    pub place: String,
    pub options: Option<Vec<ToastOption>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MenuToastPayload {
    pub enabled: bool,
    pub open: String,
    pub dismiss: String,
    pub entries: Vec<MenuToastEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum MenuToastAction {
    #[serde(rename_all = "camelCase")]
    Answer { pane_key: String, sig: String, index: i64 },
    #[serde(rename_all = "camelCase")]
    Open { pane_key: String, sig: String },
}

pub fn build_menu_toast_payload(enabled: bool, open: &str, dismiss: &str, rows: &[MenuToastRow]) -> MenuToastPayload {
    let entries = if enabled {
        rows.iter()
            .map(|r| MenuToastEntry {
                pane_key: r.pane_key.clone(),
                sig: menu_sig(&r.menu, &r.question),
                terminal_id: r.terminal_id.clone().filter(|t| !t.is_empty()),
                title: r.title.clone(),
                place: r.place.clone(),
                options: toast_options(&r.menu),
            })
            .collect()
    } else {
        Vec::new()
    };
    MenuToastPayload { enabled, open: open.to_string(), dismiss: dismiss.to_string(), entries }
}

pub fn parse_menu_toast_action(data: &Value) -> Option<MenuToastAction> {
    let o = data.as_object()?;
    let pane_key = o.get("paneKey")?.as_str().filter(|s| !s.is_empty())?.to_string();
    let sig = o.get("sig")?.as_str().filter(|s| !s.is_empty())?.to_string();
    match o.get("type").and_then(Value::as_str) {
        Some("open") => Some(MenuToastAction::Open { pane_key, sig }),
        Some("answer") => {
            let index = o.get("index").and_then(Value::as_f64).filter(|i| i.fract() == 0.0)?;
            Some(MenuToastAction::Answer { pane_key, sig, index: index as i64 })
        }
        _ => None,
    }
}

pub fn item_for_answer<'a>(menu: &'a AnswerMenu, question: &str, sig: &str, index: i64) -> Option<&'a AnswerMenuItem> {
    if menu_sig(menu, question) != sig || toast_options(menu).is_none() {
        return None;
    }
    menu.items.iter().find(|i| i.index == index)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuEntry {
    pub pane_key: String,
    pub menu: AnswerMenu,
    pub question: String,
    #[serde(serialize_with = "ser_num")]
    pub since: f64,
    pub layout: String,
}

pub fn next_in_queue<'a>(keys: &'a [String], current: Option<&str>) -> Option<&'a str> {
    if keys.is_empty() {
        return None;
    }
    let at = current.and_then(|c| keys.iter().position(|k| k == c)).map_or(-1, |i| i as i64);
    keys.get(((at + 1) as usize) % keys.len()).map(String::as_str)
}

pub type MenuPicker = Box<dyn Fn(&AnswerMenuItem)>;

#[derive(Default)]
pub struct MenuQueue {
    by_pane: BTreeMap<String, MenuEntry>,
    pickers: BTreeMap<String, (u64, MenuPicker)>,
    seq: u64,
}

impl MenuQueue {
    pub fn entries(&self) -> Vec<&MenuEntry> {
        let mut list: Vec<&MenuEntry> = self.by_pane.values().collect();
        list.sort_by(|a, b| a.since.total_cmp(&b.since).then_with(|| locale_compare(&a.pane_key, &b.pane_key)));
        list
    }

    pub fn count(&self) -> usize {
        self.by_pane.len()
    }

    pub fn report(&mut self, pane_key: &str, seen: Option<(AnswerMenu, String)>, at: f64) {
        let Some((menu, question)) = seen else { return self.forget(pane_key) };
        let layout = menu_layout_key(&menu);
        let keep = self.by_pane.get(pane_key).filter(|c| c.layout == layout && c.question == question).map(|c| c.since);
        self.by_pane.insert(pane_key.to_string(), MenuEntry { pane_key: pane_key.to_string(), menu, question, since: keep.unwrap_or(at), layout });
    }

    pub fn forget(&mut self, pane_key: &str) {
        self.by_pane.remove(pane_key);
    }

    pub fn register(&mut self, pane_key: &str, picker: MenuPicker) -> u64 {
        self.seq += 1;
        self.pickers.insert(pane_key.to_string(), (self.seq, picker));
        self.seq
    }

    pub fn unregister(&mut self, pane_key: &str, id: u64) {
        if self.pickers.get(pane_key).is_some_and(|(cur, _)| *cur == id) {
            self.pickers.remove(pane_key);
        }
        self.forget(pane_key);
    }

    pub fn entry_of(&self, pane_key: &str) -> Option<&MenuEntry> {
        self.by_pane.get(pane_key)
    }

    pub fn next(&self, current: Option<&str>) -> Option<String> {
        let keys: Vec<String> = self.entries().iter().map(|e| e.pane_key.clone()).collect();
        next_in_queue(&keys, current).map(String::from)
    }

    pub fn answer(&self, pane_key: &str, item: &AnswerMenuItem) -> bool {
        match self.pickers.get(pane_key) {
            Some((_, pick)) => {
                pick(item);
                true
            }
            None => false,
        }
    }

    pub fn answer_toast(&self, action: &MenuToastAction) -> bool {
        let MenuToastAction::Answer { pane_key, sig, index } = action else { return false };
        let Some(entry) = self.by_pane.get(pane_key) else { return false };
        match item_for_answer(&entry.menu, &entry.question, sig, *index) {
            Some(item) => self.answer(pane_key, item),
            None => false,
        }
    }
}
