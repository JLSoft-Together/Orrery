use super::dnd::Target;
use super::rows::{RailRow, RowKind};
use super::view::{RailEvent, RailView};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::vm::project_order::{cap_keep, key, visible};
use crate::vm::prefs_store;
use gpui::{AnyElement, ClipboardItem, Context, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Stateful, Window, div, point, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraggedProject {
    pub machine: String,
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectItem {
    Open,
    MoveUp,
    MoveDown,
    Fold,
    Unfold,
    CopyPath,
    Reveal,
}

impl ProjectItem {
    pub fn key(self) -> &'static str {
        match self {
            ProjectItem::Open => "rail.project.open",
            ProjectItem::MoveUp => "rail.project.moveUp",
            ProjectItem::MoveDown => "rail.project.moveDown",
            ProjectItem::Fold => "rail.project.fold",
            ProjectItem::Unfold => "rail.project.unfold",
            ProjectItem::CopyPath => "rail.project.copyPath",
            ProjectItem::Reveal => "rail.project.reveal",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            ProjectItem::Open => Icon::Terminal,
            ProjectItem::MoveUp => Icon::ChevronUp,
            ProjectItem::MoveDown => Icon::ChevronDown,
            ProjectItem::Fold => Icon::ChevronRight,
            ProjectItem::Unfold => Icon::ChevronDown,
            ProjectItem::CopyPath => Icon::Copy,
            ProjectItem::Reveal => Icon::Folder,
        }
    }
}

pub fn project_items(local: bool, open: bool, can_up: bool, can_down: bool, has_path: bool, filtering: bool) -> Vec<ProjectItem> {
    let mut v = vec![ProjectItem::Open];
    if can_up {
        v.push(ProjectItem::MoveUp);
    }
    if can_down {
        v.push(ProjectItem::MoveDown);
    }
    if !filtering {
        v.push(if open { ProjectItem::Fold } else { ProjectItem::Unfold });
    }
    if has_path {
        v.push(ProjectItem::CopyPath);
        if local {
            v.push(ProjectItem::Reveal);
        }
    }
    v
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
    pub fn project_menu_row(&self) -> Option<&str> {
        self.pmenu.as_ref().map(|(k, _)| k.as_str())
    }

    pub fn open_project_menu(&mut self, row_key: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = None;
        self.peek = None;
        self.pmenu = Some((row_key.to_owned(), at));
        cx.notify();
    }

    fn project_at(&self, row_key: &str) -> Option<(usize, &RailRow)> {
        self.rows.iter().enumerate().find(|(_, r)| r.key == row_key && matches!(r.kind, RowKind::Project { .. }))
    }

    fn project_order_of(&self, machine: &str, path: &str) -> (usize, usize) {
        let vis = visible(&self.tree, machine);
        (vis.iter().position(|k| *k == key(machine, path)).unwrap_or(0), vis.len())
    }

    pub fn pick_project(&mut self, row_key: &str, item: ProjectItem, window: &mut Window, cx: &mut Context<Self>) {
        self.pmenu = None;
        window.focus(&self.focus, cx);
        let Some((ix, row)) = self.project_at(row_key) else { return };
        let RowKind::Project { machine, path, .. } = row.kind.clone() else { return };
        match item {
            ProjectItem::Open => cx.emit(RailEvent::OpenProject { machine, path }),
            ProjectItem::MoveUp | ProjectItem::MoveDown => {
                let d = if item == ProjectItem::MoveUp { -1 } else { 1 };
                let (order, vis) = {
                    let vm = self.vm.read(cx);
                    (vm.project_order.clone(), visible(&self.tree, &machine))
                };
                if let Some(next) = crate::vm::project_order::shift(&order, &vis, &key(&machine, &path), d) {
                    self.store_order(next, cx);
                }
            }
            ProjectItem::Fold | ProjectItem::Unfold => self.fold(ix, cx),
            ProjectItem::CopyPath => cx.write_to_clipboard(ClipboardItem::new_string(path)),
            ProjectItem::Reveal => {
                let p = std::path::Path::new(&path);
                if p.exists() {
                    cx.reveal_path(p);
                }
            }
        }
        cx.notify();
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

    pub(super) fn project_row(&self, ix: usize, row: &RailRow, base: Stateful<gpui::Div>, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Project { name, machine, path, .. } = &row.kind else { return base.into_any_element() };
        let (row_key, menu_key) = (row.key.clone(), row.key.clone());
        let vis = visible(&self.tree, machine);
        let me = vis.iter().position(|k| *k == key(machine, path)).unwrap_or(0);
        let focus = theme(cx).focus;
        let drag = DraggedProject { machine: machine.clone(), path: path.clone() };
        let (m_over, m_drop, p_drop) = (machine.clone(), machine.clone(), path.clone());
        let more = kit::icon_button(("proj-more", ix), Icon::More, cx)
            .opacity(0.0)
            .group_hover("proj-row", |s| s.opacity(1.0))
            .tooltip(kit::tip(t(cx, "rail.project.more")))
            .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                cx.stop_propagation();
                let at = ev.position();
                this.open_project_menu(&row_key, at, cx);
            }));
        let target = Target::Project { machine: machine.clone(), path: path.clone() };
        let el = base
            .group("proj-row")
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_project_menu(&menu_key, ev.position, cx)))
            .child(kit::icon(Icon::Folder, Tone::Tertiary, cx))
            .child(kit::truncate(SharedString::from(name.clone())))
            .child(more)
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

    pub(super) fn project_menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (row_key, at) = self.pmenu.clone()?;
        let (_, row) = self.project_at(&row_key)?;
        let RowKind::Project { name, machine, path, local } = &row.kind else { return None };
        let (pos, total) = self.project_order_of(machine, path);
        let items = project_items(*local, row.open, pos > 0, pos + 1 < total, !path.is_empty(), self.is_filtering());
        let mut col = div().flex().flex_col().child(kit::menu_section(SharedString::from(name.clone()), cx));
        for (i, item) in items.into_iter().enumerate() {
            let k = row_key.clone();
            col = col.child(
                kit::menu_item(("rail-pmenu", i), false, cx)
                    .child(kit::icon(item.icon(), Tone::Secondary, cx))
                    .child(kit::truncate(t(cx, item.key())))
                    .on_click(cx.listener(move |this, _, window, cx| this.pick_project(&k, item, window, cx))),
            );
        }
        Some(kit::context_menu(at, col, cx))
    }

    pub(super) fn open_menu_for_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.selected.clone() else { return false };
        let Some(ix) = super::keys::row_index(&self.rows, &id) else { return false };
        let y = super::keys::row_mid_y(self.list_geom(), ix);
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

    #[test]
    fn project_menu_offers_reveal_only_locally_and_hides_impossible_moves() {
        assert_eq!(project_items(true, true, false, true, true, false), [ProjectItem::Open, ProjectItem::MoveDown, ProjectItem::Fold, ProjectItem::CopyPath, ProjectItem::Reveal]);
        assert_eq!(project_items(false, false, true, false, true, false), [ProjectItem::Open, ProjectItem::MoveUp, ProjectItem::Unfold, ProjectItem::CopyPath]);
        assert_eq!(project_items(true, true, false, false, true, true), [ProjectItem::Open, ProjectItem::CopyPath, ProjectItem::Reveal]);
        assert_eq!(project_items(true, true, false, false, false, false), [ProjectItem::Open, ProjectItem::Fold]);
    }
}
