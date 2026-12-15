use gpui::{KeyBinding, NoAction, actions};

actions!(orrery, [TogglePalette, ToggleView, NewShell, SplitRight, CloseTab, CycleTheme, Quit]);

pub const ROOT_CONTEXT: &str = "Orrery";
pub const TERMINAL_CONTEXT: &str = "Terminal";

pub fn bindings() -> Vec<KeyBinding> {
    let root = Some(ROOT_CONTEXT);
    let mut v = vec![
        KeyBinding::new("ctrl-k", TogglePalette, root),
        KeyBinding::new("ctrl-k", NoAction, Some(TERMINAL_CONTEXT)),
        KeyBinding::new("ctrl-shift-k", TogglePalette, root),
        KeyBinding::new("ctrl-.", ToggleView, root),
        KeyBinding::new("ctrl-shift-t", NewShell, root),
        KeyBinding::new("ctrl-shift-d", SplitRight, root),
        KeyBinding::new("ctrl-shift-w", CloseTab, root),
        KeyBinding::new("ctrl-shift-l", CycleTheme, root),
    ];
    if cfg!(target_os = "macos") {
        v.extend([
            KeyBinding::new("cmd-k", TogglePalette, root),
            KeyBinding::new("cmd-.", ToggleView, root),
            KeyBinding::new("cmd-t", NewShell, root),
            KeyBinding::new("cmd-d", SplitRight, root),
            KeyBinding::new("cmd-w", CloseTab, root),
            KeyBinding::new("cmd-q", Quit, None),
        ]);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_keeps_ctrl_k() {
        let b = bindings();
        assert!(b.iter().any(|k| k.action().partial_eq(&NoAction)));
        assert!(b.len() >= 8);
    }
}
