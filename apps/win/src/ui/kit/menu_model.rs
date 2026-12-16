use core_vm::focus::wrap_index;
use gpui::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Normal,
    Check(bool),
    Radio(bool),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuEntry {
    Item { id: SharedString, label: SharedString, keys: Option<SharedString>, disabled: bool, kind: ItemKind },
    Separator,
    Section(SharedString),
    Sub { id: SharedString, label: SharedString, items: Vec<MenuEntry>, disabled: bool },
}

impl MenuEntry {
    pub fn item(id: &str, label: impl Into<SharedString>) -> MenuEntry {
        MenuEntry::Item { id: SharedString::from(id.to_owned()), label: label.into(), keys: None, disabled: false, kind: ItemKind::Normal }
    }

    pub fn with_keys(mut self, k: &str) -> MenuEntry {
        if let MenuEntry::Item { keys, .. } = &mut self {
            *keys = Some(SharedString::from(k.to_owned()));
        }
        self
    }

    pub fn with_kind(mut self, k: ItemKind) -> MenuEntry {
        if let MenuEntry::Item { kind, .. } = &mut self {
            *kind = k;
        }
        self
    }

    pub fn disabled(mut self) -> MenuEntry {
        if let MenuEntry::Item { disabled, .. } | MenuEntry::Sub { disabled, .. } = &mut self {
            *disabled = true;
        }
        self
    }

    pub fn sub(id: &str, label: impl Into<SharedString>, items: Vec<MenuEntry>) -> MenuEntry {
        MenuEntry::Sub { id: SharedString::from(id.to_owned()), label: label.into(), items, disabled: false }
    }

    fn label(&self) -> Option<&SharedString> {
        match self {
            MenuEntry::Item { label, .. } | MenuEntry::Sub { label, .. } => Some(label),
            _ => None,
        }
    }

    fn actionable(&self) -> bool {
        matches!(self, MenuEntry::Item { disabled: false, .. } | MenuEntry::Sub { disabled: false, .. })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuOutcome {
    None,
    Activated(SharedString),
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuModel {
    pub root: Vec<MenuEntry>,
    pub path: Vec<usize>,
    pub active: Vec<Option<usize>>,
}

impl MenuModel {
    pub fn new(root: Vec<MenuEntry>) -> MenuModel {
        let mut m = MenuModel { root, path: Vec::new(), active: vec![None] };
        m.active[0] = m.level(0).iter().position(MenuEntry::actionable);
        m
    }

    fn entries<'a>(root: &'a [MenuEntry], path: &[usize]) -> &'a [MenuEntry] {
        let mut cur = root;
        for &p in path {
            match cur.get(p) {
                Some(MenuEntry::Sub { items, .. }) => cur = items,
                _ => break,
            }
        }
        cur
    }

    pub fn level(&self, depth: usize) -> &[MenuEntry] {
        Self::entries(&self.root, &self.path[..depth.min(self.path.len())])
    }

    pub fn depth(&self) -> usize {
        self.path.len()
    }

    fn entries_mut<'a>(root: &'a mut [MenuEntry], path: &[usize]) -> Option<&'a mut [MenuEntry]> {
        let mut cur = root;
        for &p in path {
            match cur.get_mut(p) {
                Some(MenuEntry::Sub { items, .. }) => cur = items,
                _ => return None,
            }
        }
        Some(cur)
    }

    pub fn move_active(&mut self, step: i64) -> bool {
        let d = self.depth();
        let idx: Vec<usize> = self.level(d).iter().enumerate().filter(|(_, e)| e.actionable()).map(|(i, _)| i).collect();
        let pos = self.active[d].and_then(|a| idx.iter().position(|&i| i == a)).map_or(-1, |p| p as i64);
        let next = wrap_index(pos, step, idx.len() as i64);
        let Some(&at) = usize::try_from(next).ok().and_then(|n| idx.get(n)) else { return false };
        let changed = self.active[d] != Some(at);
        self.active[d] = Some(at);
        changed
    }

    pub fn open_sub(&mut self) -> bool {
        let d = self.depth();
        let Some(a) = self.active[d] else { return false };
        match self.level(d).get(a) {
            Some(MenuEntry::Sub { items, disabled: false, .. }) => {
                let first = items.iter().position(MenuEntry::actionable);
                self.path.push(a);
                self.active.push(first);
                true
            }
            _ => false,
        }
    }

    pub fn close_sub(&mut self) -> bool {
        if self.path.pop().is_some() {
            self.active.pop();
            true
        } else {
            false
        }
    }

    pub fn activate(&mut self) -> MenuOutcome {
        let d = self.depth();
        let Some(a) = self.active[d] else { return MenuOutcome::None };
        let path = self.path.clone();
        match self.level(d).get(a).cloned() {
            Some(MenuEntry::Sub { .. }) => {
                self.open_sub();
                MenuOutcome::None
            }
            Some(MenuEntry::Item { id, kind, disabled: false, .. }) => {
                let Some(level) = Self::entries_mut(&mut self.root, &path) else { return MenuOutcome::None };
                match kind {
                    ItemKind::Check(on) => set_kind(&mut level[a], ItemKind::Check(!on)),
                    ItemKind::Radio(_) => {
                        for (i, e) in level.iter_mut().enumerate() {
                            if matches!(e, MenuEntry::Item { kind: ItemKind::Radio(_), .. }) {
                                set_kind(e, ItemKind::Radio(i == a));
                            }
                        }
                    }
                    ItemKind::Normal => {}
                }
                MenuOutcome::Activated(id)
            }
            _ => MenuOutcome::None,
        }
    }

    pub fn first_char(&mut self, c: char) -> bool {
        let d = self.depth();
        let lc: String = c.to_lowercase().collect();
        let list = self.level(d);
        let n = list.len();
        let from = self.active[d].map_or(0, |a| a + 1);
        let hit = (0..n).map(|k| (from + k) % n.max(1)).find(|&i| list[i].actionable() && list[i].label().is_some_and(|l| l.to_lowercase().starts_with(&lc)));
        match hit {
            Some(i) => {
                self.active[d] = Some(i);
                true
            }
            None => false,
        }
    }

    pub fn key(&mut self, key: &str, ch: Option<char>) -> MenuOutcome {
        match key {
            "down" => {
                self.move_active(1);
            }
            "up" => {
                self.move_active(-1);
            }
            "right" => {
                self.open_sub();
            }
            "left" => {
                if !self.close_sub() {
                    return MenuOutcome::None;
                }
            }
            "enter" | "space" => return self.activate(),
            "escape" => {
                if !self.close_sub() {
                    return MenuOutcome::Close;
                }
            }
            _ => {
                if let Some(c) = ch {
                    self.first_char(c);
                }
            }
        }
        MenuOutcome::None
    }
}

