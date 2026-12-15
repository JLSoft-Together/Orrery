use std::collections::HashMap;

use core_vm::derive::counts::folder_of;
use core_vm::derive::inbox::InboxNote;
use core_vm::derive::inbox_answer::{menu_sig, toast_options, MenuKind};
use serde_json::{json, Value};

use super::facts::{flag, Facts, KEY_CLICK_MENU, KEY_MENU_TOAST};
use super::text::Text;
use crate::core::HostCore;
use crate::menu_toast::Action;
use crate::monitor::answer_menu;
use crate::term_hub::BoardPane;

pub use super::answer::{send_text, TextResult};

pub fn parse_notes(raw: &Value) -> HashMap<String, InboxNote> {
    let Some(map) = raw.as_object() else { return HashMap::new() };
    map.iter().filter_map(|(k, v)| serde_json::from_value::<InboxNote>(v.clone()).ok().map(|n| (k.clone(), n))).collect()
}

pub fn set_notes(core: &HostCore, raw: &Value) {
    core.vm().inputs().set_host_notes(parse_notes(raw));
}

fn kind_label(t: &Text, kind: MenuKind) -> &str {
    match kind {
        MenuKind::Ask | MenuKind::AskMulti => t.kind_ask,
        MenuKind::Permission => t.kind_permission,
        MenuKind::Plan => t.kind_plan,
        MenuKind::Picker => t.kind_picker,
        MenuKind::CodexApproval => t.kind_approval,
    }
}

pub fn menu_payload(enabled: bool, t: &Text, facts: &Facts, panes: &[BoardPane], terminal_of: &dyn Fn(u32) -> Option<String>) -> Value {
    let mut entries = Vec::new();
    for p in panes.iter().filter(|p| p.running) {
        let Some(m) = p.menu.as_ref() else { continue };
        let am = answer_menu(&m.menu);
        let terminal = terminal_of(p.pid);
        let cwd = terminal.as_deref().and_then(|id| facts.term(id)).and_then(|x| x.cwd.as_deref());
        let title = if m.question.trim().is_empty() { kind_label(t, am.kind).to_owned() } else { m.question.clone() };
        let mut e = json!({ "paneKey": p.id, "sig": menu_sig(&am, &m.question), "title": title, "place": folder_of(cwd) });
        if let Some(id) = terminal {
            e["terminalId"] = json!(id);
        }
        if let Some(opts) = toast_options(&am) {
            e["options"] = json!(opts.iter().map(|o| json!({ "index": o.index, "label": o.label })).collect::<Vec<_>>());
        }
        entries.push(e);
    }
    json!({ "enabled": enabled, "open": t.menu_open, "dismiss": t.menu_dismiss, "entries": entries })
}

pub fn menu_enabled(core: &HostCore, facts: &Facts, now_ms: i64, offset_min: i32) -> bool {
    flag(core, KEY_CLICK_MENU, true) && flag(core, KEY_MENU_TOAST, true) && facts.waiting_covered && !facts.is_quiet(now_ms, offset_min)
}

pub fn answer_keys_for(pane: Option<BoardPane>, sig: &str, index: u8) -> Result<(String, usize), String> {
    let pane = pane.ok_or("no such pane")?;
    if !pane.running {
        return Err("pane ended".into());
    }
    let m = pane.menu.ok_or("no menu on screen")?;
    if menu_sig(&answer_menu(&m.menu), &m.question) != sig {
        return Err("menu changed".into());
    }
    let at = m.menu.items.iter().position(|i| i.index == u32::from(index)).ok_or("no such choice")?;
    Ok((pane.id, at))
}

pub fn on_menu_action(core: &HostCore, action: &Action) {
    let Action::Answer { pane_key, sig, index } = action else { return };
    let Some(arc) = core.arc() else { return };
    let target = answer_keys_for(core.vm().inputs().board.pane(pane_key), sig, *index);
    let sent = target.and_then(|(pane, at)| crate::facade::term_hub(&arc).answer_menu(&pane, at));
    if let Err(e) = sent {
        eprintln!("[host] menu toast answer: {e}");
    }
}

#[cfg(test)]
mod tests;
