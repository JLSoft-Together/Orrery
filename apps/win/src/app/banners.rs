use super::root::Root;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, ButtonSize, TextInput};
use crate::ui::tokens::Space;
use crate::vm::away::AwaySession;
use crate::vm::dto_marks::PortConflict;
use crate::vm::status::Status;
use crate::vm::tree::session_title;
use gpui::{AnyElement, Context, Entity, IntoElement, KeyDownEvent, MouseButton, SharedString, div, prelude::*};

pub const CONFLICT_SHOW_MS: i64 = 15 * 60_000;

fn session_chip(prefix: &'static str, i: usize, s: &AwaySession, cx: &mut Context<Root>) -> AnyElement {
    let id = s.id.clone();
    kit::chip((prefix, i), Some(s.status.icon()), SharedString::from(crate::vm::share::name(cx, &s.title)), cx)
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| this.run(super::commands::Command::OpenSession(id.clone()), window, cx)))
        .into_any_element()
}

impl Root {
    pub fn live_conflicts(&self, cx: &Context<Self>) -> Vec<PortConflict> {
        let now = jiff::Timestamp::now().as_millisecond();
        let vm = self.vm.read(cx);
        vm.state.conflicts.iter().filter(|c| now - (c.at as i64) < CONFLICT_SHOW_MS && !self.dismissed_conflicts.contains(&c.key())).cloned().collect()
    }

    pub fn live_conflict(&self, cx: &Context<Self>) -> Option<PortConflict> {
        self.live_conflicts(cx).into_iter().next()
    }

    pub fn dismiss_all_conflicts(&mut self, cx: &mut Context<Self>) {
        let keys: Vec<String> = self.live_conflicts(cx).iter().map(|c| c.key()).collect();
        self.dismissed_conflicts.extend(keys);
        cx.notify();
    }

    pub fn dismiss_conflict(&mut self, key: &str, cx: &mut Context<Self>) {
        self.dismissed_conflicts.insert(key.to_owned());
        cx.notify();
    }

