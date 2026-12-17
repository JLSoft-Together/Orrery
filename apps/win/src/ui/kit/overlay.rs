use core_vm::focus::{FocusScope, FocusStack, ScopeKind, TrapMove, trap_step, trap_tab};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverlayOutcome {
    Closed(Option<String>),
    Blocked,
    Ignored,
}

#[derive(Clone, Debug)]
pub struct OverlayModel {
    id: String,
    kind: ScopeKind,
    busy: bool,
    stack: FocusStack,
}

impl OverlayModel {
    pub fn new(id: &str, kind: ScopeKind) -> OverlayModel {
        let mut stack = FocusStack::new();
        stack.push(FocusScope::new("root", ScopeKind::Root, None));
        OverlayModel { id: id.to_owned(), kind, busy: false, stack }
    }

    pub fn modal(id: &str) -> OverlayModel {
        OverlayModel::new(id, ScopeKind::Trap)
    }

    pub fn floating(id: &str) -> OverlayModel {
        OverlayModel::new(id, ScopeKind::Popover)
    }

    pub fn open(&mut self, return_to: Option<&str>) {
        self.busy = false;
        self.stack.push(FocusScope::new(&self.id, self.kind, return_to.map(|t| core_vm::focus::FocusTarget(t.to_owned()))));
    }

    pub fn is_open(&self) -> bool {
        self.stack.contains(&self.id)
    }

    pub fn is_modal(&self) -> bool {
        self.kind == ScopeKind::Trap
    }

    pub fn busy(&self) -> bool {
        self.busy
    }

    pub fn set_busy(&mut self, on: bool) {
        self.busy = on;
    }

    pub fn close(&mut self) -> OverlayOutcome {
        if !self.is_open() {
            return OverlayOutcome::Ignored;
        }
        OverlayOutcome::Closed(self.stack.close(&self.id).map(|t| t.0))
    }

    pub fn escape(&mut self) -> OverlayOutcome {
        if !self.is_open() {
            return OverlayOutcome::Ignored;
        }
        if self.busy && self.is_modal() {
            return OverlayOutcome::Blocked;
        }
        match self.stack.escape() {
            Some(t) => OverlayOutcome::Closed(t.map(|f| f.0)),
            None => OverlayOutcome::Ignored,
        }
    }

    pub fn outside_click(&mut self, inside: bool) -> OverlayOutcome {
        if !self.is_open() || inside {
            return OverlayOutcome::Ignored;
        }
        match self.stack.outside_click("") {
            Some(t) => OverlayOutcome::Closed(t.map(|f| f.0)),
            None => OverlayOutcome::Ignored,
        }
    }

    pub fn scrim_click(&mut self) -> OverlayOutcome {
        if !self.is_open() {
            OverlayOutcome::Ignored
        } else if self.busy {
            OverlayOutcome::Blocked
        } else {
            self.close()
        }
    }

    pub fn tab(&self, at: Option<usize>, count: usize, shift: bool) -> TrapMove {
        if self.is_open() && self.is_modal() { trap_tab(at, count, shift) } else { TrapMove::Default }
    }

    pub fn tab_step(&self, at: Option<usize>, count: usize, shift: bool) -> Option<usize> {
        if self.is_open() && self.is_modal() { trap_step(at, count, shift) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_escape_returns_focus_to_opener() {
        let mut m = OverlayModel::modal("dlg");
        assert_eq!(m.escape(), OverlayOutcome::Ignored);
        m.open(Some("btn-open"));
        assert!(m.is_open());
        assert_eq!(m.escape(), OverlayOutcome::Closed(Some("btn-open".into())));
        assert!(!m.is_open());
    }

    #[test]
    fn busy_modal_blocks_escape_and_scrim() {
        let mut m = OverlayModel::modal("dlg");
        m.open(None);
        m.set_busy(true);
        assert_eq!(m.escape(), OverlayOutcome::Blocked);
        assert_eq!(m.scrim_click(), OverlayOutcome::Blocked);
        assert!(m.is_open());
        m.set_busy(false);
        assert_eq!(m.scrim_click(), OverlayOutcome::Closed(None));
    }

    #[test]
    fn popover_closes_on_outside_click_not_modal() {
        let mut p = OverlayModel::floating("pop");
        p.open(Some("anchor"));
        assert_eq!(p.outside_click(true), OverlayOutcome::Ignored);
        assert_eq!(p.outside_click(false), OverlayOutcome::Closed(Some("anchor".into())));
        let mut d = OverlayModel::modal("dlg");
        d.open(None);
        assert_eq!(d.outside_click(false), OverlayOutcome::Ignored);
        assert!(d.is_open());
    }

    #[test]
    fn tab_traps_only_when_modal_open() {
        let mut d = OverlayModel::modal("dlg");
        assert_eq!(d.tab(Some(2), 3, false), TrapMove::Default);
        d.open(None);
        assert_eq!(d.tab(Some(2), 3, false), TrapMove::To(0));
        assert_eq!(d.tab(Some(0), 3, true), TrapMove::To(2));
        assert_eq!(d.tab(Some(1), 3, false), TrapMove::Default);
        let mut p = OverlayModel::floating("p");
        p.open(None);
        assert_eq!(p.tab(Some(2), 3, false), TrapMove::Default);
    }
}
