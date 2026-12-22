use super::appdata::{AppDataView, Detail, Stage, cancelled, failure};
use crate::ui::i18n::t;
use crate::vm::channels::{self, bool_of};
use crate::vm::devices_data::{PrefEntry, parse_prefs, pref_after};
use gpui::{Context, UniformListScrollHandle};
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct EditState {
    pub key: String,
    pub kind: String,
    pub before: Value,
}

#[derive(Clone, Debug)]
pub struct PrefsState {
    pub entries: Vec<PrefEntry>,
    pub has_original: bool,
    pub revealed: HashSet<String>,
    pub edit: Option<EditState>,
    pub scroll: UniformListScrollHandle,
}

impl PartialEq for PrefsState {
    fn eq(&self, o: &PrefsState) -> bool {
        self.entries == o.entries && self.has_original == o.has_original && self.revealed == o.revealed && self.edit == o.edit
    }
}

impl PrefsState {
    fn of(v: &Value) -> PrefsState {
        PrefsState { entries: parse_prefs(v), has_original: bool_of(v, "hasOriginal"), revealed: HashSet::new(), edit: None, scroll: UniformListScrollHandle::new() }
    }
}

impl AppDataView {
    pub fn prefs(&self) -> Option<&PrefsState> {
        match self.detail.ready() {
            Some(Detail::Prefs(p)) => Some(p),
            _ => None,
        }
    }

    fn prefs_mut(&mut self) -> Option<&mut PrefsState> {
        match self.detail.ready_mut() {
            Some(Detail::Prefs(p)) => Some(p),
            _ => None,
        }
    }

    pub fn open_prefs(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(pkg) = self.pkg.clone() else { return };
        let turn = self.begin_detail(name, cx);
        channels::request(cx, "ccm:appdata-prefs-read", vec![json!(self.serial), json!(pkg), json!(name)], move |this, r, cx| {
            if this.detail_gen != turn {
                return;
            }
            this.detail = match failure(&r, cx) {
                Some(e) => Stage::Failed(e),
                None => Stage::Ready(Detail::Prefs(PrefsState::of(&r.unwrap_or_default()))),
            };
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle_reveal(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(p) = self.prefs_mut()
            && !p.revealed.remove(key)
        {
            p.revealed.insert(key.to_owned());
        }
        cx.notify();
    }

    pub fn begin_edit(&mut self, key: &str, cx: &mut Context<Self>) {
        if self.working {
            return;
        }
        let Some(e) = self.prefs().and_then(|p| p.entries.iter().find(|e| e.key == key)).filter(|e| e.editable()).cloned() else { return };
        let text = e.edit_text();
        if e.kind == "set" {
            self.set_input.update(cx, |i, cx| i.set_text(&text, cx));
        } else {
            self.value_input.update(cx, |i, cx| i.set_text(&text, cx));
        }
        if let Some(p) = self.prefs_mut() {
            p.edit = Some(EditState { key: e.key, kind: e.kind, before: e.raw });
        }
        self.note = None;
        cx.notify();
    }

    pub fn cancel_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.prefs_mut() {
            p.edit = None;
        }
        cx.notify();
    }

    pub fn set_edit_text(&mut self, text: &str, cx: &mut Context<Self>) {
        match self.prefs().and_then(|p| p.edit.as_ref()).map(|e| e.kind == "set") {
            Some(true) => self.set_input.update(cx, |i, cx| i.set_text(text, cx)),
            Some(false) => self.value_input.update(cx, |i, cx| i.set_text(text, cx)),
            None => {}
        }
        cx.notify();
    }

    pub fn edit_after(&self, cx: &gpui::App) -> Option<Value> {
        let e = self.prefs()?.edit.as_ref()?;
        let text = if e.kind == "set" { self.set_input.read(cx).text().to_owned() } else { self.value_input.read(cx).text().to_owned() };
        pref_after(&e.kind, &text)
    }

    pub fn write_pref(&mut self, cx: &mut Context<Self>) {
        let Some(after) = self.edit_after(cx) else { return };
        let Some(e) = self.prefs().and_then(|p| p.edit.clone()).filter(|e| e.before != after) else { return };
        let entry = json!({ "key": e.key, "type": e.kind, "before": e.before, "after": after });
        self.prefs_call("ccm:appdata-prefs-write", Some(entry), "devices.data.written", cx);
    }

    pub fn restore_prefs(&mut self, cx: &mut Context<Self>) {
        if self.prefs().is_some_and(|p| p.has_original) {
            self.prefs_call("ccm:appdata-prefs-restore", None, "devices.data.restored", cx);
        }
    }

    fn prefs_call(&mut self, channel: &'static str, entry: Option<Value>, done: &'static str, cx: &mut Context<Self>) {
        let (Some(pkg), Some(name)) = (self.pkg.clone(), self.open.clone()) else { return };
        if self.working {
            return;
        }
        let mut args = vec![json!(self.serial), json!(pkg), json!(name)];
        args.extend(entry);
        self.working = true;
        self.note = None;
        let turn = self.detail_gen;
        channels::request(cx, channel, args, move |this, r, cx| {
            this.working = false;
            cx.notify();
            if this.detail_gen != turn || cancelled(&r) {
                return;
            }
            match failure(&r, cx) {
                Some(e) => this.set_note(e, true),
                None => {
                    this.detail = Stage::Ready(Detail::Prefs(PrefsState::of(&r.unwrap_or_default())));
                    this.set_note(t(cx, done), false);
                }
            }
        });
        cx.notify();
    }
}