fn set_kind(e: &mut MenuEntry, k: ItemKind) {
    if let MenuEntry::Item { kind, .. } = e {
        *kind = k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> MenuModel {
        MenuModel::new(vec![
            MenuEntry::Section("Nhóm".into()),
            MenuEntry::item("new", "New").with_keys("Ctrl+N"),
            MenuEntry::item("off", "Off").disabled(),
            MenuEntry::Separator,
            MenuEntry::item("wrap", "Wrap").with_kind(ItemKind::Check(false)),
            MenuEntry::item("l", "Light").with_kind(ItemKind::Radio(true)),
            MenuEntry::item("d", "Dark").with_kind(ItemKind::Radio(false)),
            MenuEntry::sub("more", "More", vec![MenuEntry::item("a", "Alpha"), MenuEntry::item("b", "Beta")]),
        ])
    }

    #[test]
    fn starts_on_first_actionable_and_skips_non_items() {
        let mut m = menu();
        assert_eq!(m.active[0], Some(1));
        m.move_active(1);
        assert_eq!(m.active[0], Some(4));
        m.move_active(-1);
        m.move_active(-1);
        assert_eq!(m.active[0], Some(7));
    }

    #[test]
    fn check_toggles_and_radio_is_exclusive() {
        let mut m = menu();
        m.active[0] = Some(4);
        assert_eq!(m.activate(), MenuOutcome::Activated("wrap".into()));
        assert!(matches!(&m.root[4], MenuEntry::Item { kind: ItemKind::Check(true), .. }));
        m.active[0] = Some(6);
        m.activate();
        assert!(matches!(&m.root[5], MenuEntry::Item { kind: ItemKind::Radio(false), .. }));
        assert!(matches!(&m.root[6], MenuEntry::Item { kind: ItemKind::Radio(true), .. }));
    }

    #[test]
    fn submenu_opens_right_closes_left_escape_steps_out() {
        let mut m = menu();
        m.active[0] = Some(7);
        assert_eq!(m.key("right", None), MenuOutcome::None);
        assert_eq!(m.depth(), 1);
        assert_eq!(m.active[1], Some(0));
        assert_eq!(m.key("down", None), MenuOutcome::None);
        assert_eq!(m.key("enter", None), MenuOutcome::Activated("b".into()));
        assert_eq!(m.key("left", None), MenuOutcome::None);
        assert_eq!(m.depth(), 0);
        m.key("right", None);
        assert_eq!(m.key("escape", None), MenuOutcome::None);
        assert_eq!(m.depth(), 0);
        assert_eq!(m.key("escape", None), MenuOutcome::Close);
        assert_eq!(m.key("left", None), MenuOutcome::None);
    }

    #[test]
    fn first_char_jumps_and_disabled_is_skipped() {
        let mut m = menu();
        assert!(m.first_char('d'));
        assert_eq!(m.active[0], Some(6));
        assert!(!m.first_char('o'));
        assert!(m.first_char('w'));
        assert_eq!(m.active[0], Some(4));
    }
}