    fn away_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.away_summary.clone()?;
        let mut row = kit::banner(Icon::Clock, Status::Idle, cx).child(kit::strong(t_args(cx, "away.title", &[("minutes", s.minutes.to_string())]), kit::Tone::Primary, cx));
        if !s.waiting.is_empty() {
            row = row.child(kit::status_label(Status::Waiting, t_args(cx, "away.waiting", &[("count", s.waiting.len().to_string())]), cx));
            for (i, w) in s.waiting.iter().enumerate() {
                row = row.child(session_chip("away-w", i, w, cx));
            }
        }
        if !s.done.is_empty() {
            row = row.child(kit::status_label(Status::Done, t_args(cx, "away.done", &[("count", s.done.len().to_string())]), cx));
            for (i, d) in s.done.iter().enumerate() {
                row = row.child(session_chip("away-d", i, d, cx));
            }
        }
        let facts = t_args(
            cx,
            "away.facts",
            &[("started", s.started.to_string()), ("ended", s.ended.to_string()), ("agents", s.agents_done.to_string()), ("failed", s.agents_failed.to_string())],
        );
        row = row.child(kit::caption(facts, cx).flex_1().min_w_0().truncate());
        let close = kit::icon_button("away-close", Icon::Close, cx).tooltip(kit::tip(t(cx, "away.dismiss"))).on_click(cx.listener(|this, _, _, cx| this.dismiss_away(cx)));
        Some(row.flex_wrap().child(close).into_any_element())
    }

    fn port_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let all = self.live_conflicts(cx);
        let more = all.len().saturating_sub(1);
        let c = all.into_iter().next()?;
        let vm = self.vm.read(cx);
        let title_of = |id: &str| crate::vm::share::name(cx, &vm.state.terminal(id).map(session_title).unwrap_or_else(|| id.to_owned()));
        let text = match &c.holder {
            Some(h) => {
                let by = match &h.session_id {
                    Some(sid) => t_args(cx, "port.bySession", &[("name", h.name.clone()), ("pid", h.pid.to_string()), ("session", title_of(sid))]),
                    None => t_args(cx, "port.byProcess", &[("name", h.name.clone()), ("pid", h.pid.to_string())]),
                };
                t_args(cx, "port.held", &[("port", c.port.to_string()), ("session", title_of(&c.session_id)), ("by", by.to_string())])
            }
            None => t_args(cx, "port.busy", &[("port", c.port.to_string()), ("session", title_of(&c.session_id))]),
        };
        let (open, key) = (c.session_id.clone(), c.key());
        let row = kit::banner(Icon::Link, Status::Error, cx)
            .child(div().flex_1().min_w_0().child(kit::truncate(text)))
            .when(more > 0, |d| {
                d.child(
                    kit::button_sized("port-more", None, t_args(cx, "banner.more", &[("count", more.to_string())]), ButtonKind::Ghost, ButtonSize::Xs, true, cx)
                        .tooltip(kit::tip(t(cx, "banner.dismissAll")))
                        .on_click(cx.listener(|this, _, _, cx| this.dismiss_all_conflicts(cx))),
                )
            })
            .child(
                kit::button_sized("port-open", Some(Icon::Terminal), t(cx, "port.open"), ButtonKind::Secondary, ButtonSize::Xs, true, cx)
                    .on_click(cx.listener(move |this, _, window, cx| this.run(super::commands::Command::OpenSession(open.clone()), window, cx))),
            )
            .child(
                kit::button_sized("port-dismiss", None, t(cx, "port.dismiss"), ButtonKind::Ghost, ButtonSize::Xs, true, cx).debug_selector(|| "banner.dismiss".into()).on_click(cx.listener(move |this, _, _, cx| this.dismiss_conflict(&key, cx))),
            );
        Some(row.into_any_element())
    }

    fn share_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !crate::vm::share::is_on(cx) {
            return None;
        }
        let row = kit::banner(Icon::Shield, Status::Waiting, cx)
            .debug_selector(|| "banner.share".into())
            .child(kit::strong(t(cx, "share.bar.title"), kit::Tone::Primary, cx))
            .child(div().flex_1().min_w_0().child(kit::truncate(t(cx, "share.bar.hint"))))
            .child(
                kit::button_sized("share-off", None, t(cx, "share.bar.off"), ButtonKind::Ghost, ButtonSize::Xs, true, cx)
                    .debug_selector(|| "banner.share.off".into())
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_share(cx))),
            );
        Some(row.into_any_element())
    }

    pub(super) fn banners(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mut list: Vec<AnyElement> = [self.share_banner(cx), self.draft_banner(cx), self.away_banner(cx), self.port_banner(cx)].into_iter().flatten().collect();
        list.extend(self.adopt_banners(cx));
        if list.is_empty() {
            return None;
        }
        Some(div().debug_selector(|| "shell-banners".into()).flex().flex_none().flex_col().gap(Space::XS).px(Space::MD).pt(Space::MD).children(list).into_any_element())
    }
}

pub fn save_layout_dialog(input: &Entity<TextInput>, cx: &mut Context<Root>) -> AnyElement {
    let footer = kit::button_row()
        .child(div().flex_1())
        .child(
            kit::button("layout-cancel", None, t(cx, "rail.close.cancel"), ButtonKind::Secondary, true, cx)
                .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
        )
        .child(
            kit::button("layout-save", Some(Icon::Layout), t(cx, "layout.save"), ButtonKind::Primary, true, cx)
                .on_click(cx.listener(|this, _, window, cx| this.commit_save_layout(window, cx))),
        );
    let body = kit::field_group(t(cx, "layout.name"), input.clone(), cx);
    kit::dialog(Icon::Layout, t(cx, "layout.saveTitle"), body, footer, cx)
        .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| match ev.keystroke.key.as_str() {
            "enter" => this.commit_save_layout(window, cx),
            "escape" => this.close_overlay(window, cx),
            _ => {}
        }))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .into_any_element()
}

pub fn delete_layout_dialog(name: &str, cx: &mut Context<Root>) -> AnyElement {
    let footer = kit::button_row()
        .child(kit::caption(t(cx, "layout.deleteBody"), cx).flex_1())
        .child(
            kit::button("layout-del-cancel", None, t(cx, "rail.close.cancel"), ButtonKind::Secondary, true, cx)
                .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
        )
        .child(
            kit::button("layout-del-ok", Some(Icon::Trash), t(cx, "layout.delete"), ButtonKind::Danger, true, cx)
                .on_click(cx.listener(|this, _, window, cx| this.confirm_delete_layout(window, cx))),
        );
    kit::dialog(Icon::Trash, t_args(cx, "layout.deleteTitle", &[("name", name.to_owned())]), kit::code_block(SharedString::from(name.to_owned()), cx), footer, cx)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .into_any_element()
}
