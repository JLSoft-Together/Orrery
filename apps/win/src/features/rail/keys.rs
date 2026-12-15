use super::rows::{RailRow, RowKind, range_ids, session_ids};
use super::view::RailView;
use crate::ui::tokens::Size;
use gpui::{Context, KeyDownEvent, Pixels, ScrollStrategy, Window, point};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavKey {
    Move(isize),
    Extend(isize),
    Peek,
    Open,
    MoveProject(isize),
}

pub fn nav_key(ev: &KeyDownEvent) -> Option<NavKey> {
    let m = &ev.keystroke.modifiers;
    let delta = match ev.keystroke.key.as_str() {
        "up" => -1,
        "down" => 1,
        "i" if !m.modified() => return Some(NavKey::Peek),
        "enter" if !m.modified() => return Some(NavKey::Open),
        _ => return None,
    };
    if m.control || m.platform {
        return None;
    }
    Some(if m.alt {
        NavKey::MoveProject(delta)
    } else if m.shift {
        NavKey::Extend(delta)
    } else {
        NavKey::Move(delta)
    })
}

pub fn step_session(rows: &[RailRow], from: Option<&str>, delta: isize) -> Option<String> {
    let ids = session_ids(rows);
    if ids.is_empty() {
        return None;
    }
    let next = match from.and_then(|f| ids.iter().position(|x| *x == f)) {
        Some(i) => (i as isize + delta).clamp(0, ids.len() as isize - 1) as usize,
        None if delta < 0 => ids.len() - 1,
        None => 0,
    };
    Some(ids[next].to_owned())
}

pub fn row_index(rows: &[RailRow], id: &str) -> Option<usize> {
    rows.iter().position(|r| matches!(&r.kind, RowKind::Session { id: s, .. } if s == id))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListGeom {
    pub top: f32,
    pub height: f32,
    pub row: f32,
    pub offset: f32,
}

pub fn row_mid_y(g: ListGeom, ix: usize) -> f32 {
    let row = if g.row > 0.0 { g.row } else { f32::from(Size::ROW) };
    let y = g.top + ix as f32 * row + g.offset;
    let max = if g.height > row { g.top + g.height - row } else { y.max(g.top) };
    y.clamp(g.top, max.max(g.top)) + row / 2.0
}

impl RailView {
    pub(super) fn list_geom(&self) -> ListGeom {
        let st = self.scroll.0.borrow();
        let b = st.base_handle.bounds();
        let n = self.rows.len().max(1) as f32;
        let (height, row) = st.last_item_size.map(|s| (f32::from(s.item.height), f32::from(s.contents.height) / n)).unwrap_or((0.0, 0.0));
        ListGeom { top: f32::from(b.origin.y), height, row, offset: f32::from(st.base_handle.offset().y) }
    }

    fn reveal_selected(&self) {
        if let Some(ix) = self.selected.as_deref().and_then(|id| row_index(&self.rows, id)) {
            self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
        }
    }

    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    pub fn focus_rail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_none() {
            self.selected = step_session(&self.rows, None, 1);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn nav(&mut self, key: NavKey, cx: &mut Context<Self>) -> bool {
        match key {
            NavKey::Move(d) => {
                let Some(next) = step_session(&self.rows, self.selected.as_deref(), d) else { return false };
                self.multi.clear();
                self.anchor = Some(next.clone());
                self.peek = None;
                self.selected = Some(next);
            }
            NavKey::Extend(d) => {
                let Some(next) = step_session(&self.rows, self.selected.as_deref(), d) else { return false };
                let from = self.anchor.clone().or_else(|| self.selected.clone()).unwrap_or_else(|| next.clone());
                self.anchor = Some(from.clone());
                self.multi = range_ids(&self.rows, &from, &next);
                self.selected = Some(next);
            }
            NavKey::Peek => {
                let Some(id) = self.selected.clone() else { return false };
                if self.peek.as_ref().is_some_and(|p| p.id == id) {
                    self.peek = None;
                } else {
                    let ix = row_index(&self.rows, &id).unwrap_or(0);
                    self.mouse = point(self.width(), Pixels::from(row_mid_y(self.list_geom(), ix)));
                    self.show_peek(&id, cx);
                }
            }
            NavKey::Open => {
                let Some(id) = self.selected.clone() else { return false };
                self.open(id, cx);
            }
            NavKey::MoveProject(d) => {
                let Some(id) = self.selected.clone() else { return false };
                return self.vm.update(cx, |m, cx| m.move_project_of(&id, d, cx));
            }
        }
        self.reveal_selected();
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::fixture::snapshot;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build;
    use std::collections::HashSet;

    #[test]
    fn arrows_walk_sessions_and_clamp_at_the_ends() {
        let now: jiff::Timestamp = "2026-12-15T10:00:00Z".parse().expect("ts");
        let tree = build(&MonitorState::from_snapshot(snapshot(now)), now);
        let rows = super::super::rows::flatten(&tree, &HashSet::new());
        let ids = session_ids(&rows);
        assert_eq!(step_session(&rows, None, 1).as_deref(), Some(ids[0]));
        assert_eq!(step_session(&rows, None, -1).as_deref(), ids.last().copied());
        assert_eq!(step_session(&rows, Some(ids[0]), -1).as_deref(), Some(ids[0]));
        assert_eq!(step_session(&rows, Some(ids[0]), 1).as_deref(), Some(ids[1]));
        assert!(row_index(&rows, ids[1]).is_some_and(|i| i > 0));
        assert!(step_session(&[], None, 1).is_none());
    }

    #[test]
    fn peek_anchor_follows_scroll_and_stays_inside_the_list() {
        let g = ListGeom { top: 100.0, height: 320.0, row: 32.0, offset: 0.0 };
        assert_eq!(row_mid_y(g, 0), 116.0);
        assert_eq!(row_mid_y(g, 3), 212.0);
        assert_eq!(row_mid_y(ListGeom { offset: -64.0, ..g }, 3), 148.0);
        assert_eq!(row_mid_y(ListGeom { offset: -640.0, ..g }, 3), 116.0);
        assert_eq!(row_mid_y(g, 40), 404.0);
        let unlaid = ListGeom { top: 0.0, height: 0.0, row: 0.0, offset: 0.0 };
        assert_eq!(row_mid_y(unlaid, 2), f32::from(Size::ROW) * 2.5);
    }
}
