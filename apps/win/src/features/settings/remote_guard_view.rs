use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::parts::SettingsPage as Page;
use crate::vm::remote_guard::{self as rg, CidrError};
use crate::vm::remote_model::{GUARD, STATUS};
use crate::vm::status::Status;
use gpui::{Context, Div, Entity, SharedString, Window, div, prelude::*};

const RELOAD: &[&str] = &[GUARD, STATUS];

fn err_line(err: Option<CidrError>, cx: &mut Context<SettingsView>) -> Option<Div> {
    let e = err?;
    Some(div().child(kit::status_label(Status::Error, t(cx, e.key()), cx)))
}

impl SettingsView {
    pub fn trusted_list(&self) -> Vec<String> {
        self.value(GUARD).map(rg::trusted).unwrap_or_default()
    }

    fn take_typed(input: &Entity<kit::TextInput>, cx: &mut Context<Self>) -> String {
        input.read(cx).text().to_owned()
    }

    pub fn trust_add_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = Self::take_typed(&self.remote_tools.trust, cx);
        let (c, args) = match rg::trust_add(&self.trusted_list(), &typed) {
            Ok(v) => v,
            Err(e) => {
                self.remote_tools.trust_err = Some(e);
                cx.notify();
                return;
            }
        };
        self.remote_tools.trust_err = None;
        let title = t_args(cx, "remote.trust.addTitle", &[("cidr", c)]);
        let (body, ok) = (t(cx, "remote.trust.addBody"), t(cx, "remote.trust.add"));
        self.confirm(window, cx, title, body, ok, move |this, cx| {
            this.remote_tools.trust.update(cx, |i, cx| i.clear(cx));
            this.remote_do(GUARD, args, RELOAD, cx, |_, _, _| {});
        });
    }

    pub fn trust_remove(&mut self, key: &str, cx: &mut Context<Self>) {
        let args = rg::trust_remove(key);
        self.remote_do(GUARD, args, RELOAD, cx, |_, _, _| {});
    }

    pub fn set_block_ttl(&mut self, i: usize, cx: &mut Context<Self>) {
        self.remote_tools.ttl = i.min(rg::BLOCK_TTLS.len() - 1);
        cx.notify();
    }

    pub fn block_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = Self::take_typed(&self.remote_tools.block, cx);
        let ttl = self.remote_tools.ttl();
        let (c, args) = match rg::block_args(&typed, ttl) {
            Ok(v) => v,
            Err(e) => {
                self.remote_tools.block_err = Some(e);
                cx.notify();
                return;
            }
        };
        self.remote_tools.block_err = None;
        let title = t_args(cx, "remote.manual.title", &[("cidr", c)]);
        let body = t_args(cx, "remote.manual.body", &[("ttl", t(cx, rg::ttl_key(ttl)).to_string())]);
        let ok = t(cx, "remote.manual.ok");
        self.confirm(window, cx, title, body, ok, move |this, cx| {
            this.remote_tools.block.update(cx, |i, cx| i.clear(cx));
            this.remote_do(GUARD, args, RELOAD, cx, |_, _, _| {});
        });
    }

    fn trust_rows(&self, list: &[String], cx: &mut Context<Self>) -> Div {
        let mut card = super::look::card(cx);
        if list.is_empty() {
            return card.child(div().min_h(Page::ROW_MIN_H).py(Page::ROW_PAD_Y).flex().items_center().child(kit::caption(t(cx, "remote.trust.empty"), cx)));
        }
        let idle = !self.remote_busy();
        for (i, c) in list.iter().enumerate() {
            let key = c.clone();
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .min_h(Page::ROW_MIN_H)
                    .py(Page::ROW_PAD_Y)
                    .when(i > 0, |d| d.border_t_1().border_color(theme(cx).line))
                    .child(kit::icon(Icon::Shield, Tone::Secondary, cx))
                    .child(div().flex_1().min_w_0().child(kit::mono(SharedString::from(c.clone()), Tone::Primary, cx)))
                    .child(kit::button(("w10-trust-del", i), Some(Icon::Trash), t(cx, "remote.trust.remove"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(move |this, _, _, cx| this.trust_remove(&key, cx)))),
            );
        }
        card
    }

    fn ttl_picker(&self, cx: &mut Context<Self>) -> Div {
        let mut seg = kit::segmented(cx);
        for (i, ttl) in rg::BLOCK_TTLS.into_iter().enumerate() {
            let on = self.remote_tools.ttl == i;
            let mut s = kit::segment(("w10-block-ttl", i), t(cx, rg::ttl_key(ttl)), on, cx);
            if !on {
                s = s.on_click(cx.listener(move |this, _, _, cx| this.set_block_ttl(i, cx)));
            }
            seg = seg.child(s);
        }
        seg
    }

    pub(super) fn remote_guard_rules(&self, cx: &mut Context<Self>) -> Div {
        let col = super::look::group(t(cx, "remote.trust.title"), cx);
        let load = self.data(GUARD).clone();
        if let Some(s) = super::data::state_line(&load, cx) {
            return col.child(s);
        }
        let list = self.value(GUARD).map(rg::trusted).unwrap_or_default();
        let idle = !self.remote_busy();
        let add = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(div().flex_1().min_w_0().child(self.remote_tools.trust.clone()))
            .child(kit::button("w10-trust-add", Some(Icon::Plus), t(cx, "remote.trust.add"), ButtonKind::Secondary, idle && list.len() < rg::RULES_MAX, cx).on_click(cx.listener(|this, _, window, cx| this.trust_add_typed(window, cx))));
        let block = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::MD)
            .child(div().flex_1().min_w_0().child(self.remote_tools.block.clone()))
            .child(self.ttl_picker(cx))
            .child(kit::button("w10-block-add", Some(Icon::Shield), t(cx, "remote.manual.button"), ButtonKind::Danger, idle, cx).on_click(cx.listener(|this, _, window, cx| this.block_typed(window, cx))));
        let col = col
            .child(self.trust_rows(&list, cx))
            .child(add)
            .children(err_line(self.remote_tools.trust_err, cx))
            .child(kit::caption(t(cx, "remote.trust.note"), cx))
            .child(kit::caption(t(cx, "remote.manual.label"), cx))
            .child(block)
            .children(err_line(self.remote_tools.block_err, cx))
            .child(kit::caption(t(cx, "remote.manual.note"), cx));
        self.flash_row("remoteTrust", col, cx)
    }
}
