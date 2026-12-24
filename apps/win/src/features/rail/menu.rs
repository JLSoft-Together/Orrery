use super::shape::{Gate, RailShape, WHY_ENDED, WHY_MAX, WHY_NO_CHANGES, WHY_NO_TARGET, WHY_NOT_OPEN, WHY_NOT_YET, WHY_REMOTE};
use crate::ui::icons::Icon;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuFacts {
    pub local: bool,
    pub pinned: bool,
    pub ended: bool,
    pub open: bool,
    pub diff_files: u32,
    pub needs: bool,
    pub snoozed: bool,
    pub has_cwd: bool,
    pub external: bool,
    pub orbit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Open,
    OpenInOrrery,
    Rename,
    Note,
    Pin,
    Unpin,
    Snooze15,
    Snooze60,
    Unsnooze,
    ViewChanges,
    TurnReview,
    CopyCwd,
    Reveal,
    SplitRight,
    SplitDown,
    MoveTo(u8),
    MoveToNone,
    MoveOut,
    Compact,
    CtxSources,
    Fork,
    Telegram,
    ShowInOrbit,
    ClosePane,
    CloseOthers,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    pub item: MenuItem,
    pub gate: Gate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulkItem {
    Pin,
    Unpin,
    Group,
    Ungroup,
    Close,
    Clear,
}

impl MenuItem {
    pub fn key(self) -> &'static str {
        match self {
            MenuItem::Open => "rail.menu.open",
            MenuItem::OpenInOrrery => "adopt.open",
            MenuItem::Rename => "rail.menu.rename",
            MenuItem::Note => "rail.menu.note",
            MenuItem::Pin => "rail.menu.pin",
            MenuItem::Unpin => "rail.menu.unpin",
            MenuItem::Snooze15 => "rail.menu.snooze15",
            MenuItem::Snooze60 => "rail.menu.snooze60",
            MenuItem::Unsnooze => "rail.menu.unsnooze",
            MenuItem::ViewChanges => "rail.menu.viewChanges",
            MenuItem::TurnReview => "rail.menu.turnReview",
            MenuItem::CopyCwd => "rail.menu.copyCwd",
            MenuItem::Reveal => "rail.menu.reveal",
            MenuItem::SplitRight => "rail.menu.splitRight",
            MenuItem::SplitDown => "rail.menu.splitDown",
            MenuItem::MoveTo(_) => "rail.menu.moveTo",
            MenuItem::MoveToNone => "rail.menu.moveToNone",
            MenuItem::MoveOut => "rail.menu.moveOut",
            MenuItem::Compact => "rail.menu.compact",
            MenuItem::CtxSources => "rail.menu.context",
            MenuItem::Fork => "rail.menu.fork",
            MenuItem::Telegram => "rail.menu.telegram",
            MenuItem::ShowInOrbit => "rail.menu.orbit",
            MenuItem::ClosePane => "rail.menu.close",
            MenuItem::CloseOthers => "rail.menu.closeOthers",
            MenuItem::Remove => "rail.menu.remove",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            MenuItem::Open => Icon::Terminal,
            MenuItem::OpenInOrrery => Icon::Jump,
            MenuItem::Rename => Icon::Edit,
            MenuItem::Note => Icon::Comment,
            MenuItem::Pin | MenuItem::Unpin => Icon::Pin,
            MenuItem::Snooze15 | MenuItem::Snooze60 | MenuItem::Unsnooze => Icon::Snooze,
            MenuItem::ViewChanges | MenuItem::TurnReview => Icon::Diff,
            MenuItem::CopyCwd => Icon::Copy,
            MenuItem::Reveal => Icon::Folder,
            MenuItem::SplitRight | MenuItem::SplitDown | MenuItem::MoveOut => Icon::Split,
            MenuItem::MoveTo(_) | MenuItem::MoveToNone => Icon::ChevronRight,
            MenuItem::Compact | MenuItem::CtxSources | MenuItem::Fork | MenuItem::Telegram => Icon::Agent,
            MenuItem::ShowInOrbit => Icon::Orbit,
            MenuItem::ClosePane | MenuItem::CloseOthers => Icon::Close,
            MenuItem::Remove => Icon::Trash,
        }
    }

    pub fn danger(self) -> bool {
        matches!(self, MenuItem::ClosePane | MenuItem::CloseOthers | MenuItem::Remove)
    }
}

