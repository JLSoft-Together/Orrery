use crate::features::changes::{ChangesDeps, ChangesView};
use crate::features::files::FilesView;
use crate::features::workspace::ToolPanes;
use crate::features::workspace::layout::ToolTab;
use crate::vm::comments::CommentTarget;
use crate::vm::machines::SessionRef;
use crate::vm::model::VmModel;
use crate::vm::services::Services;
use crate::vm::tree::{project_name, session_title};
use gpui::{AnyView, App, AppContext, Entity, Focusable, WeakEntity, Window};
use std::path::Path;
use std::rc::Rc;

pub struct AppToolPanes {
    pub services: Services,
    pub vm: WeakEntity<VmModel>,
}

fn related(cwd: &str, repo: &str) -> bool {
    let (c, r) = (Path::new(cwd), Path::new(repo));
    c.starts_with(r) || r.starts_with(c)
}

pub fn comment_targets(vm: &VmModel, repo: &str) -> Vec<CommentTarget> {
    vm.state
        .terminals
        .iter()
        .filter(|t| t.provider.is_some() && t.cwd.as_deref().is_some_and(|c| related(c, repo)))
        .map(|t| CommentTarget {
            session: SessionRef::new(&vm.local.id, &t.id),
            title: format!("{} / {}", t.cwd.as_deref().map(project_name).unwrap_or_default(), session_title(t)),
        })
        .collect()
}

impl AppToolPanes {
    fn changes_deps(&self, repo: &str) -> ChangesDeps {
        let (vm, repo) = (self.vm.clone(), repo.to_owned());
        let targets = Rc::new(move |cx: &App| vm.upgrade().map(|vm: Entity<VmModel>| comment_targets(vm.read(cx), &repo)).unwrap_or_default());
        ChangesDeps { git: self.services.git.clone(), watcher: self.services.watcher.clone(), input: self.services.input.clone(), notes: self.services.notes.clone(), targets }
    }
}

impl ToolPanes for AppToolPanes {
    fn create(&self, tool: &ToolTab, _: &mut Window, cx: &mut App) -> AnyView {
        match tool {
            ToolTab::Changes { repo } => {
                let (repo, deps) = (repo.clone(), self.changes_deps(repo));
                cx.new(|cx| ChangesView::new(repo, deps, cx)).into()
            }
            ToolTab::Files { root } => {
                let (root, files) = (root.clone(), self.services.files.clone());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn related_paths_either_direction() {
        assert!(related("/r/app/src", "/r/app"));
        assert!(related("/r/app", "/r/app/src"));
        assert!(!related("/r/app2", "/r/app"));
    }
}
