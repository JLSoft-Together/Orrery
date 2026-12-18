use super::root::{Page, Root};
use crate::features::workspace::{SideRightView, SideTab};
use crate::ui::tokens::shell::AppRail;
use gpui::{AnyElement, Context, Entity, IntoElement, Window};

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

    pub(super) fn side_right_slot(&mut self, hide_rail: bool, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let row = if self.page == Page::Workspace && !hide_rail {
            let rail = f32::from(self.rail.read(cx).width());
            Some(f32::from(window.viewport_size().width) - f32::from(AppRail::W) - rail)
        } else {
            None
        };
        let shown = self.side_right.update(cx, |s, _| match row {
            Some(row) => s.place(row),
            None => s.place(f32::NEG_INFINITY),
        });
        shown.map(|_| self.side_right.clone().into_any_element())
    }
}
