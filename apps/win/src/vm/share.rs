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
    if is_on(cx) { core_vm::text::mask_shared(text) } else { text.to_owned() }
}

pub const HIDDEN: &str = "\u{2022}\u{2022}\u{2022}";

pub fn name(cx: &App, text: &str) -> String {
    if is_on(cx) { HIDDEN.to_owned() } else { text.to_owned() }
}

pub fn choice(cx: &App, label: &str, ordinal: usize) -> String {
    if is_on(cx) { masked_choice(label, ordinal) } else { label.to_owned() }
}

pub fn masked_choice(label: &str, ordinal: usize) -> String {
    let trimmed = label.trim();
    let head: String = trimmed.chars().take_while(|c| c.is_alphabetic()).collect();
    if ["yes", "no", "allow", "deny", "cancel"].contains(&trimmed.to_ascii_lowercase().as_str()) {
        trimmed.to_owned()
    } else if ["yes", "no"].contains(&head.to_ascii_lowercase().as_str()) {
        format!("{head} {HIDDEN}")
    } else if ordinal == 0 {
        HIDDEN.to_owned()
    } else {
        format!("{ordinal} {HIDDEN}")
    }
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

    #[test]
    fn only_fixed_answer_words_survive_masking() {
        assert_eq!(masked_choice("Yes", 1), "Yes");
        assert_eq!(masked_choice("No", 3), "No");
        assert_eq!(masked_choice("Yes, and don't ask again for rm -rf build", 2), format!("Yes {HIDDEN}"));
        assert_eq!(masked_choice("Run cargo test", 3), format!("3 {HIDDEN}"));
        assert_eq!(masked_choice("Run cargo test", 0), HIDDEN);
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
