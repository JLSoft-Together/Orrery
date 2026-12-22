use super::commands::{CoreCommand, clean_alias};
use super::dto::Event;
use super::machines::{Questions, SessionRef};
use super::marks::{clean_note, migrate_pin_keys, move_pin, pin_key, set_local_note};
use super::model::VmModel;
use super::state::MonitorState;
use super::tree::RailTree;
use gpui::Context;

fn now_ms() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

impl VmModel {
    pub fn state_for(&self, r: &SessionRef) -> Option<&MonitorState> {
        if r.machine == self.local.id {
            return self.state.terminal(&r.id).map(|_| &self.state);
        }
        self.peers.iter().find(|p| p.info.id == r.machine && p.state.terminal(&r.id).is_some()).map(|p| &p.state)
    }

    pub fn questions_of(&self, machine: &str) -> Option<&Questions> {
        if machine == self.local.id {
            return Some(&self.questions);
        }
        self.peers.iter().find(|p| p.info.id == machine).map(|p| &p.questions)
    }

    pub fn set_pinned(&mut self, ids: impl IntoIterator<Item = String>, cx: &mut Context<Self>) {
        self.pin_order = ids.into_iter().collect();
        self.pinned = self.pin_order.iter().cloned().collect();
        self.after_local_change(cx);
    }

    fn save_pins(&mut self, cx: &mut Context<Self>) {
        let list = self.pin_order.clone();
        super::prefs_store::update(cx, |p| p.pinned = list);
        self.after_local_change(cx);
    }

    pub fn toggle_pin(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        self.toggle_pin_key(id.to_owned(), cx)
    }

    pub fn toggle_pin_of(&mut self, r: &SessionRef, cx: &mut Context<Self>) -> bool {
        self.toggle_pin_key(pin_key(&r.machine, &r.id), cx)
    }

    fn toggle_pin_key(&mut self, key: String, cx: &mut Context<Self>) -> bool {
        let on = !self.pinned.remove(&key);
        if on {
            self.pinned.insert(key.clone());
            self.pin_order.push(key);
        } else {
            self.pin_order.retain(|p| *p != key);
        }
        self.save_pins(cx);
        on
    }

    pub fn pin_key_of(&self, id: &str) -> String {
        self.state_of(id).map_or_else(|| id.to_owned(), |(m, _)| pin_key(&m.id, id))
    }

    pub fn is_pinned(&self, id: &str) -> bool {
        self.pinned.contains(&self.pin_key_of(id))
    }

    pub(super) fn migrate_peer_pins(&mut self, cx: &mut Context<Self>) {
        if !self.received || self.peers.is_empty() {
            return;
        }
        let mut order = self.pin_order.clone();
        let changed = migrate_pin_keys(
            &mut order,
            |id| self.state.terminal(id).is_some(),
            |id| {
                let mut owners = self.peers.iter().filter(|p| p.state.terminal(id).is_some());
                match (owners.next(), owners.next()) {
                    (Some(p), None) => Some(p.info.id.clone()),
                    _ => None,
                }
            },
        );
        if changed {
            self.pinned = order.iter().cloned().collect();
            self.pin_order = order;
            self.save_pins(cx);
        }
    }

    pub fn is_pinned_of(&self, r: &SessionRef) -> bool {
        self.pinned.contains(&pin_key(&r.machine, &r.id))
    }

    pub fn set_pins_of(&mut self, refs: &[SessionRef], on: bool, cx: &mut Context<Self>) {
        let keys: Vec<String> = refs.iter().map(|r| pin_key(&r.machine, &r.id)).collect();
        self.set_pin_keys(keys, on, cx);
    }

    pub fn move_pin_of(&mut self, r: &SessionRef, before: &SessionRef, cx: &mut Context<Self>) -> bool {
        let (a, b) = (pin_key(&r.machine, &r.id), pin_key(&before.machine, &before.id));
        let moved = move_pin(&mut self.pin_order, &a, &b);
        if moved {
            self.save_pins(cx);
        }
        moved
    }

    pub fn toggle_pin_auto(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let key = self.pin_key_of(id);
        self.toggle_pin_key(key, cx)
    }

    pub fn set_pins(&mut self, ids: &[String], on: bool, cx: &mut Context<Self>) {
        let keys: Vec<String> = ids.iter().map(|id| self.pin_key_of(id)).collect();
        self.set_pin_keys(keys, on, cx);
    }

    fn set_pin_keys(&mut self, keys: Vec<String>, on: bool, cx: &mut Context<Self>) {
        for key in keys {
            if on && self.pinned.insert(key.clone()) {
                self.pin_order.push(key);
            } else if !on && self.pinned.remove(&key) {
                self.pin_order.retain(|p| *p != key);
            }
        }
        self.save_pins(cx);
    }

