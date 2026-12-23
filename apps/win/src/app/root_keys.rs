use super::root::{Page, Root};
use crate::features::agent::NotesSheet;
use crate::features::changes::ChangesView;
use crate::features::files::FilesView;
use crate::ui::i18n::{t, t_args};
use gpui::{Context, Window};
use std::path::Path;

pub const NOTES_ID: &str = "notes";

pub fn rel_path(root: &str, path: &str) -> String {
    let rel = Path::new(path).strip_prefix(root).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| path.to_owned());
    rel.replace('\\', "/")
}

impl Root {
    pub(super) fn not_yet(&mut self, id: &str, cx: &mut Context<Self>) {
        let name = t(cx, &format!("keys.cmd.{id}")).to_string();
        let text = t_args(cx, "keys.notYet", &[("name", name)]).to_string();
        self.note_toast(text, cx);
    }

    pub(super) fn notes_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_id() == Some(NOTES_ID) {
            self.close_overlay(window, cx);
            return;
        }
        let (sid, cwd) = {
            let ws = self.workspace.read(cx);
            (ws.active_session().unwrap_or_default(), ws.active_cwd(cx))
        };
        match cwd {
            Some(cwd) => {
                self.open_sheet(NOTES_ID, NotesSheet::new(cwd), sid, window, cx);
            }
            None => {
                let text = t(cx, "keys.needFolder").to_string();
                self.note_toast(text, cx);
            }
        }
    }

    pub(super) fn jump_source(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let view = self.workspace.read(cx).active_tool().and_then(|v| v.downcast::<ChangesView>().ok());
        match view {
            Some(v) => v.update(cx, |v, cx| v.open_source_now(cx)),
            None => {
                let text = t(cx, "keys.needChanges").to_string();
                self.note_toast(text, cx);
            }
        }
    }

    pub(super) fn show_diff_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.workspace.read(cx).active_tool().and_then(|v| v.downcast::<FilesView>().ok()).and_then(|f| {
            let f = f.read(cx);
            f.open_path().map(|p| (f.root().to_owned(), p.to_owned()))
        });
        match target {
            Some((root, path)) => self.open_changes_at(&root, &rel_path(&root, &path), window, cx),
            None => {
                let text = t(cx, "keys.needFile").to_string();
                self.note_toast(text, cx);
            }
        }
    }

    pub(super) fn group_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        if !self.workspace.update(cx, |w, cx| w.add_group(window, cx)) {
            let max = self.workspace.read(cx).layout().max;
            let text = t_args(cx, "keys.groupMax", &[("max", max.to_string())]).to_string();
            self.note_toast(text, cx);
        }
    }

    pub(super) fn nav_trail(&mut self, step: i32, window: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.update(cx, |w, cx| w.nav_step(step, window, cx)) {
            self.show_page(Page::Workspace, window, cx);
        } else {
            let text = t(cx, if step < 0 { "keys.navNoBack" } else { "keys.navNoForward" }).to_string();
            self.note_toast(text, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::rel_path;

    #[test]
    fn paths_become_repo_relative_with_forward_slashes() {
        assert_eq!(rel_path("/r", "/r/src/a.rs"), "src/a.rs");
        assert_eq!(rel_path("/r", "/other/a.rs"), "/other/a.rs");
    }

    #[cfg(windows)]
    #[test]
    fn windows_separators_are_normalised() {
        assert_eq!(rel_path("C:\\r", "C:\\r\\src\\a.rs"), "src/a.rs");
    }
}
