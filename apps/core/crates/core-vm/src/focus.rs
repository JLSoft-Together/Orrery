#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    Root,
    Roving { orientation: Orientation, wrap: bool },
    Trap,
    Popover,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusTarget(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusScope {
    pub id: String,
    pub kind: ScopeKind,
    pub return_to: Option<FocusTarget>,
}

impl FocusScope {
    pub fn new(id: &str, kind: ScopeKind, return_to: Option<FocusTarget>) -> FocusScope {
        FocusScope { id: id.to_string(), kind, return_to }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FocusStack {
    scopes: Vec<FocusScope>,
}

impl FocusStack {
    pub fn new() -> FocusStack {
        FocusStack::default()
    }

    pub fn push(&mut self, scope: FocusScope) {
        self.scopes.retain(|s| s.id != scope.id);
        self.scopes.push(scope);
    }

    pub fn active(&self) -> Option<&FocusScope> {
        self.scopes.last()
    }

    pub fn depth(&self) -> usize {
        self.scopes.len()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.scopes.iter().any(|s| s.id == id)
    }

    pub fn pop(&mut self) -> Option<FocusTarget> {
        self.scopes.pop().and_then(|s| s.return_to)
    }

    pub fn close(&mut self, id: &str) -> Option<FocusTarget> {
        let at = self.scopes.iter().position(|s| s.id == id)?;
        let closed = self.scopes.drain(at..).next()?;
        closed.return_to
    }

    pub fn escape(&mut self) -> Option<Option<FocusTarget>> {
        let top = self.scopes.last()?;
        match top.kind {
            ScopeKind::Trap | ScopeKind::Popover => Some(self.pop()),
            _ => None,
        }
    }

    pub fn outside_click(&mut self, inside: &str) -> Option<Option<FocusTarget>> {
        let top = self.scopes.last()?;
        (top.kind == ScopeKind::Popover && top.id != inside).then(|| self.pop())
    }
}

pub fn wrap_index(at: i64, step: i64, count: i64) -> i64 {
    if count <= 0 {
        return -1;
    }
    if at < 0 {
        return if step > 0 { 0 } else { count - 1 };
    }
    (at + step + count) % count
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavKey {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

pub fn roving_next(kind: ScopeKind, at: i64, key: NavKey, count: i64) -> Option<usize> {
    let ScopeKind::Roving { orientation, wrap } = kind else { return None };
    if count <= 0 {
        return None;
    }
    let step = match (orientation, key) {
        (Orientation::Horizontal, NavKey::Left) | (Orientation::Vertical, NavKey::Up) => -1,
        (Orientation::Horizontal, NavKey::Right) | (Orientation::Vertical, NavKey::Down) => 1,
        (_, NavKey::Home) => return Some(0),
        (_, NavKey::End) => return Some(count as usize - 1),
        _ => return None,
    };
    let next = if wrap {
        wrap_index(at, step, count)
    } else if at < 0 {
        if step > 0 {
            0
        } else {
            count - 1
        }
    } else {
        (at + step).clamp(0, count - 1)
    };
    usize::try_from(next).ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrapMove {
    Default,
    Root,
    To(usize),
}

pub fn trap_tab(at: Option<usize>, count: usize, shift: bool) -> TrapMove {
    if count == 0 {
        return TrapMove::Root;
    }
    let edge = if shift { at.is_none_or(|a| a == 0) } else { at.is_none_or(|a| a + 1 == count) };
    match (edge, shift) {
        (false, _) => TrapMove::Default,
        (true, true) => TrapMove::To(count - 1),
        (true, false) => TrapMove::To(0),
    }
}

pub fn trap_step(at: Option<usize>, count: usize, shift: bool) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match (at, shift) {
        (None, false) => 0,
        (None, true) => count - 1,
        (Some(a), false) => (a + 1) % count,
        (Some(a), true) => (a + count - 1) % count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(s: &str) -> Option<FocusTarget> {
        Some(FocusTarget(s.to_string()))
    }

    #[test]
    fn wrap_index_matches_web_rules() {
        assert_eq!(wrap_index(-1, 1, 4), 0);
        assert_eq!(wrap_index(-1, -1, 4), 3);
        assert_eq!(wrap_index(3, 1, 4), 0);
        assert_eq!(wrap_index(0, -1, 4), 3);
        assert_eq!(wrap_index(1, 2, 4), 3);
        assert_eq!(wrap_index(0, 1, 0), -1);
    }

    #[test]
    fn close_returns_focus_and_drops_nested_scopes() {
        let mut s = FocusStack::new();
        s.push(FocusScope::new("root", ScopeKind::Root, None));
        s.push(FocusScope::new("dialog", ScopeKind::Trap, target("btn-open")));
        s.push(FocusScope::new("menu", ScopeKind::Popover, target("dialog-field")));
        assert_eq!(s.depth(), 3);
        assert_eq!(s.close("dialog"), target("btn-open"));
        assert_eq!(s.depth(), 1);
        assert_eq!(s.close("missing"), None);
        assert_eq!(s.active().map(|a| a.id.as_str()), Some("root"));
    }

    #[test]
    fn push_same_id_replaces() {
        let mut s = FocusStack::new();
        s.push(FocusScope::new("a", ScopeKind::Trap, target("x")));
        s.push(FocusScope::new("a", ScopeKind::Trap, target("y")));
        assert_eq!(s.depth(), 1);
        assert_eq!(s.pop(), target("y"));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn escape_closes_trap_and_popover_only() {
        let mut s = FocusStack::new();
        s.push(FocusScope::new("root", ScopeKind::Root, None));
        assert_eq!(s.escape(), None);
        s.push(FocusScope::new("pop", ScopeKind::Popover, target("anchor")));
        assert_eq!(s.escape(), Some(target("anchor")));
        assert_eq!(s.depth(), 1);
    }

    #[test]
    fn outside_click_dismisses_popover_not_trap() {
        let mut s = FocusStack::new();
        s.push(FocusScope::new("dlg", ScopeKind::Trap, target("o")));
        assert_eq!(s.outside_click("elsewhere"), None);
        s.push(FocusScope::new("pop", ScopeKind::Popover, target("anchor")));
        assert_eq!(s.outside_click("pop"), None);
        assert_eq!(s.outside_click("elsewhere"), Some(target("anchor")));
        assert_eq!(s.depth(), 1);
    }

    #[test]
    fn roving_follows_orientation_wrap_and_edges() {
        let h = ScopeKind::Roving { orientation: Orientation::Horizontal, wrap: true };
        let v = ScopeKind::Roving { orientation: Orientation::Vertical, wrap: false };
        assert_eq!(roving_next(h, 2, NavKey::Right, 3), Some(0));
        assert_eq!(roving_next(h, 0, NavKey::Left, 3), Some(2));
        assert_eq!(roving_next(h, 0, NavKey::Down, 3), None);
        assert_eq!(roving_next(v, 2, NavKey::Down, 3), Some(2));
        assert_eq!(roving_next(v, 0, NavKey::Up, 3), Some(0));
        assert_eq!(roving_next(v, -1, NavKey::Down, 3), Some(0));
        assert_eq!(roving_next(v, -1, NavKey::Up, 3), Some(2));
        assert_eq!(roving_next(v, 1, NavKey::End, 3), Some(2));
        assert_eq!(roving_next(v, 1, NavKey::Home, 3), Some(0));
        assert_eq!(roving_next(v, 0, NavKey::Down, 0), None);
        assert_eq!(roving_next(ScopeKind::Trap, 0, NavKey::Down, 3), None);
    }

    #[test]
    fn trap_tab_wraps_at_the_edges() {
        assert_eq!(trap_tab(Some(2), 3, false), TrapMove::To(0));
        assert_eq!(trap_tab(Some(0), 3, true), TrapMove::To(2));
        assert_eq!(trap_tab(Some(1), 3, false), TrapMove::Default);
        assert_eq!(trap_tab(Some(1), 3, true), TrapMove::Default);
        assert_eq!(trap_tab(None, 3, false), TrapMove::To(0));
        assert_eq!(trap_tab(None, 3, true), TrapMove::To(2));
        assert_eq!(trap_tab(None, 0, false), TrapMove::Root);
    }

    #[test]
    fn trap_step_walks_every_stop_and_wraps() {
        assert_eq!(trap_step(Some(1), 4, false), Some(2));
        assert_eq!(trap_step(Some(1), 4, true), Some(0));
        assert_eq!(trap_step(Some(3), 4, false), Some(0));
        assert_eq!(trap_step(Some(0), 4, true), Some(3));
        assert_eq!(trap_step(None, 4, false), Some(0));
        assert_eq!(trap_step(None, 4, true), Some(3));
        assert_eq!(trap_step(Some(0), 1, false), Some(0));
        assert_eq!(trap_step(None, 0, false), None);
    }
}
