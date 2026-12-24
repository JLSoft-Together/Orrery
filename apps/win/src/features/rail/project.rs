use super::dnd::Target;
use super::rows::{RailRow, RowKind};
use super::view::RailView;
use crate::ui::icons::Icon;
use crate::ui::kit;
use crate::ui::theme::theme;
use crate::vm::project_order::{cap_keep, key, visible};
use crate::vm::prefs_store;
use gpui::{AnyElement, Context, Pixels, SharedString, div, point, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraggedProject {
    pub machine: String,
    pub path: String,
}

pub fn move_onto(order: &[String], visible: &[String], from: &str, onto: &str) -> Option<Vec<String>> {
    if from == onto {
        return None;
    }
    let fi = visible.iter().position(|k| k == from)?;
    let ti = visible.iter().position(|k| k == onto)?;
    let mut next = visible.to_vec();
    let item = next.remove(fi);
    let at = next.iter().position(|k| k == onto)?;
    next.insert(if fi < ti { at + 1 } else { at }, item);
    next.extend(order.iter().filter(|k| !visible.contains(k)).cloned());
    Some(cap_keep(next, from))
}

impl RailView {
    pub(super) fn shift_project(&mut self, machine: &str, path: &str, by: isize, cx: &mut Context<Self>) {
        let (order, vis) = (self.vm.read(cx).project_order.clone(), visible(&self.tree, machine));
        if let Some(next) = crate::vm::project_order::shift(&order, &vis, &key(machine, path), by) {
            self.store_order(next, cx);
        }
    }

    fn store_order(&mut self, next: Vec<String>, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.project_order = next.clone());
        self.vm.update(cx, |m, cx| m.set_project_order(next, cx));
    }

    pub fn drop_project(&mut self, from: &DraggedProject, machine: &str, onto_path: &str, cx: &mut Context<Self>) -> bool {
        if from.machine != machine {
            return false;
        }
        let (order, vis) = {
            let vm = self.vm.read(cx);
            (vm.project_order.clone(), visible(&self.tree, machine))
        };
        let Some(next) = move_onto(&order, &vis, &key(machine, &from.path), &key(machine, onto_path)) else { return false };
        self.store_order(next, cx);
        true
    }

    pub(super) fn project_row(&self, ix: usize, row: &RailRow, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Project { name, machine, path, .. } = &row.kind else { return div().into_any_element() };
        let name = &crate::vm::share::name(cx, name);
        let vis = visible(&self.tree, machine);
        let me = vis.iter().position(|k| *k == key(machine, path)).unwrap_or(0);
        let focus = theme(cx).focus;
        let drag = DraggedProject { machine: machine.clone(), path: path.clone() };
        let (m_over, m_drop, p_drop) = (machine.clone(), machine.clone(), path.clone());
        let target = Target::Project { machine: machine.clone(), path: path.clone() };
        let el = self.project_shell(ix, row, name, cx).child(kit::truncate(SharedString::from(name.clone())));
        let el = self
            .row_menu_events(el, row, cx)
            .children(self.row_more(ix, row, cx))
            .child(self.hover_chevron(ix, row, cx))
            .on_drag(drag, kit::drag_ghost_at(SharedString::from(name.clone()), Icon::Folder))
            .drag_over::<DraggedProject>(move |s, d, _, _| {
                if d.machine != m_over {
                    return s;
                }
                let from = vis.iter().position(|k| *k == key(&d.machine, &d.path)).unwrap_or(me);
                if from == me { s } else { s.bg(focus.opacity(0.18)) }
            })
            .on_drop(cx.listener(move |this, d: &DraggedProject, _, cx| {
                this.drop_project(d, &m_drop, &p_drop, cx);
            }));
        self.drop_target(el, target, cx).into_any_element()
    }

    pub(super) fn open_menu_for_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.selected.clone() else { return false };
        let Some(ix) = super::keys::row_index(&self.rows, &id) else { return false };
        let y = super::keys::row_mid_y(self.list_geom(), self.geom.get(ix));
        self.open_menu(&id, point(self.width(), Pixels::from(y)), cx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn drop_takes_the_targets_place_in_both_directions() {
        let vis = v(&["l|a", "l|b", "l|c"]);
        assert_eq!(move_onto(&[], &vis, "l|a", "l|b"), Some(v(&["l|b", "l|a", "l|c"])));
        assert_eq!(move_onto(&[], &vis, "l|a", "l|c"), Some(v(&["l|b", "l|c", "l|a"])));
        assert_eq!(move_onto(&[], &vis, "l|c", "l|a"), Some(v(&["l|c", "l|a", "l|b"])));
        assert_eq!(move_onto(&[], &vis, "l|b", "l|b"), None);
        assert_eq!(move_onto(&[], &vis, "l|z", "l|b"), None);
        assert_eq!(move_onto(&v(&["p|x"]), &vis, "l|c", "l|b"), Some(v(&["l|a", "l|c", "l|b", "p|x"])));
    }

    #[test]
    fn order_is_capped_at_200_keys() {
        let vis: Vec<String> = (0..260).map(|i| format!("l|{i}")).collect();
        let next = move_onto(&[], &vis, "l|0", "l|1").expect("moved");
        assert_eq!(next.len(), crate::vm::project_order::ORDER_MAX);
        assert!(next.contains(&"l|0".to_owned()));
    }

    #[test]
    fn cap_drops_other_machines_tail_before_the_moved_project() {
        let vis: Vec<String> = (0..199).map(|i| format!("l|{i}")).collect();
        let others: Vec<String> = (0..5).map(|i| format!("p|{i}")).collect();
        let next = move_onto(&others, &vis, "l|198", "l|0").expect("moved");
        assert_eq!(next.len(), crate::vm::project_order::ORDER_MAX);
        assert_eq!(next[0], "l|198");
        assert!(next.contains(&"p|0".to_owned()) && !next.contains(&"p|4".to_owned()));
    }
}
