use crate::term::{Copy, Find, Paste};
use gpui::{KeyBinding, NoAction, actions};

actions!(orrery, [TogglePalette, Jump, NewSession, Inbox, ToggleView, NewShell, SplitRight, CloseTab, CycleTheme, Quit]);

pub const ROOT_CONTEXT: &str = "Orrery";
pub const TERMINAL_CONTEXT: &str = "Terminal";

pub fn bindings() -> Vec<KeyBinding> {
    let root = Some(ROOT_CONTEXT);
    let term = Some(TERMINAL_CONTEXT);
    let mut v = vec![
        KeyBinding::new("ctrl-k", TogglePalette, root),
        KeyBinding::new("ctrl-k", NoAction, term),
        KeyBinding::new("ctrl-shift-k", TogglePalette, root),
        KeyBinding::new("ctrl-j", Jump, root),
        KeyBinding::new("ctrl-j", NoAction, term),
        KeyBinding::new("ctrl-shift-j", Jump, root),
        KeyBinding::new("ctrl-shift-n", NewSession, root),
        KeyBinding::new("ctrl-shift-i", Inbox, root),
        KeyBinding::new("ctrl-.", ToggleView, root),
        KeyBinding::new("ctrl-shift-t", NewShell, root),
        KeyBinding::new("ctrl-shift-d", SplitRight, root),
        KeyBinding::new("ctrl-shift-w", CloseTab, root),
        KeyBinding::new("ctrl-shift-l", CycleTheme, root),
        KeyBinding::new("ctrl-shift-c", Copy, term),
        KeyBinding::new("ctrl-shift-v", Paste, term),
        KeyBinding::new("ctrl-shift-f", Find, term),
    ];
    if cfg!(target_os = "macos") {
        v.extend([
            KeyBinding::new("cmd-k", TogglePalette, root),
            KeyBinding::new("cmd-j", Jump, root),
            KeyBinding::new("cmd-n", NewSession, root),
            KeyBinding::new("cmd-i", Inbox, root),
            KeyBinding::new("cmd-.", ToggleView, root),
            KeyBinding::new("cmd-t", NewShell, root),
            KeyBinding::new("cmd-d", SplitRight, root),
            KeyBinding::new("cmd-w", CloseTab, root),
            KeyBinding::new("cmd-c", Copy, term),
            KeyBinding::new("cmd-v", Paste, term),
            KeyBinding::new("cmd-f", Find, term),
            KeyBinding::new("cmd-q", Quit, None),
        ]);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_keeps_ctrl_k_and_ctrl_j() {
        let b = bindings();
        let muted: Vec<_> = b.iter().filter(|k| k.action().partial_eq(&NoAction)).collect();
        assert_eq!(muted.len(), 2);
        assert!(b.iter().any(|k| k.action().partial_eq(&Jump)));
        assert!(b.iter().any(|k| k.action().partial_eq(&Copy)));
    }
}