    pub fn move_pin(&mut self, id: &str, before: &str, cx: &mut Context<Self>) -> bool {
        let (a, b) = (self.pin_key_of(id), self.pin_key_of(before));
        let moved = move_pin(&mut self.pin_order, &a, &b);
        if moved {
            self.save_pins(cx);
        }
        moved
    }

    pub fn rename(&mut self, id: &str, raw: &str, cx: &mut Context<Self>) -> bool {
        if self.state.terminal(id).is_none() {
            return false;
        }
        let alias = clean_alias(raw);
        let sent = self.commands.as_ref().is_some_and(|c| c.send(CoreCommand::Alias { id: id.to_owned(), alias: alias.clone() }));
        if !sent {
            return false;
        }
        let mut patch = serde_json::Map::new();
        patch.insert("id".into(), id.into());
        patch.insert("alias".into(), alias.map_or(serde_json::Value::Null, Into::into));
        self.state.apply(Event::TerminalPatch(patch));
        self.after_local_change(cx);
        true
    }

    pub fn dismiss(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if !self.state.terminal(id).is_some_and(|t| t.ended_at.is_some()) {
            return false;
        }
        self.state.apply(Event::TerminalRemoved(id.to_owned()));
        self.after_local_change(cx);
        self.commands.as_ref().is_some_and(|c| c.send(CoreCommand::Dismiss { id: id.to_owned() }))
    }

    pub fn set_local_notes(&mut self, notes: std::collections::BTreeMap<String, String>, cx: &mut Context<Self>) {
        self.local_notes = notes;
        self.after_local_change(cx);
    }

    pub fn note_of(&self, id: &str) -> Option<&str> {
        let core = self.state.terminal(id).and_then(|t| t.note.as_deref());
        core.or_else(|| self.local_notes.get(id).map(String::as_str)).filter(|n| !n.is_empty())
    }

    pub fn set_note(&mut self, id: &str, raw: &str, cx: &mut Context<Self>) -> bool {
        let note = clean_note(raw);
        let via_core = self.state.terminal(id).is_some() && self.commands.is_some();
        if via_core {
            let mut patch = serde_json::Map::new();
            patch.insert("id".into(), id.into());
            patch.insert("note".into(), note.clone().map_or(serde_json::Value::Null, Into::into));
            self.state.apply(Event::TerminalPatch(patch));
            if let Some(c) = &self.commands {
                c.send(CoreCommand::Note { id: id.to_owned(), note: note.clone() });
            }
        }
        set_local_note(&mut self.local_notes, id, if via_core { None } else { note });
        let notes = self.local_notes.clone();
        super::prefs_store::update(cx, |p| p.notes = notes);
        self.after_local_change(cx);
        via_core
    }

    pub fn snoozed_until(&self, id: &str) -> Option<i64> {
        let t = self.state.terminal(id)?;
        self.snoozes.until(t, &self.state.snoozes, now_ms())
    }

    pub fn is_snoozed(&self, id: &str) -> bool {
        self.snoozed_until(id).is_some()
    }

    pub fn stop_job(&self, id: &str) -> bool {
        if !self.state.jobs.iter().any(|j| j.id == id && j.state != core_vm::derive::recap::JobState::Done) {
            return false;
        }
        self.commands.as_ref().is_some_and(|c| c.send(CoreCommand::JobStop { id: id.to_owned() }))
    }

    pub fn snooze(&mut self, id: &str, minutes: Option<i64>, cx: &mut Context<Self>) -> bool {
        let Some(t) = self.state.terminal(id).cloned() else { return false };
        self.snoozes.set(&t, minutes, now_ms());
        if minutes.is_none() {
            self.state.snoozes.remove(id);
        }
        if let Some(c) = &self.commands {
            c.send(CoreCommand::Snooze { id: id.to_owned(), minutes });
        }
        self.after_local_change(cx);
        true
    }

    pub(super) fn apply_snoozes(&self, tree: &mut RailTree) {
        let now = now_ms();
        let mut freed = 0usize;
        for m in &mut tree.machines {
            let mut local_freed = 0usize;
            let state = if m.info.is_local() { Some(&self.state) } else { None };
            for s in m.projects.iter_mut().flat_map(|p| p.worktrees.iter_mut()).flat_map(|w| w.sessions.iter_mut()) {
                if s.note.is_none() {
                    s.note = self.local_notes.get(&s.id).cloned();
                }
                let Some(t) = state.and_then(|st| st.terminal(&s.id)) else { continue };
                s.snoozed = self.snoozes.until(t, &self.state.snoozes, now).is_some();
                if s.snoozed && s.status.needs_owner() {
                    local_freed += 1;
                }
            }
            m.waiting = m.waiting.saturating_sub(local_freed);
            freed += local_freed;
        }
        tree.waiting = tree.waiting.saturating_sub(freed);
    }
}
