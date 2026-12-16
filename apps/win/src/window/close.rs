use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseAction {
    Allow,
    Hide { notice: bool },
}

static QUITTING: AtomicBool = AtomicBool::new(false);

pub fn mark_quitting() {
    QUITTING.store(true, Ordering::SeqCst);
}

pub fn quitting() -> bool {
    QUITTING.load(Ordering::SeqCst)
}

pub fn decide(quitting: bool, first_hide: impl FnOnce() -> bool) -> CloseAction {
    if quitting {
        return CloseAction::Allow;
    }
    CloseAction::Hide { notice: first_hide() }
}

pub fn notice_allowed(first: bool, windows: bool) -> bool {
    first && windows
}
