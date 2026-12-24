use super::view::{LogView, Menu};
use crate::ui::i18n::t;
use crate::ui::kit;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};

impl LogView {
    pub(super) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.menu.clone()?;
        match menu {
            Menu::Row { at, ix } => {
                let item = |id: &'static str, key: &str, cx: &mut Context<Self>, f: fn(&mut LogView, usize, &mut Context<LogView>)| {
                    kit::menu_item(id, false, cx).child(kit::body(t(cx, key), cx)).on_click(cx.listener(move |this, _, _, cx| f(this, ix, cx)))
                };
                let body = div()
                    .flex()
                    .flex_col()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.menu = None;
                        cx.notify();
                    }))
                    .child(item("log-m-hash", "log.menu.copyHash", cx, |v, i, cx| v.copy_hash(Some(i), cx)))
                    .child(item("log-m-msg", "log.menu.copyMessage", cx, |v, i, cx| v.copy_message(i, cx)))
                    .child(item("log-m-diff", "log.menu.showDiff", cx, |v, i, cx| v.show_diff(i, cx)));
                Some(kit::context_menu(at, body, cx))
            }
            Menu::Branch => {
                let mut pop = kit::popover(cx).absolute().top(Size::PANE_HEAD + Size::CONTROL).left(Space::XL).w(Size::MENU_W).max_h(Size::PALETTE_LIST).overflow_hidden();
                pop = pop.child(kit::menu_item("log-b-all", self.state.filters.branch.is_none(), cx).child(kit::body(t(cx, "log.filter.branch.all"), cx)).on_click(cx.listener(|this, _, _, cx| this.set_branch(None, cx))));
                let mut refs: Vec<(String, String)> = Vec::new();
                if let Some(r) = &self.state.refs {
                    refs.extend(r.local.iter().map(|l| (l.reference.clone(), l.name.clone())));
                    refs.extend(r.remotes.iter().flat_map(|g| g.refs.iter().map(|x| (x.reference.clone(), x.name.clone()))));
                    refs.extend(r.tags.iter().map(|x| (x.reference.clone(), x.name.clone())));
                }
                for (i, (full, name)) in refs.into_iter().enumerate().take(200) {
                    let sel = self.state.filters.branch.as_deref() == Some(full.as_str());
                    pop = pop.child(kit::menu_item(("log-b", i), sel, cx).child(kit::truncate(SharedString::from(name))).on_click(cx.listener(move |this, _, _, cx| this.set_branch(Some(full.clone()), cx))));
                }
                Some(pop.into_any_element())
            }
            Menu::User => {
                let mut pop = kit::popover(cx).absolute().top(Size::PANE_HEAD + Size::CONTROL).left(Space::XL).w(Size::MENU_W).max_h(Size::PALETTE_LIST).overflow_hidden();
                pop = pop.child(kit::menu_item("log-u-all", self.state.filters.author.is_none(), cx).child(kit::body(t(cx, "log.filter.user.all"), cx)).on_click(cx.listener(|this, _, _, cx| this.set_user(None, cx))));
                for (i, name) in self.state.authors().into_iter().enumerate().take(200) {
                    let sel = self.state.filters.author.as_deref() == Some(name.as_str());
                    let n = name.clone();
                    pop = pop.child(kit::menu_item(("log-u", i), sel, cx).child(kit::truncate(SharedString::from(name))).on_click(cx.listener(move |this, _, _, cx| this.set_user(Some(n.clone()), cx))));
                }
                Some(pop.into_any_element())
            }
        }
    }
}
