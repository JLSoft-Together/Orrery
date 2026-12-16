use super::rows::{RailRow, RowKind, machine_key};
use super::view::{RailEvent, RailView};
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::fold::{fold, matches};
use crate::vm::machines::MachineReach;
use crate::vm::tree::RailTree;
use gpui::{Context, Entity, Window};
use std::collections::HashSet;
use std::time::Duration;

pub const FILTER_DEBOUNCE: Duration = Duration::from_millis(80);

pub fn filter_text(rows: Vec<RailRow>, query: &str) -> Vec<RailRow> {
    let q = fold(query.trim());
    if q.is_empty() {
        return rows;
    }
    let mut out = Vec::new();
    let mut stack: Vec<(RailRow, String, bool)> = Vec::new();
    let mut keep_agents = false;
    for r in rows {
        match &r.kind {
            RowKind::Session { title, .. } => {
                while stack.last().is_some_and(|(h, _, _)| h.depth >= r.depth) {
                    stack.pop();
                }
                let mut hay: String = stack.iter().map(|(_, n, _)| n.as_str()).collect::<Vec<_>>().join(" ");
                hay.push(' ');
                hay.push_str(&fold(title));
                keep_agents = matches(&q, &hay);
                if keep_agents {
                    for (h, _, emitted) in stack.iter_mut() {
                        if !*emitted {
                            out.push(h.clone());
                            *emitted = true;
                        }
                    }
                    out.push(r);
                }
            }
            RowKind::Agent { .. } => {
                if keep_agents {
                    out.push(r);
                }
            }
            kind => {
                while stack.last().is_some_and(|(h, _, _)| h.depth >= r.depth) {
                    stack.pop();
                }
                let name = match kind {
                    RowKind::Project { name, .. } => name.clone(),
                    RowKind::Worktree { branch, .. } => branch.clone().unwrap_or_default(),
                    RowKind::Machine { name, .. } => name.clone().unwrap_or_default(),
                    _ => String::new(),
                };
                keep_agents = false;
                stack.push((r, fold(&name), false));
            }
        }
    }
    out
}

pub fn expanded_for_filter(tree: &RailTree) -> HashSet<String> {
    tree.machines.iter().filter(|m| m.info.reach == MachineReach::Offline).map(|m| machine_key(&m.info.id)).collect()
}

impl RailView {
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn filter_input(&self) -> &Entity<TextInput> {
        &self.filter
    }

    pub fn is_filtering(&self) -> bool {
        !self.query.trim().is_empty() && self.mode != crate::vm::prefs::RailMode::Icons
    }

    pub(super) fn on_filter_event(&mut self, ev: &InputEvent, cx: &mut Context<Self>) {
        let InputEvent::Changed(text) = ev;
        let text = text.clone();
        let seq = self.filter_gen.bump();
        crate::ui::kit::delayed(cx, FILTER_DEBOUNCE, move |r, cx| {
            if r.filter_gen.is_latest(seq) {
                r.set_query(&text, cx);
            }
        });
    }

    pub fn set_query(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.query != text {
            self.query = text.to_owned();
            self.rebuild_rows();
            cx.notify();
        }
    }

    pub fn clear_query(&mut self, cx: &mut Context<Self>) {
        self.filter_gen.bump();
        self.filter.update(cx, |i, cx| i.clear(cx));
        self.set_query("", cx);
    }

    pub fn focus_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use gpui::Focusable;
        let h = self.filter.focus_handle(cx);
        window.focus(&h, cx);
        cx.notify();
    }

    pub(super) fn filter_focused(&self, window: &Window, cx: &gpui::App) -> bool {
        use gpui::Focusable;
        self.filter.focus_handle(cx).is_focused(window)
    }

    pub(super) fn open_palette_for_filter(&mut self, cx: &mut Context<Self>) {
        cx.emit(RailEvent::OpenPalette);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::rail::rows::{flatten, session_ids};
    use crate::vm::fixture;
    use crate::vm::fixture_peers;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build_all;

    fn rows() -> Vec<RailRow> {
        let now = jiff::Timestamp::now();
        let tree = build_all(&MonitorState::from_snapshot(fixture::snapshot(now)), &fixture_peers::peers(now), now);
        flatten(&tree, &expanded_for_filter(&tree))
    }

    #[test]
    fn empty_query_keeps_everything() {
        let all = rows();
        assert_eq!(filter_text(all.clone(), "  ").len(), all.len());
    }

    #[test]
    fn matches_title_or_project_and_keeps_ancestors() {
        let all = rows();
        let ids = session_ids(&all);
        let title = all
            .iter()
            .find_map(|r| match &r.kind {
                RowKind::Session { id, title, .. } if *id == ids[0] => Some(title.clone()),
                _ => None,
            })
            .expect("title");
        let hit = filter_text(all.clone(), &title.to_uppercase());
        assert!(session_ids(&hit).contains(&ids[0]));
        assert!(hit.iter().any(|r| matches!(r.kind, RowKind::Project { .. })), "ancestor project kept");
        assert!(hit.iter().any(|r| matches!(r.kind, RowKind::Machine { .. })), "ancestor machine kept");
        let by_project = filter_text(all.clone(), "orrery");
        assert!(session_ids(&by_project).len() > 1);
        assert!(filter_text(all, "zzzz-no-such").is_empty());
    }

    #[test]
    fn folds_vietnamese_marks_and_requires_every_token() {
        let mut all = rows();
        for r in all.iter_mut() {
            if let RowKind::Session { title, .. } = &mut r.kind {
                *title = "Sửa lỗi Quỹ đạo".into();
                break;
            }
        }
        assert_eq!(session_ids(&filter_text(all.clone(), "sua quy dao")).len(), 1);
        assert!(session_ids(&filter_text(all.clone(), "sua orbit")).is_empty());
    }

    #[test]
    fn five_hundred_sessions_filter_in_one_pass() {
        let mut all = rows();
        let proto = all.iter().find(|r| matches!(r.kind, RowKind::Session { .. })).cloned().expect("session");
        for i in 0..500 {
            let mut r = proto.clone();
            r.key = format!("s:bulk{i}");
            if let RowKind::Session { id, title, .. } = &mut r.kind {
                *id = format!("bulk{i}");
                *title = format!("bulk session {i}");
            }
            all.push(r);
        }
        let started = std::time::Instant::now();
        let hit = filter_text(all, "bulk session 49");
        assert_eq!(session_ids(&hit).iter().filter(|i| i.starts_with("bulk")).count(), 15);
        assert!(started.elapsed() < Duration::from_millis(200));
    }
}
