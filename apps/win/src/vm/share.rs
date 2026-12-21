use gpui::{App, Global};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub trait ShareBackend: Send + Sync {
    fn is_on(&self) -> bool;
    fn set(&self, on: bool) -> bool;
}

#[derive(Default)]
pub struct MemoryShare(AtomicBool);

impl ShareBackend for MemoryShare {
    fn is_on(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    fn set(&self, on: bool) -> bool {
        self.0.store(on, Ordering::Relaxed);
        on
    }
}

#[cfg(feature = "host")]
pub struct CoreShare(pub Arc<super::core_source::CoreSlot>);

#[cfg(feature = "host")]
impl ShareBackend for CoreShare {
    fn is_on(&self) -> bool {
        self.0.core().is_some_and(|c| c.services().share_on())
    }

    fn set(&self, on: bool) -> bool {
        self.0.core().is_some_and(|c| c.services().set_share(on))
    }
}

pub struct ShareLink(pub Arc<dyn ShareBackend>);

impl Global for ShareLink {}

pub fn install(backend: Arc<dyn ShareBackend>, cx: &mut App) {
    cx.set_global(ShareLink(backend));
}

pub fn is_on(cx: &App) -> bool {
    cx.try_global::<ShareLink>().is_some_and(|l| l.0.is_on())
}

pub fn shown(cx: &App, text: &str) -> String {
    if is_on(cx) { core_vm::text::mask_text(text) } else { text.to_owned() }
}

pub const HIDDEN: &str = "\u{2022}\u{2022}\u{2022}";

pub fn name(cx: &App, text: &str) -> String {
    if is_on(cx) { HIDDEN.to_owned() } else { text.to_owned() }
}

pub fn toggle(cx: &App) -> bool {
    let Some(link) = cx.try_global::<ShareLink>() else { return false };
    link.0.set(!link.0.is_on())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_backend_flips_and_reports_state() {
        let m = MemoryShare::default();
        assert!(!m.is_on());
        assert!(m.set(true));
        assert!(m.is_on());
        assert!(!m.set(false));
    }

    #[gpui::test]
    fn toggle_and_mask_follow_the_installed_backend(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert!(!is_on(cx));
            assert_eq!(shown(cx, "me@example.com"), "me@example.com");
            install(Arc::new(MemoryShare::default()), cx);
            assert!(toggle(cx));
            assert_ne!(shown(cx, "me@example.com"), "me@example.com");
            assert!(!toggle(cx));
            assert_eq!(shown(cx, "me@example.com"), "me@example.com");
        });
    }
}
