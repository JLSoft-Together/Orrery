use crate::app::root::Root;
use crate::features::changes::{ChangesDeps, ChangesView};
use crate::features::files::FilesView;
use crate::features::gitlog::{LogDeps, LogView};
use crate::features::workspace::ToolPanes;
use crate::features::workspace::layout::ToolTab;
use crate::vm::comments::CommentTarget;
use crate::vm::machines::SessionRef;
use crate::vm::model::VmModel;
use crate::vm::services::Services;
use crate::vm::tree::{project_name, session_title};
use gpui::{AnyView, AnyWindowHandle, App, AppContext, Entity, Focusable, WeakEntity, Window};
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
        .filter(|t| t.ended_at.is_none() && t.cwd.as_deref().is_some_and(|c| related(c, repo)))
        .map(|t| CommentTarget {
            session: SessionRef::new(&vm.local.id, &t.id),
            title: format!("{} / {}", t.cwd.as_deref().map(project_name).unwrap_or_default(), session_title(t)),
        })
        .collect()
}

pub fn source_at(repo: &str, rel: &str) -> Option<(String, String)> {
    Path::new(repo)
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .map(|dir| (dir, dir.join(rel)))
        .filter(|(_, file)| file.is_file())
        .map(|(dir, file)| (dir.to_string_lossy().into_owned(), file.to_string_lossy().into_owned()))
}

fn open_source(handle: AnyWindowHandle) -> crate::features::changes::OpenSourceFn {
    Rc::new(move |repo: &str, path: &str, line: usize, cx: &mut App| {
        let Some(root) = handle.downcast::<Root>() else { return };
        let (repo, path) = (repo.to_owned(), path.to_owned());
        let task = cx.background_spawn(async move { source_at(&repo, &path) });
        cx.spawn(async move |cx| {
            if let Some((dir, file)) = task.await {
                let line = u32::try_from(line).ok();
                let _ = root.update(cx, |r, window, cx| r.open_source(&dir, &file, line, window, cx));
            } else {
                let _ = root.update(cx, |r, _, cx| {
                    let text = crate::ui::i18n::t(cx, "files.gone").to_string();
                    r.note_toast(text, cx);
                });
            }
        })
        .detach();
    })
}

fn open_review(handle: AnyWindowHandle) -> crate::features::changes::OpenLogFn {
    Rc::new(move |repo: &str, cx: &mut App| {
        let repo = repo.to_owned();
        cx.defer(move |cx| {
            if let Some(root) = handle.downcast::<super::root::Root>() {
                let _ = root.update(cx, |r, window, cx| r.review_repo(repo, window, cx));
            }
        });
    })
}

fn open_log(handle: AnyWindowHandle) -> crate::features::changes::OpenLogFn {
    Rc::new(move |repo: &str, cx: &mut App| {
        let Some(root) = handle.downcast::<Root>() else { return };
        let repo = repo.to_owned();
        cx.spawn(async move |cx| {
            let _ = root.update(cx, |r, window, cx| r.open_log(&repo, window, cx));
        })
        .detach();
    })
}

fn open_commit(handle: AnyWindowHandle) -> crate::features::files::filehist::OpenCommitFn {
    Rc::new(move |repo: &str, hash: &str, cx: &mut App| {
        let Some(root) = handle.downcast::<Root>() else { return };
        let (repo, hash) = (repo.to_owned(), hash.to_owned());
        cx.spawn(async move |cx| {
            let _ = root.update(cx, |r, window, cx| r.open_commit_at(&repo, &hash, window, cx));
        })
        .detach();
    })
}

fn open_notice(handle: AnyWindowHandle) -> crate::features::files::filehist::NoticeFn {
    Rc::new(move |text: String, cx: &mut App| {
        let Some(root) = handle.downcast::<Root>() else { return };
        cx.spawn(async move |cx| {
            let _ = root.update(cx, |r, _, cx| r.note_toast(text, cx));
        })
        .detach();
    })
}

fn open_log_push(handle: AnyWindowHandle) -> crate::features::changes::OpenLogFn {
    Rc::new(move |repo: &str, cx: &mut App| {
        let Some(root) = handle.downcast::<Root>() else { return };
        let repo = repo.to_owned();
        cx.spawn(async move |cx| {
            let _ = root.update(cx, |r, window, cx| r.open_log_push(&repo, window, cx));
        })
        .detach();
    })
}

impl AppToolPanes {
    fn changes_deps(&self, repo: &str) -> ChangesDeps {
        let (vm, repo) = (self.vm.clone(), repo.to_owned());
        let targets = Rc::new(move |cx: &App| {
            let mut list = vm.upgrade().map(|vm: Entity<VmModel>| comment_targets(vm.read(cx), &repo)).unwrap_or_default();
            for target in &mut list {
                target.title = crate::vm::share::name(cx, &target.title);
            }
            list
        });
        ChangesDeps { git: self.services.git.clone(), watcher: self.services.watcher.clone(), input: self.services.input.clone(), notes: self.services.notes.clone(), targets }
    }
}

