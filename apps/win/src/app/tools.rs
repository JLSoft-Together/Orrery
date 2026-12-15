use crate::features::changes::ChangesView;
use crate::features::files::FilesView;
use crate::features::workspace::ToolPanes;
use crate::features::workspace::layout::ToolTab;
use crate::vm::files::FileSource;
use crate::vm::git::GitSource;
use gpui::{AnyView, App, AppContext, Focusable, Window};
use std::sync::Arc;

pub struct AppToolPanes {
    pub git: Arc<dyn GitSource>,
    pub files: Arc<dyn FileSource>,
}

impl ToolPanes for AppToolPanes {
    fn create(&self, tool: &ToolTab, _: &mut Window, cx: &mut App) -> AnyView {
        match tool {
            ToolTab::Changes { repo } => {
                let (repo, git) = (repo.clone(), self.git.clone());
                cx.new(|cx| ChangesView::new(repo, git, cx)).into()
            }
            ToolTab::Files { root } => {
                let (root, files) = (root.clone(), self.files.clone());
                cx.new(|cx| FilesView::new(root, files, cx)).into()
            }
        }
    }

    fn reveal(&self, view: &AnyView, path: &str, line: Option<u32>, _: &mut Window, cx: &mut App) {
        if let Ok(files) = view.clone().downcast::<FilesView>() {
            files.update(cx, |f, cx| f.reveal(path, line, cx));
        }
    }

    fn focus(&self, view: &AnyView, window: &mut Window, cx: &mut App) -> bool {
        let handle = if let Ok(v) = view.clone().downcast::<FilesView>() {
            v.focus_handle(cx)
        } else if let Ok(v) = view.clone().downcast::<ChangesView>() {
            v.focus_handle(cx)
        } else {
            return false;
        };
        window.focus(&handle, cx);
        true
    }
}