impl BulkItem {
    pub const ALL: [BulkItem; 6] = [BulkItem::Pin, BulkItem::Unpin, BulkItem::Group, BulkItem::Ungroup, BulkItem::Close, BulkItem::Clear];

    pub fn key(self) -> &'static str {
        match self {
            BulkItem::Pin => "rail.bulk.pin",
            BulkItem::Unpin => "rail.bulk.unpin",
            BulkItem::Group => "rail.bulk.group",
            BulkItem::Ungroup => "rail.bulk.ungroup",
            BulkItem::Close => "rail.bulk.close",
            BulkItem::Clear => "rail.bulk.clear",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            BulkItem::Pin | BulkItem::Unpin => Icon::Pin,
            BulkItem::Group | BulkItem::Ungroup => Icon::Split,
            BulkItem::Close => Icon::Close,
            BulkItem::Clear => Icon::Minus,
        }
    }
}

pub fn bulk_gate(item: BulkItem, all_local: bool, ids: &[String], shape: &RailShape) -> Gate {
    match item {
        BulkItem::Group => Gate::when(all_local, WHY_REMOTE).or(shape.group_gate(ids)),
        BulkItem::Ungroup => Gate::when(all_local, WHY_REMOTE).or(shape.ungroup_gate(ids)),
        _ => Gate::On,
    }
}

fn group_of(item: MenuItem) -> usize {
    match item {
        MenuItem::ViewChanges | MenuItem::TurnReview => 1,
        MenuItem::SplitRight | MenuItem::SplitDown | MenuItem::MoveTo(_) | MenuItem::MoveToNone | MenuItem::MoveOut => 2,
        MenuItem::Compact | MenuItem::CtxSources | MenuItem::Fork | MenuItem::Telegram => 3,
        MenuItem::CopyCwd | MenuItem::Reveal | MenuItem::ShowInOrbit => 4,
        MenuItem::ClosePane | MenuItem::CloseOthers | MenuItem::Remove => 5,
        _ => 0,
    }
}

pub fn menu_groups(entries: &[MenuEntry]) -> Vec<Vec<MenuItem>> {
    let mut out: Vec<Vec<MenuItem>> = vec![Vec::new(); 6];
    for e in entries.iter().filter(|e| e.gate.is_on()) {
        out[group_of(e.item)].push(e.item);
    }
    out.retain(|g| !g.is_empty());
    out
}

fn on(item: MenuItem) -> MenuEntry {
    MenuEntry { item, gate: Gate::On }
}

fn gated(item: MenuItem, gate: Gate) -> MenuEntry {
    MenuEntry { item, gate }
}

