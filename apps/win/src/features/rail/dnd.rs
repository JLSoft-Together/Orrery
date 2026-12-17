use super::rows::{RailRow, RowKind};
use super::shape::{RegroupOp, WHY_MAX, WHY_PROJECT, WHY_REMOTE};
use super::view::{RailEvent, RailView};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, DraggedSession};
use crate::ui::theme::theme;
use crate::vm::machines::SessionRef;
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, Div, DragMoveEvent, Entity, Hsla, IntoElement, Stateful, StyleRefinement, Window, prelude::*};
use std::collections::HashMap;
use std::rc::Rc;

pub const HINT_MERGE: &str = "rail.drop.merge";
pub const HINT_DETACH: &str = "rail.drop.detach";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowInfo {
    pub machine: String,
    pub path: String,
    pub local: bool,
    pub pinned: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Session(String),
    Project { machine: String, path: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Aim {
    Reorder,
    Merge,
    Detach,
    Blocked(&'static str),
    Idle,
}

pub fn row_infos(rows: &[RailRow]) -> HashMap<String, RowInfo> {
    let mut out: HashMap<String, RowInfo> = HashMap::new();
    let mut cur: Option<(String, String, bool)> = None;
    for r in rows {
        match &r.kind {
            RowKind::Machine { .. } => cur = None,
            RowKind::Project { machine, path, local, .. } => cur = Some((machine.clone(), path.clone(), *local)),
            RowKind::Session { id, pinned, .. } => {
                let Some((machine, path, local)) = &cur else { continue };
                out.entry(id.clone()).or_insert_with(|| RowInfo { machine: machine.clone(), path: path.clone(), local: *local, pinned: *pinned });
            }
            _ => {}
        }
    }
    out
}

pub fn project_above(rows: &[RailRow], ix: usize) -> Option<(String, String)> {
    rows.get(..=ix)?.iter().rev().find_map(|r| match &r.kind {
        RowKind::Project { machine, path, .. } => Some((machine.clone(), path.clone())),
        _ => None,
    })
}

pub fn ref_at(rows: &[RailRow], ix: usize) -> Option<SessionRef> {
    let RowKind::Session { id, .. } = &rows.get(ix)?.kind else { return None };
    let machine = rows.get(..=ix)?.iter().rev().find_map(|r| match &r.kind {
        RowKind::Machine { id, .. } => Some(id.clone()),
        _ => None,
    })?;
    Some(SessionRef::new(&machine, id))
}

pub fn vm_dup(vm: &VmModel, id: &str) -> bool {
    vm.state.terminal(id).is_some() && vm.peers.iter().any(|p| p.state.terminal(id).is_some())
}

pub fn aim(map: &HashMap<String, RowInfo>, src: &str, target: &Target, can_split: bool, dup: &dyn Fn(&str) -> bool) -> Aim {
    let Some(from) = map.get(src) else { return Aim::Idle };
    if dup(src) {
        return Aim::Blocked(WHY_REMOTE);
    }
    match target {
        Target::Session(onto) => {
            if onto == src {
                return Aim::Idle;
            }
            let Some(to) = map.get(onto) else { return Aim::Idle };
            if dup(onto) {
                Aim::Blocked(WHY_REMOTE)
            } else if from.pinned && to.pinned {
                Aim::Reorder
            } else if !from.local || !to.local {
                Aim::Blocked(WHY_REMOTE)
            } else if to.machine != from.machine || to.path != from.path {
                Aim::Blocked(WHY_PROJECT)
            } else {
                Aim::Merge
            }
        }
        Target::Project { machine, path } => {
            if !from.local {
                Aim::Blocked(WHY_REMOTE)
            } else if *machine != from.machine || *path != from.path {
                Aim::Blocked(WHY_PROJECT)
            } else if !can_split {
                Aim::Blocked(WHY_MAX)
            } else {
                Aim::Detach
            }
        }
    }
}

pub fn hint_key(a: &Aim) -> Option<&'static str> {
    match a {
        Aim::Merge => Some(HINT_MERGE),
        Aim::Detach => Some(HINT_DETACH),
        Aim::Blocked(why) => Some(*why),
        Aim::Reorder | Aim::Idle => None,
    }
}

pub struct DropCtx {
    pub proj: Rc<HashMap<String, RowInfo>>,
    pub vm: Entity<VmModel>,
    pub can_split: bool,
}

pub fn drop_style(ctx: DropCtx, target: Target, focus: Hsla, danger: Hsla) -> impl Fn(StyleRefinement, &DraggedSession, &mut Window, &mut App) -> StyleRefinement + 'static {
    move |s, d, _, cx| match aim(&ctx.proj, &d.0, &target, ctx.can_split, &|id| vm_dup(ctx.vm.read(cx), id)) {
        Aim::Reorder => s.border_t_2().border_color(focus),
        Aim::Merge => s.bg(focus.opacity(0.18)),
        Aim::Detach => s.bg(focus.opacity(0.1)),
        Aim::Blocked(_) => s.bg(danger.opacity(0.16)),
        Aim::Idle => s,
    }
}

impl RailView {
    pub(super) fn drop_target(&self, el: Stateful<Div>, target: Target, cx: &mut Context<Self>) -> Stateful<Div> {
        let th = theme(cx);
        let (focus, danger) = (th.focus, Status::Error.color(th));
        let (hint_target, drop_target) = (target.clone(), target.clone());
        let ctx = DropCtx { proj: self.proj.clone(), vm: self.vm.clone(), can_split: self.shape.can_split_more() };
        el.drag_over::<DraggedSession>(drop_style(ctx, target, focus, danger))
            .on_drag_move(cx.listener(move |this, ev: &DragMoveEvent<DraggedSession>, _, cx| {
                let src = ev.drag(cx).0.clone();
                this.track_drag(&src, &hint_target, ev.bounds.contains(&ev.event.position), cx);
            }))
            .on_drop(cx.listener(move |this, d: &DraggedSession, _, cx| this.drop_on(&d.0, &drop_target, cx)))
    }

    fn verdict(&self, src: &str, target: &Target, cx: &App) -> Aim {
        let vm = self.vm.read(cx);
        aim(&self.proj, src, target, self.shape.can_split_more(), &|id| vm_dup(vm, id))
    }

    pub(super) fn track_drag(&mut self, src: &str, target: &Target, inside: bool, cx: &mut Context<Self>) {
        let (owner, hint) = if inside {
            (Some(target.clone()), hint_key(&self.verdict(src, target, cx)))
        } else if self.hint_owner.as_ref() == Some(target) {
            (None, None)
        } else {
            return;
        };
        if self.hint_owner != owner || self.drag_hint != hint {
            self.hint_owner = owner;
            self.drag_hint = hint;
            cx.notify();
        }
    }

    pub fn drop_on(&mut self, src: &str, target: &Target, cx: &mut Context<Self>) {
        let verdict = self.verdict(src, target, cx);
        self.drag_hint = None;
        self.hint_owner = None;
        match (verdict, target) {
            (Aim::Reorder, Target::Session(onto)) => self.drop_pin(src, onto, cx),
            (Aim::Merge, Target::Session(onto)) => cx.emit(RailEvent::Regroup(RegroupOp::MergeInto { id: src.to_owned(), onto: onto.clone() })),
            (Aim::Detach, _) => cx.emit(RailEvent::Regroup(RegroupOp::Isolate(src.to_owned()))),
            _ => {}
        }
        cx.notify();
    }

    pub(super) fn drag_hint_layer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !cx.has_active_drag() {
            self.drag_hint = None;
            self.hint_owner = None;
            return None;
        }
        let key = self.drag_hint?;
        let label = t(cx, key);
        let blocked = key != HINT_MERGE && key != HINT_DETACH;
        Some(if blocked {
            kit::banner(Icon::Error, Status::Error, cx).child(kit::truncate(label)).into_any_element()
        } else {
            kit::caption(label, cx).px(crate::ui::tokens::Space::MD).into_any_element()
        })
    }

    pub fn drag_hint(&self) -> Option<&'static str> {
        self.drag_hint
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::machines::MachineReach;
    use crate::vm::tree::Provider;

    fn project(machine: &str, path: &str, local: bool) -> RailRow {
        RailRow {
            key: format!("p:{machine}:{path}"),
            depth: 1,
            foldable: true,
            open: true,
            kind: RowKind::Project { name: path.to_owned(), machine: machine.to_owned(), path: path.to_owned(), local },
        }
    }

    fn machine(id: &str) -> RailRow {
        RailRow {
            key: format!("m:{id}"),
            depth: 0,
            foldable: true,
            open: true,
            kind: RowKind::Machine { id: id.into(), name: None, count: 1, role: None, reach: MachineReach::Online },
        }
    }

    fn session(id: &str, pinned: bool) -> RailRow {
        RailRow {
            key: format!("s:{id}"),
            depth: 3,
            foldable: false,
            open: false,
            kind: RowKind::Session {
                id: id.to_owned(),
                title: id.to_owned(),
                status: Status::Idle,
                provider: Provider::Claude,
                model: None,
                age: None,
                pinned,
                snoozed: false,
                note: false,
            },
        }
    }

    fn rows() -> Vec<RailRow> {
        vec![
            project("local", "/a", true),
            session("a1", false),
            session("a2", false),
            session("a3", true),
            session("a4", true),
            project("local", "/b", true),
            session("b1", false),
            session("b2", true),
            project("peer", "/c", false),
            session("c1", false),
            session("c2", true),
        ]
    }

    fn go(m: &HashMap<String, RowInfo>, src: &str, t: &Target) -> Aim {
        aim(m, src, t, true, &|_| false)
    }

    fn on(s: &str) -> Target {
        Target::Session(s.to_owned())
    }

    #[test]
    fn infos_tie_each_session_to_its_project_and_machine() {
        let m = row_infos(&rows());
        assert_eq!(m.len(), 8);
        assert_eq!(m["a1"], RowInfo { machine: "local".into(), path: "/a".into(), local: true, pinned: false });
        assert_eq!(m["b1"].path, "/b");
        assert!(!m["c1"].local);
        assert!(m["a3"].pinned);
        let dup = vec![project("local", "/a", true), session("x", false), project("peer", "/a", false), session("x", false)];
        assert!(row_infos(&dup)["x"].local);
        let lone = vec![session("orphan", false)];
        assert!(row_infos(&lone).is_empty());
    }

    #[test]
    fn same_project_merges_other_projects_and_peers_are_blocked() {
        let m = row_infos(&rows());
        assert_eq!(go(&m, "a1", &on("a2")), Aim::Merge);
        assert_eq!(go(&m, "a1", &on("a1")), Aim::Idle);
        assert_eq!(go(&m, "a1", &on("b1")), Aim::Blocked(WHY_PROJECT));
        assert_eq!(go(&m, "a1", &on("c1")), Aim::Blocked(WHY_REMOTE));
        assert_eq!(go(&m, "c1", &on("a1")), Aim::Blocked(WHY_REMOTE));
        assert_eq!(go(&m, "a1", &on("ghost")), Aim::Idle);
        assert_eq!(go(&m, "ghost", &on("a1")), Aim::Idle);
    }

    #[test]
    fn pinned_onto_pinned_always_reorders_even_across_projects_and_machines() {
        let m = row_infos(&rows());
        assert_eq!(go(&m, "a3", &on("a4")), Aim::Reorder);
        assert_eq!(go(&m, "a3", &on("b2")), Aim::Reorder);
        assert_eq!(go(&m, "c2", &on("a3")), Aim::Reorder);
        assert_eq!(go(&m, "a3", &on("c2")), Aim::Reorder);
    }

    #[test]
    fn unpinned_onto_pinned_merges_as_rail_020_asks() {
        let m = row_infos(&rows());
        assert_eq!(go(&m, "a1", &on("a3")), Aim::Merge);
        assert_eq!(go(&m, "a3", &on("a1")), Aim::Merge);
        assert_eq!(go(&m, "c1", &on("a3")), Aim::Blocked(WHY_REMOTE));
        assert_eq!(go(&m, "a1", &on("b2")), Aim::Blocked(WHY_PROJECT));
    }

    #[test]
    fn an_id_shared_by_two_machines_is_blocked_whatever_the_rows_show() {
        let m = row_infos(&rows());
        let dup = |id: &str| id == "a1" || id == "b2";
        assert_eq!(aim(&m, "a1", &on("a2"), true, &dup), Aim::Blocked(WHY_REMOTE));
        assert_eq!(aim(&m, "a2", &on("a1"), true, &dup), Aim::Blocked(WHY_REMOTE));
        assert_eq!(aim(&m, "a3", &on("b2"), true, &dup), Aim::Blocked(WHY_REMOTE));
        assert_eq!(aim(&m, "a2", &on("a3"), true, &dup), Aim::Merge);
    }

    #[test]
    fn project_headers_detach_inside_the_project_and_block_elsewhere() {
        let m = row_infos(&rows());
        let head = |p: &str| Target::Project { machine: "local".into(), path: p.to_owned() };
        assert_eq!(go(&m, "a1", &head("/a")), Aim::Detach);
        assert_eq!(go(&m, "a1", &head("/b")), Aim::Blocked(WHY_PROJECT));
        assert_eq!(go(&m, "a1", &Target::Project { machine: "peer".into(), path: "/a".into() }), Aim::Blocked(WHY_PROJECT));
        assert_eq!(go(&m, "c1", &head("/a")), Aim::Blocked(WHY_REMOTE));
    }

    #[test]
    fn a_full_layout_blocks_isolating_with_a_reason() {
        let m = row_infos(&rows());
        let head = Target::Project { machine: "local".into(), path: "/a".into() };
        assert_eq!(aim(&m, "a1", &head, false, &|_| false), Aim::Blocked(WHY_MAX));
        assert_eq!(aim(&m, "a1", &head, true, &|_| false), Aim::Detach);
    }

    #[test]
    fn session_refs_carry_the_machine_of_their_own_row() {
        let r = vec![machine("local"), project("local", "/a", true), session("x", false), machine("peer"), project("peer", "/a", false), session("x", false)];
        assert_eq!(ref_at(&r, 2), Some(SessionRef::new("local", "x")));
        assert_eq!(ref_at(&r, 5), Some(SessionRef::new("peer", "x")));
        assert_eq!(ref_at(&r, 1), None);
        assert_eq!(ref_at(&r, 99), None);
    }

    #[test]
    fn hints_name_the_outcome_and_the_reason() {
        assert_eq!(hint_key(&Aim::Merge), Some(HINT_MERGE));
        assert_eq!(hint_key(&Aim::Detach), Some(HINT_DETACH));
        assert_eq!(hint_key(&Aim::Blocked(WHY_PROJECT)), Some(WHY_PROJECT));
        assert_eq!(hint_key(&Aim::Reorder), None);
        assert_eq!(hint_key(&Aim::Idle), None);
    }

    #[test]
    fn worktree_rows_find_their_project_header() {
        let mut r = rows();
        r.insert(2, RailRow { key: "w".into(), depth: 2, foldable: true, open: true, kind: RowKind::Worktree { branch: None, count: 1, status: Status::Idle } });
        assert_eq!(project_above(&r, 2), Some(("local".to_owned(), "/a".to_owned())));
        assert_eq!(project_above(&r, 0), Some(("local".to_owned(), "/a".to_owned())));
        assert_eq!(project_above(&r, 99), None);
        assert_eq!(project_above(&[], 0), None);
        assert_eq!(project_above(&[machine("local")], 0), None);
    }
}
