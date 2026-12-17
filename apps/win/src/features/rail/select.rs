use super::menu::BulkItem;
use super::rows::{RowKind, range_ids};
use super::shape::RegroupOp;
use super::view::{RailEvent, RailView};
use crate::vm::machines::{LOCAL_ID, SessionRef};
use gpui::{Context, Modifiers};

impl RailView {
    pub fn ref_of(&self, id: &str) -> SessionRef {
        let mut machine = LOCAL_ID.to_owned();
        for r in self.rows.iter() {
            match &r.kind {
                RowKind::Machine { id: m, .. } => machine = m.clone(),
                RowKind::Session { id: sid, .. } if sid == id => return SessionRef::new(&machine, id),
                _ => {}
            }
        }
        SessionRef::new(LOCAL_ID, id)
    }

    pub fn multi(&self) -> &[String] {
        &self.multi
    }

    pub fn clear_multi(&mut self, cx: &mut Context<Self>) {
        if !self.multi.is_empty() {
            self.multi.clear();
            cx.notify();
        }
    }

    pub fn toggle_multi(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.multi.is_empty()
            && let Some(cur) = self.selected.clone().filter(|c| c != id)
        {
            self.multi.push(cur);
        }
        match self.multi.iter().position(|x| x == id) {
            Some(i) => {
                self.multi.remove(i);
            }
            None => self.multi.push(id.to_owned()),
        }
        self.anchor = Some(id.to_owned());
        cx.notify();
    }

    pub fn extend_multi(&mut self, id: &str, cx: &mut Context<Self>) {
        let from = self.anchor.clone().or_else(|| self.selected.clone()).unwrap_or_else(|| id.to_owned());
        self.multi = range_ids(&self.rows, &from, id);
        cx.notify();
    }

    pub(super) fn click_session(&mut self, id: String, mods: Modifiers, cx: &mut Context<Self>) {
        let secondary = if cfg!(target_os = "macos") { mods.platform } else { mods.control };
        if secondary {
            self.toggle_multi(&id, cx);
        } else if mods.shift {
            self.extend_multi(&id, cx);
        } else {
            self.multi.clear();
            self.anchor = Some(id.clone());
            self.open(id, cx);
        }
    }

    pub fn bulk(&mut self, item: BulkItem, cx: &mut Context<Self>) {
        self.menu = None;
        let ids = self.multi.clone();
        match item {
            BulkItem::Pin | BulkItem::Unpin => {
                let on = item == BulkItem::Pin;
                let refs: Vec<SessionRef> = ids.iter().map(|id| self.ref_of(id)).collect();
                self.vm.update(cx, |m, cx| m.set_pins_of(&refs, on, cx));
            }
            BulkItem::Close => {
                let closable: Vec<String> = ids.into_iter().filter(|id| self.facts(id, cx).is_some_and(|f| (f.open && !f.ended) || (f.ended && f.local))).collect();
                if !closable.is_empty() {
                    cx.emit(RailEvent::CloseMany(closable));
                }
            }
            BulkItem::Group | BulkItem::Ungroup => {
                let all_local = ids.iter().all(|id| self.facts(id, cx).is_some_and(|f| f.local));
                let gate = super::menu::bulk_gate(item, all_local, &ids, &self.shape);
                if gate.is_on() {
                    let op = if item == BulkItem::Group { RegroupOp::Merge(ids) } else { RegroupOp::Split(ids) };
                    cx.emit(RailEvent::Regroup(op));
                }
            }
            BulkItem::Clear => self.multi.clear(),
        }
        cx.notify();
    }

    pub(super) fn drop_pin(&mut self, from: &str, onto: &str, cx: &mut Context<Self>) {
        let (from, onto) = (self.ref_of(from), self.ref_of(onto));
        self.vm.update(cx, |m, cx| m.move_pin_of(&from, &onto, cx));
    }

    pub(super) fn prune_multi(&mut self) {
        let live: Vec<&str> = self.rows.iter().filter_map(|r| if let RowKind::Session { id, .. } = &r.kind { Some(id.as_str()) } else { None }).collect();
        self.multi.retain(|m| live.contains(&m.as_str()));
    }
}