impl ToolPanes for AppToolPanes {
    fn create(&self, tool: &ToolTab, window: &mut Window, cx: &mut App) -> AnyView {
        match tool {
            ToolTab::Changes { repo } => {
                let (repo, deps) = (repo.clone(), self.changes_deps(repo));
                let repo_key = repo.clone();
                let vm_weak = self.vm.clone();
                let open = open_source(window.window_handle());
                let log = open_log(window.window_handle());
                let push = open_log_push(window.window_handle());
                let review = open_review(window.window_handle());
                cx.new(|cx| {
                    let mut v = ChangesView::new(repo, deps, cx);
                    v.set_open_source(open);
                    v.set_open_log(log);
                    v.set_open_push(push);
                    v.set_review(review, crate::features::changes::system_codex_probe(), cx);
                    let parts = crate::app::git_header::parts(&repo_key, crate::app::git_header::activity_fn(vm_weak), cx);
                    v.set_header(parts);
                    v
                })
                .into()
            }
            ToolTab::Files { root } => {
                let (root, files, find) = (root.clone(), self.services.files.clone(), self.services.find.clone());
                let wanted = root.clone();
                let commit = open_commit(window.window_handle());
                let (notice, watcher) = (open_notice(window.window_handle()), self.services.watcher.clone());
                let view = cx.new(|cx| {
                    let mut v = FilesView::new(root, files, cx);
                    v.set_open_commit(commit);
                    v.set_notice(notice);
                    v.set_repo_watcher(watcher);
                    v.set_find_source(find, cx);
                    v
                });
                crate::features::files::registry::register(&view, cx);
                if crate::features::files::registry::take_wanted(&wanted, cx) {
                    view.update(cx, |f, cx| f.set_tab(crate::vm::explorer_tabs::ExplorerTab::Search, cx));
                    let h = view.read(cx).search_focus_handle(cx);
                    window.focus(&h, cx);
                }
                view.into()
            }
            ToolTab::Log { repo } => {
                let (repo, deps) = (repo.clone(), LogDeps { src: self.services.git_log.clone(), watcher: self.services.watcher.clone() });
                cx.new(|cx| {
                    let mut v = LogView::new(repo, deps, cx);
                    v.set_manage_accounts(std::rc::Rc::new(|cx| super::settings_win::open_settings(cx, crate::features::settings::SettingsPage::Integrations)));
                    v
                })
                .into()
            }
        }
    }

    fn reveal(&self, view: &AnyView, path: &str, line: Option<u32>, _: &mut Window, cx: &mut App) {
        if let Ok(files) = view.clone().downcast::<FilesView>() {
            files.update(cx, |f, cx| f.reveal(path, line, cx));
        }
    }

    fn unsaved(&self, view: &AnyView, cx: &App) -> bool {
        view.clone().downcast::<FilesView>().is_ok_and(|f| f.read(cx).is_dirty())
    }

    fn request_close(&self, view: &AnyView, done: Box<dyn FnOnce(&mut App)>, cx: &mut App) {
        match view.clone().downcast::<FilesView>() {
            Ok(files) => files.update(cx, |f, cx| f.request_close(done, cx)),
            Err(_) => done(cx),
        }
    }

    fn location(&self, view: &AnyView, cx: &App) -> Option<(String, Option<u32>)> {
        let files = view.clone().downcast::<FilesView>().ok()?;
        let f = files.read(cx);
        Some((f.open_path()?.to_owned(), f.target_line().and_then(|l| u32::try_from(l + 1).ok())))
    }

    fn focus(&self, view: &AnyView, window: &mut Window, cx: &mut App) -> bool {
        let handle = if let Ok(v) = view.clone().downcast::<FilesView>() {
            v.focus_handle(cx)
        } else if let Ok(v) = view.clone().downcast::<ChangesView>() {
            v.focus_handle(cx)
        } else if let Ok(v) = view.clone().downcast::<LogView>() {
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
    fn source_paths_resolve_from_the_repo_top_and_skip_missing_files() {
        let top = std::env::temp_dir().join(format!("orrery-src-{}", std::process::id()));
        std::fs::create_dir_all(top.join(".git")).expect("git dir");
        std::fs::create_dir_all(top.join("src")).expect("src dir");
        std::fs::write(top.join("src").join("a.rs"), "x").expect("file");
        let sub = top.join("src").to_string_lossy().into_owned();
        let (dir, file) = source_at(&sub, "src/a.rs").expect("found");
        assert_eq!(Path::new(&dir), top);
        assert!(Path::new(&file).is_file());
        assert_eq!(source_at(&sub, "src/gone.rs"), None);
        let _ = std::fs::remove_dir_all(top);
    }

    #[test]
    fn related_paths_either_direction() {
        assert!(related("/r/app/src", "/r/app"));
        assert!(related("/r/app", "/r/app/src"));
        assert!(!related("/r/app2", "/r/app"));
    }

    #[test]
    fn comments_can_go_to_live_sessions_even_without_a_provider() {
        let term = |id: &str, provider: Option<&str>, ended: bool| crate::vm::dto::Terminal {
            id: id.into(),
            provider: provider.map(Into::into),
            cwd: Some("/r/app".into()),
            ended_at: ended.then(|| "2026-12-29T16:53:55Z".into()),
            ..Default::default()
        };
        let mut vm = VmModel::empty();
        vm.state.terminals.extend([term("claude", None, false), term("codex", Some("codex"), false), term("gone", None, true), term("old", Some("codex"), true)]);
        let want: Vec<SessionRef> = ["claude", "codex"].map(|id| SessionRef::new(&vm.local.id, id)).into();
        assert_eq!(comment_targets(&vm, "/r/app").into_iter().map(|t| t.session).collect::<Vec<_>>(), want);
        assert!(comment_targets(&vm, "/r/other").is_empty());
    }
}