pub fn menu_items(f: &MenuFacts, shape: &RailShape, id: &str) -> Vec<MenuEntry> {
    let ws = |g: Gate| Gate::when(f.local, WHY_REMOTE).or(g);
    let mut v = vec![on(MenuItem::Open)];
    if f.local && f.external {
        v.push(on(MenuItem::OpenInOrrery));
    }
    if f.local {
        v.push(on(MenuItem::Rename));
    }
    v.push(on(MenuItem::Note));
    v.push(on(if f.pinned { MenuItem::Unpin } else { MenuItem::Pin }));
    if f.local && f.snoozed {
        v.push(on(MenuItem::Unsnooze));
    } else if f.local && f.needs {
        v.extend([on(MenuItem::Snooze15), on(MenuItem::Snooze60)]);
    }
    if f.local && f.diff_files > 0 {
        v.push(on(MenuItem::ViewChanges));
    }
    if f.local && !f.ended {
        v.push(gated(MenuItem::TurnReview, Gate::when(f.diff_files > 0, WHY_NO_CHANGES)));
    }
    if f.has_cwd {
        v.push(on(MenuItem::CopyCwd));
        if f.local {
            v.push(on(MenuItem::Reveal));
        }
    }
    let split = ws(Gate::when(shape.is_open(id), WHY_NOT_OPEN).or(Gate::when(shape.can_split_more(), WHY_MAX)));
    v.push(gated(MenuItem::SplitRight, split));
    v.push(gated(MenuItem::SplitDown, split));
    let targets = shape.move_targets(id);
    if targets.is_empty() {
        v.push(gated(MenuItem::MoveToNone, Gate::Off(WHY_NO_TARGET)));
    } else {
        v.extend(targets.into_iter().map(|g| gated(MenuItem::MoveTo(g as u8), ws(Gate::On))));
    }
    v.push(gated(MenuItem::MoveOut, ws(shape.move_out_gate(id))));
    if f.local {
        v.push(gated(MenuItem::Compact, Gate::when(!f.ended, WHY_ENDED)));
        if f.has_cwd {
            v.push(on(MenuItem::CtxSources));
        }
    }
    v.push(gated(MenuItem::Fork, Gate::Off(WHY_NOT_YET)));
    v.push(gated(MenuItem::Telegram, Gate::Off(WHY_NOT_YET)));
    if f.orbit {
        v.push(on(MenuItem::ShowInOrbit));
    }
    if f.open && !f.ended {
        v.push(on(MenuItem::ClosePane));
    }
    if f.open {
        v.push(gated(MenuItem::CloseOthers, ws(shape.close_others_gate(id))));
    }
    if f.ended && f.local {
        v.push(on(MenuItem::Remove));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::rail::shape::{WHY_ALONE, WHY_MAX, WHY_NO_OTHERS, WHY_SAME_TAB};

    fn facts(local: bool, pinned: bool, ended: bool, open: bool, diff_files: u32) -> MenuFacts {
        MenuFacts { local, pinned, ended, open, diff_files, needs: false, snoozed: false, has_cwd: false, external: false, orbit: true }
    }

    fn shape(groups: &[&[Option<&str>]]) -> RailShape {
        RailShape::new(groups.iter().map(|g| g.iter().map(|t| t.map(str::to_owned)).collect()).collect(), 4)
    }

    fn items(f: &MenuFacts, sh: &RailShape) -> Vec<MenuItem> {
        menu_items(f, sh, "a").into_iter().map(|e| e.item).collect()
    }

    fn gate_of(f: &MenuFacts, sh: &RailShape, item: MenuItem) -> Gate {
        menu_items(f, sh, "a").into_iter().find(|e| e.item == item).map(|e| e.gate).expect("item present")
    }

    #[test]
    fn menu_depends_on_session_facts() {
        let sh = shape(&[&[Some("a")]]);
        let local = items(&facts(true, false, false, true, 3), &sh);
        assert_eq!(&local[..5], [MenuItem::Open, MenuItem::Rename, MenuItem::Note, MenuItem::Pin, MenuItem::ViewChanges]);
        assert!(local.contains(&MenuItem::ClosePane) && local.contains(&MenuItem::CloseOthers) && local.contains(&MenuItem::Compact));
        let peer = items(&facts(false, true, true, false, 3), &sh);
        assert_eq!(&peer[..3], [MenuItem::Open, MenuItem::Note, MenuItem::Unpin]);
        assert!(!peer.contains(&MenuItem::Compact) && !peer.contains(&MenuItem::Rename) && !peer.contains(&MenuItem::ClosePane));
        assert!(items(&facts(true, false, true, false, 0), &sh).contains(&MenuItem::Remove));
        let needs = MenuFacts { needs: true, ..facts(true, false, false, false, 0) };
        assert!(items(&needs, &sh).contains(&MenuItem::Snooze15) && items(&needs, &sh).contains(&MenuItem::Snooze60));
        let snoozed = MenuFacts { snoozed: true, ..needs };
        assert!(items(&snoozed, &sh).contains(&MenuItem::Unsnooze) && !items(&snoozed, &sh).contains(&MenuItem::Snooze15));
        let cwd = MenuFacts { has_cwd: true, ..facts(true, false, false, false, 0) };
        assert!(items(&cwd, &sh).contains(&MenuItem::CopyCwd) && items(&cwd, &sh).contains(&MenuItem::Reveal));
        let peer_cwd = MenuFacts { has_cwd: true, ..facts(false, false, false, false, 0) };
        assert!(items(&peer_cwd, &sh).contains(&MenuItem::CopyCwd) && !items(&peer_cwd, &sh).contains(&MenuItem::Reveal));
    }

    #[test]
    fn groups_drop_what_cannot_run_and_keep_close_last() {
        let sh = shape(&[&[Some("a")]]);
        let f = MenuFacts { has_cwd: true, ..facts(true, false, false, true, 0) };
        let g = menu_groups(&menu_items(&f, &sh, "a"));
        assert_eq!(
            g,
            [
                vec![MenuItem::Open, MenuItem::Rename, MenuItem::Note, MenuItem::Pin],
                vec![MenuItem::SplitRight, MenuItem::SplitDown],
                vec![MenuItem::Compact, MenuItem::CtxSources],
                vec![MenuItem::CopyCwd, MenuItem::Reveal, MenuItem::ShowInOrbit],
                vec![MenuItem::ClosePane],
            ]
        );
        let peer = menu_groups(&menu_items(&facts(false, false, false, false, 0), &sh, "a"));
        assert_eq!(peer, [vec![MenuItem::Open, MenuItem::Note, MenuItem::Pin], vec![MenuItem::ShowInOrbit]]);
    }

    #[test]
    fn show_in_orbit_needs_the_orbit_flag() {
        let sh = shape(&[&[Some("a")]]);
        let off = MenuFacts { orbit: false, ..facts(true, false, false, false, 0) };
        assert!(!items(&off, &sh).contains(&MenuItem::ShowInOrbit));
        assert!(items(&facts(true, false, false, false, 0), &sh).contains(&MenuItem::ShowInOrbit));
    }

    #[test]
    fn an_external_local_session_offers_open_in_orrery_second() {
        let sh = shape(&[&[Some("b")]]);
        let ext = MenuFacts { external: true, ..facts(true, false, false, false, 0) };
        assert_eq!(&items(&ext, &sh)[..2], [MenuItem::Open, MenuItem::OpenInOrrery]);
        assert_eq!(gate_of(&ext, &sh, MenuItem::OpenInOrrery), Gate::On);
        assert!(!items(&facts(true, false, false, false, 0), &sh).contains(&MenuItem::OpenInOrrery));
        assert!(!items(&MenuFacts { external: true, ..facts(false, false, false, false, 0) }, &sh).contains(&MenuItem::OpenInOrrery));
        assert!(items(&MenuFacts { external: true, ..facts(true, false, false, true, 0) }, &sh).contains(&MenuItem::OpenInOrrery));
        assert_eq!((MenuItem::OpenInOrrery.key(), MenuItem::OpenInOrrery.danger()), ("adopt.open", false));
    }

    #[test]
    fn workspace_items_follow_the_layout() {
        let f = facts(true, false, false, true, 0);
        let one = shape(&[&[Some("a")]]);
        assert_eq!(gate_of(&f, &one, MenuItem::SplitRight), Gate::On);
        assert_eq!(gate_of(&f, &one, MenuItem::SplitDown), Gate::On);
        assert_eq!(gate_of(&f, &one, MenuItem::MoveToNone), Gate::Off(WHY_NO_TARGET));
        assert_eq!(gate_of(&f, &one, MenuItem::MoveOut), Gate::Off(WHY_ALONE));
        assert_eq!(gate_of(&f, &one, MenuItem::CloseOthers), Gate::Off(WHY_NO_OTHERS));
        let two = shape(&[&[Some("a"), Some("b")], &[Some("c")]]);
        assert_eq!(gate_of(&f, &two, MenuItem::MoveTo(1)), Gate::On);
        assert_eq!(gate_of(&f, &two, MenuItem::MoveOut), Gate::On);
        assert_eq!(gate_of(&f, &two, MenuItem::CloseOthers), Gate::On);
        assert!(!items(&f, &two).contains(&MenuItem::MoveToNone) && !items(&f, &two).contains(&MenuItem::MoveTo(0)));
        let full = RailShape::new(vec![vec![Some("a".into())], vec![None], vec![None]], 3);
        assert_eq!(gate_of(&f, &full, MenuItem::SplitRight), Gate::Off(WHY_MAX));
        let outside = RailShape::new(vec![vec![Some("zz".into())]], 4);
        assert_eq!(gate_of(&f, &outside, MenuItem::SplitRight), Gate::Off(WHY_NOT_OPEN));
        let closed = facts(true, false, false, false, 0);
        assert_eq!(gate_of(&closed, &two, MenuItem::MoveTo(1)), Gate::On);
        assert!(!items(&closed, &two).contains(&MenuItem::CloseOthers));
    }

    #[test]
    fn remote_rows_lock_every_workspace_item_and_unavailable_items_say_why() {
        let remote = facts(false, false, false, true, 0);
        let two = shape(&[&[Some("a"), Some("b")], &[Some("c")]]);
        for item in [MenuItem::SplitRight, MenuItem::MoveTo(1), MenuItem::MoveOut, MenuItem::CloseOthers] {
            assert_eq!(gate_of(&remote, &two, item), Gate::Off(WHY_REMOTE), "{item:?}");
        }
        let local = facts(true, false, false, true, 0);
        assert_eq!(gate_of(&local, &two, MenuItem::Fork), Gate::Off(WHY_NOT_YET));
        assert_eq!(gate_of(&local, &two, MenuItem::Telegram), Gate::Off(WHY_NOT_YET));
        assert_eq!(gate_of(&local, &two, MenuItem::TurnReview), Gate::Off(WHY_NO_CHANGES));
        assert_eq!(gate_of(&facts(true, false, false, true, 2), &two, MenuItem::TurnReview), Gate::On);
        assert_eq!(gate_of(&facts(true, false, true, false, 0), &two, MenuItem::Compact), Gate::Off(WHY_ENDED));
    }

    #[test]
    fn bulk_group_and_ungroup_need_local_sessions_and_the_right_shape() {
        let two = shape(&[&[Some("a"), Some("b")], &[Some("c")]]);
        let ab: Vec<String> = vec!["a".into(), "b".into()];
        let ac: Vec<String> = vec!["a".into(), "c".into()];
        assert_eq!(bulk_gate(BulkItem::Group, true, &ac, &two), Gate::On);
        assert_eq!(bulk_gate(BulkItem::Group, true, &ab, &two), Gate::Off(WHY_SAME_TAB));
        assert_eq!(bulk_gate(BulkItem::Group, false, &ac, &two), Gate::Off(WHY_REMOTE));
        assert_eq!(bulk_gate(BulkItem::Ungroup, true, &ab, &two), Gate::On);
        assert_eq!(bulk_gate(BulkItem::Ungroup, false, &ab, &two), Gate::Off(WHY_REMOTE));
        assert_eq!(bulk_gate(BulkItem::Pin, false, &ab, &two), Gate::On);
        assert_eq!(BulkItem::ALL.len(), 6);
    }
}
