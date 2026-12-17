use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, WindowId};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Close,
    Activate,
}

type Requests = (async_channel::Sender<Ask>, async_channel::Receiver<Ask>);

fn requests() -> &'static Requests {
    static R: OnceLock<Requests> = OnceLock::new();
    R.get_or_init(async_channel::unbounded)
}

pub fn request(ask: Ask) {
    let _ = requests().0.try_send(ask);
}

pub fn requested() -> async_channel::Receiver<Ask> {
    requests().1.clone()
}

pub fn watch_main(cx: &App, main: WindowId, quit: impl Fn(&mut App) + 'static) {
    cx.on_window_closed(move |cx, id| {
        if id == main && !quitting() {
            crate::boot::log::line("main window is gone: quitting");
            quit(cx);
        }
    })
    .detach();
}

pub fn notice_allowed(first: bool, windows: bool) -> bool {
    first && windows
}
