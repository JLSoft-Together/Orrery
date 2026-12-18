use super::root::{Page, Root};
use crate::features::changes::{ChangesView, OpenDiffFn};
use crate::features::gitlog::{LogView, OpenCommitFn};
use crate::features::workspace::layout::ToolTab;
use crate::features::workspace::{SideRightView, SideTab};
use crate::ui::tokens::shell::AppRail;
use crate::window::chrome::own_titlebar;
use gpui::{AnyElement, AnyView, App, Context, Entity, IntoElement, WeakEntity, Window};
use std::rc::Rc;

fn adopt(root: WeakEntity<Root>, tab: SideTab, view: &AnyView, cx: &mut App) {
    match tab {
        SideTab::Changes => {
            let Ok(v) = view.clone().downcast::<ChangesView>() else { return };
            let open: OpenDiffFn = Rc::new(move |repo: &str, path: &str, window: &mut Window, cx: &mut App| {
                let _ = root.update(cx, |r, cx| r.open_changes_at(repo, path, window, cx));
            });
            v.update(cx, |v, cx| v.set_compact(open, cx));
        }
        SideTab::Log => {
            let Ok(v) = view.clone().downcast::<LogView>() else { return };
            let open: OpenCommitFn = Rc::new(move |repo: &str, hash: &str, window: &mut Window, cx: &mut App| {
                let _ = root.update(cx, |r, cx| r.open_commit_at(repo, hash, window, cx));
            });
            v.update(cx, |v, cx| v.set_compact(open, cx));
        }
        SideTab::Files => {}
    }
}

impl Root {
    pub fn side_right(&self) -> &Entity<SideRightView> {
        &self.side_right
    }

    pub fn toggle_side_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Workspace {
            self.show_page(Page::Workspace, window, cx);
            self.side_right.update(cx, |s, cx| s.set_open(true, cx));
        } else {
            self.side_right.update(cx, |s, cx| s.toggle(cx));
        }
        cx.notify();
    }

    pub fn show_side_right(&mut self, tab: SideTab, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.side_right.update(cx, |s, cx| {
            s.set_tab(tab, cx);
            s.set_open(true, cx);
        });
        cx.notify();
    }

    pub fn open_changes_at(&mut self, repo: &str, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        crate::features::changes::wanted::want_file(repo, path, cx);
        self.show_page(Page::Workspace, window, cx);
        let tool = ToolTab::Changes { repo: repo.to_owned() };
        self.workspace().clone().update(cx, |w, cx| w.open_tool(tool, window, cx));
    }

    pub fn open_commit_at(&mut self, repo: &str, hash: &str, window: &mut Window, cx: &mut Context<Self>) {
        crate::features::gitlog::want_commit(repo, hash, cx);
        self.open_log(repo, window, cx);
    }

    pub(super) fn side_right_slot(&mut self, hide_rail: bool, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.side_right.read(cx).has_adopt() {
            let root = cx.entity().downgrade();
            self.side_right.update(cx, |s, _| s.set_adopt(Rc::new(move |tab: SideTab, view: &AnyView, _: &mut Window, cx: &mut App| adopt(root.clone(), tab, view, cx))));
        }
        let row = if self.page == Page::Workspace && !hide_rail {
            let rail = f32::from(self.rail.read(cx).width());
            Some(f32::from(window.viewport_size().width) - f32::from(AppRail::W) - rail)
        } else {
            None
        };
        let title = own_titlebar() && !window.is_fullscreen();
        let shown = self.side_right.update(cx, |s, _| s.place(row.unwrap_or(f32::NEG_INFINITY), title));
        shown.map(|_| self.side_right.clone().into_any_element())
    }
}
