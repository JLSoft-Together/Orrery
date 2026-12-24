use super::root::{Page, Root};
use crate::features::launch::resume::safe_cwd;
use crate::features::rail::FolderOp;
use crate::features::workspace::layout::ToolTab;
use gpui::{Context, PathPromptOptions, Window};

impl Root {
    pub fn add_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picking_folder {
            return;
        }
        self.picking_folder = true;
        let answer = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
        cx.spawn_in(window, async move |this, cx| {
            let picked = answer.await.ok().and_then(Result::ok).flatten().and_then(|p| p.into_iter().next()).map(|p| p.to_string_lossy().into_owned()).filter(|p| safe_cwd(p));
            let _ = this.update_in(cx, |r, window, cx| {
                r.picking_folder = false;
                if let Some(folder) = picked {
                    r.open_launcher_in(Some(folder), window, cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn home_shell(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(home) = dirs::home_dir() else { return };
        self.folder_op(FolderOp::Shell, &home.to_string_lossy(), window, cx);
    }

    pub(super) fn folder_op(&mut self, op: FolderOp, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        match op {
            FolderOp::Session => self.open_launcher_in(Some(path.to_owned()), window, cx),
            FolderOp::Log => self.open_log(path, window, cx),
            FolderOp::Shell => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.new_shell_in(path, window, cx));
            }
            FolderOp::Changes => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.open_tool(ToolTab::Changes { repo: path.to_owned() }, window, cx));
            }
        }
    }
}
