use super::root::{Overlay, Page, Root};
use crate::features::agent::quote_path;
use gpui::{Context, Window};
use std::path::PathBuf;

pub const DROP_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropAction {
    Paste(String),
    Ignore,
}

pub fn plan(paths: &[PathBuf], terminal_ready: bool) -> DropAction {
    if !terminal_ready {
        return DropAction::Ignore;
    }
    let mut seen = std::collections::BTreeSet::new();
    let quoted: Vec<String> = paths
        .iter()
        .take(DROP_MAX)
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|p| !p.is_empty() && !p.chars().any(char::is_control) && !p.contains('"'))
        .filter(|p| seen.insert(p.clone()))
        .map(|p| quote_path(&p))
        .collect();
    if quoted.is_empty() {
        return DropAction::Ignore;
    }
    DropAction::Paste(format!("{} ", quoted.join(" ")))
}

impl Root {
    pub(super) fn drop_files(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.overlay, Some(Overlay::Palette(..) | Overlay::Launch(..) | Overlay::Confirm(..) | Overlay::Dialog(..))) {
            return;
        }
        let term = if self.page == Page::Workspace { self.workspace.read(cx).active_terminal() } else { None };
        let DropAction::Paste(text) = plan(paths, true) else { return };
        match term {
            Some(term) => term.update(cx, |t, cx| t.paste_text(&text, cx)),
            None => {
                if !self.choose_agent(text, window, cx) {
                    self.note_toast(crate::ui::i18n::t(cx, "agentChoice.none").to_string(), cx);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(v: &[&str]) -> Vec<PathBuf> {
        v.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn paths_are_quoted_when_they_hold_spaces_and_joined() {
        assert_eq!(plan(&p(&["C:\\a\\x.txt", "C:\\My Docs\\y z.png"]), true), DropAction::Paste("C:\\a\\x.txt \"C:\\My Docs\\y z.png\" ".into()));
    }

    #[test]
    fn no_terminal_or_nothing_usable_is_ignored() {
        assert_eq!(plan(&p(&["C:\\a"]), false), DropAction::Ignore);
        assert_eq!(plan(&[], true), DropAction::Ignore);
        assert_eq!(plan(&p(&["", "a\nb", "q\"x"]), true), DropAction::Ignore);
    }

    #[test]
    fn duplicates_dropped_and_count_capped() {
        assert_eq!(plan(&p(&["/a", "/a", "/b"]), true), DropAction::Paste("/a /b ".into()));
        let many: Vec<PathBuf> = (0..DROP_MAX + 50).map(|i| PathBuf::from(format!("/f{i}"))).collect();
        let DropAction::Paste(text) = plan(&many, true) else { panic!("expected paste") };
        assert_eq!(text.split_whitespace().count(), DROP_MAX);
    }
}
