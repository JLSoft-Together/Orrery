use super::menus::{sep, MenuAction, MenuEntry, Translate};

const CANON: [(&str, f64, &str); 15] = [
    ("focus", 0.0, "workspace.tabActions.open"),
    ("open", 0.0, "workspace.tabActions.open"),
    ("split-right", 1.0, "workspace.rail.menu.splitRight"),
    ("split-down", 2.0, "workspace.rail.menu.splitDown"),
    ("split", 1.0, "workspace.splitPane"),
    ("zoom", 3.0, "workspace.zoom.zoom"),
    ("unzoom", 3.0, "workspace.zoom.unzoom"),
    ("move-out", 4.0, "workspace.tabActions.moveOut"),
    ("ungroup", 4.0, "workspace.tabActions.ungroup"),
    ("rename", 5.0, "workspace.tabActions.rename"),
    ("rename-tab", 5.0, "workspace.tabActions.rename"),
    ("move", 6.0, "workspace.tabActions.moveTo"),
    ("move-to", 6.0, "workspace.tabActions.moveTo"),
    ("close", 90.0, ""),
    ("close-others", 91.0, ""),
];

fn canon(id: &str) -> Option<(f64, &'static str)> {
    CANON.iter().find(|(k, _, _)| *k == id).map(|(_, r, l)| (*r, *l))
}

fn relabel(mut a: MenuAction, t: Translate<'_>) -> MenuAction {
    if let Some((_, label)) = canon(&a.id).filter(|(_, l)| !l.is_empty()) {
        a.label = t(label, None);
    }
    a
}

fn tidy(list: Vec<MenuEntry>) -> Vec<MenuEntry> {
    let mut out: Vec<MenuEntry> = Vec::new();
    for e in list {
        match (&e, out.last()) {
            (MenuEntry::Separator { .. }, Some(MenuEntry::Action(_))) => out.push(e),
            (MenuEntry::Separator { .. }, _) => {}
            _ => out.push(e),
        }
    }
    while matches!(out.last(), Some(MenuEntry::Separator { .. })) {
        out.pop();
    }
    out
}

pub fn canonical_menu(entries: Vec<MenuEntry>, t: Translate<'_>) -> Vec<MenuEntry> {
    let mut lead: Vec<MenuEntry> = Vec::new();
    let (mut head, mut tail, mut middle): (Vec<MenuAction>, Vec<MenuAction>, Vec<MenuEntry>) = (Vec::new(), Vec::new(), Vec::new());
    for e in entries {
        match e {
            MenuEntry::Separator { .. } => middle.push(e),
            MenuEntry::Action(a) if a.id == "wake" => lead.push(MenuEntry::Action(a)),
            MenuEntry::Action(a) => match canon(&a.id) {
                None => middle.push(MenuEntry::Action(a)),
                Some((r, _)) if r >= 90.0 => tail.push(relabel(a, t)),
                Some(_) => head.push(relabel(a, t)),
            },
        }
    }
    let rank = |a: &MenuAction| canon(&a.id).map_or(0.0, |c| c.0);
    head.sort_by(|a, b| rank(a).total_cmp(&rank(b)));
    tail.sort_by(|a, b| rank(a).total_cmp(&rank(b)));
    let mid = tidy(middle);
    let mut out = lead.clone();
    if !lead.is_empty() && (!head.is_empty() || !mid.is_empty()) {
        out.push(sep());
    }
    let had_head = !head.is_empty();
    out.extend(head.into_iter().map(MenuEntry::Action));
    if had_head && !mid.is_empty() {
        out.push(sep());
    }
    out.extend(mid);
    if !tail.is_empty() && !out.is_empty() {
        out.push(sep());
    }
    out.extend(tail.into_iter().map(MenuEntry::Action));
    out
}
