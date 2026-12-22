use super::view::OrbitView;
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::machines::SessionRef;
use crate::vm::orbit::{OrbitSession, StatusFilter};
use crate::vm::orbit_lanes::{OrbitRow, agents_open};
use crate::vm::status::Status;
use crate::vm::tree::{Provider, age_label};
use gpui::{AnyElement, App, Context, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Render, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;

pub fn provider_icon(p: Provider) -> Icon {
    if p == Provider::Codex { Icon::Codex } else { Icon::Claude }
}

pub fn status_text(s: &OrbitSession, cx: &App) -> SharedString {
    match (s.status, s.tool.as_deref()) {
        (Status::Working, Some(tool)) => SharedString::from(tool.to_owned()),
        (st, _) => t(cx, st.key()),
    }
}

impl OrbitView {
    fn summary(&self, cx: &App) -> AnyElement {
        let c = &self.data.counts;
        let running = c.get(&StatusFilter::Running).copied().unwrap_or(0);
        let needs = c.get(&StatusFilter::Needs).copied().unwrap_or(0);
        let mut row = div().flex().items_center().gap(Space::MD).child(kit::status_label(Status::Working, t_args(cx, "orbit.running", &[("count", running.to_string())]), cx));
        row = if needs > 0 {
            row.child(kit::status_label(Status::Waiting, t_args(cx, "orbit.needs", &[("count", needs.to_string())]), cx))
        } else {
            row.child(kit::caption(t(cx, "orbit.noneWaiting"), cx))
        };
        row.into_any_element()
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut chips = div().flex().flex_wrap().items_center().gap(Space::SM);
        for f in StatusFilter::ALL {
            let n = self.data.counts.get(&f).copied().unwrap_or(0);
            chips = chips.child(
                kit::filter_chip(SharedString::from(format!("orbit-f-{}", f.key())), None, t(cx, f.key()), Some(n), self.filter.status == f, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_status_filter(f, cx))),
            );
        }
        let mut seg = kit::segmented(cx);
        for (p, key) in [(None, "orbit.provider.all"), (Some(Provider::Claude), "sbar.claude"), (Some(Provider::Codex), "sbar.codex")] {
            seg = seg.child(
                kit::segment(SharedString::from(format!("orbit-p-{key}")), t(cx, key), self.filter.provider == p, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_provider(p, cx))),
            );
        }
        let board = self.board_mode();
        let mut views = kit::segmented(cx)
            .child(kit::segment("orbit-v-list", t(cx, "orbit.view.list"), !board, cx).on_click(cx.listener(|this, _, _, cx| this.set_board_mode(false, cx))))
            .child(kit::segment("orbit-v-board", t(cx, "orbit.view.board"), board, cx).on_click(cx.listener(|this, _, _, cx| this.set_board_mode(true, cx))));
        if self.compact {
            views = kit::segmented(cx);
        }
        let density = kit::toggle_button("orbit-density", Icon::List, self.board_compact, cx)
            .tooltip(kit::tip(t(cx, "orbit.view.dense")))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_board_compact(cx)));
        let search = div().w(Size::FIND_W).flex_none().child(kit::field_box(cx).child(div().flex_1().min_w_0().child(self.search.clone())));
        if board {
            return div()
                .debug_selector(|| "orbit-toolbar".into())
                .flex()
                .flex_none()
                .flex_col()
                .gap(Space::MD)
                .px(Space::XXL)
                .py(Space::MD)
                .child(div().flex().flex_wrap().items_center().gap(Space::XL).child(search).child(seg).when(!self.compact, |d| d.child(views)))
                .child(chips.debug_selector(|| "orbit-chips".into()))
                .child(div().flex().flex_wrap().items_center().gap(Space::XL).child(self.group_controls(cx)).child(density));
        }
        div()
            .debug_selector(|| "orbit-toolbar".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XL)
            .px(Space::XXL)
            .py(Space::MD)
            .child(search)
            .child(chips.flex_1().min_w_0())
            .child(seg)
            .when(!self.compact, |d| d.child(views))
    }

    fn lane_row(&self, ix: usize, li: usize, cx: &mut Context<Self>) -> AnyElement {
        let l = &self.data.lanes[li];
        let place = match &l.machine_name {
            Some(m) => SharedString::from(crate::vm::share::name(cx, m)),
            None => t_args(cx, "pane.local", &[("os", os_name().into())]),
        };
        div()
            .id(("orbit-row", ix))
            .h(Size::ROW)
            .flex()
            .items_center()
            .gap(Space::MD)
            .px(Space::MD)
            .child(kit::icon(Icon::Folder, Tone::Secondary, cx))
            .child(kit::strong(SharedString::from(crate::vm::share::name(cx, &l.project)), Tone::Primary, cx).flex_none())
            .child(kit::tag(place, cx))
            .child(kit::caption(SharedString::from(crate::vm::share::name(cx, &l.path)), cx).flex_1().min_w_0().truncate())
            .when(l.running > 0, |d| d.child(kit::status_label(Status::Working, SharedString::from(l.running.to_string()), cx)))
            .when(l.needs > 0, |d| d.child(kit::status_label(Status::Waiting, t_args(cx, "orbit.needs", &[("count", l.needs.to_string())]), cx)))
            .child(kit::count(l.sessions.len(), cx))
            .into_any_element()
    }

    fn session_row(&self, ix: usize, si: usize, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.data.sessions[si];
        let r = SessionRef::new(&s.machine, &s.id);
        let sel = self.selected.as_ref() == Some(&r);
        let open = agents_open(s, &self.toggled);
        let id = s.id.clone();
        let mut fold = kit::fold_slot(("orbit-fold", ix));
        if !s.agents.is_empty() {
            fold = fold.cursor_pointer().child(kit::icon(if open { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx)).on_click(cx.listener(
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_agents(&id, cx);
                },
            ));
        }
        let title = self.card_title(&r, &s.title, cx);
        let (r2, r3) = (r.clone(), r.clone());
        let c = s.counts;
        kit::status_row(("orbit-row", ix), s.status, sel, cx)
            .pl(kit::indent(1))
            .on_click(cx.listener(move |this, _, _, cx| this.select(Some(r2.clone()), cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_menu(r3.clone(), ev.position, cx)))
            .child(fold)
            .child(div().w(Size::STATUS_W).flex_none().overflow_hidden().child(kit::status_label(s.status, status_text(s, cx), cx)))
            .child(kit::icon(provider_icon(s.provider), Tone::Tertiary, cx))
            .child(title.flex_1().min_w_0())
            .when(s.pinned, |d| d.child(kit::icon(Icon::Pin, Tone::Accent, cx)))
            .when_some(s.branch.as_deref().map(|b| crate::vm::share::name(cx, b)), |d, b| d.child(kit::tag(b, cx)))
            .when_some(s.model.clone(), |d, m| d.child(kit::tag(m, cx)))
            .when(c.total() > 0, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(Space::XXS)
                        .child(kit::icon(Icon::Agent, Tone::Tertiary, cx))
                        .child(kit::caption(SharedString::from(c.total().to_string()), cx)),
                )
            })
            .child(div().w(Size::STRIP_W).flex_none().child(kit::timeline_strip(&s.strip, false, cx)))
            .child(kit::caption(s.idle_secs.map(age_label).unwrap_or_default(), cx).w(Size::AGE).flex_none().text_right())
            .into_any_element()
    }

    fn agent_row(&self, ix: usize, si: usize, ai: usize, cx: &mut Context<Self>) -> AnyElement {
        let a = &self.data.sessions[si].agents[ai];
        kit::status_row(("orbit-row", ix), a.status, false, cx)
            .cursor_default()
            .pl(kit::indent(3 + a.depth))
            .text_size(Type::SM)
            .child(kit::status_label(a.status, t(cx, a.status.key()), cx).w(Size::STATUS_W))
            .child(kit::icon(Icon::Agent, Tone::Tertiary, cx))
            .child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &a.label))).flex_1().min_w_0())
            .when_some(a.kind.clone(), |d, k| d.child(kit::tag(k, cx)))
            .when_some(a.tool.clone(), |d, tool| d.child(kit::tag(tool, cx)))
            .into_any_element()
    }

    fn render_row(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        match self.data.rows[ix] {
            OrbitRow::Lane(li) => self.lane_row(ix, li, cx),
            OrbitRow::Session(si) => self.session_row(ix, si, cx),
            OrbitRow::Agent { session, agent } => self.agent_row(ix, session, agent, cx),
            OrbitRow::More { hidden, .. } => div()
                .id(("orbit-row", ix))
                .h(Size::ROW)
                .flex()
                .items_center()
                .pl(kit::indent(3))
                .child(kit::caption(t_args(cx, "orbit.moreAgents", &[("count", hidden.to_string())]), cx))
                .into_any_element(),
        }
    }

    fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let vm = self.vm.read(cx);
        if self.data.sessions.is_empty() {
            if !vm.received && matches!(vm.conn, crate::vm::source::Conn::Connecting) {
                return kit::shimmer(8, cx).p(Space::XL).into_any_element();
            }
            return kit::empty_state(Icon::Orbit, t(cx, "orbit.empty.title"), t(cx, "orbit.empty.body"), cx).into_any_element();
        }
        if self.data.rows.is_empty() {
            return kit::empty_state(Icon::Filter, t(cx, "orbit.noMatch.title"), t(cx, "orbit.noMatch.body"), cx).into_any_element();
        }
        uniform_list("orbit-list", self.data.rows.len(), cx.processor(|this, range: Range<usize>, _, cx| range.map(|ix| this.render_row(ix, cx)).collect::<Vec<_>>()))
            .flex_1()
            .px(Space::MD)
            .into_any_element()
    }
}

impl Render for OrbitView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_focus(window, cx);
        let mut header = kit::page_header(Icon::Orbit, t(cx, "orbit.title"), cx).debug_selector(|| "page.orbit.head".into()).child(div().flex_1()).child(self.summary(cx));
        if self.compact {
            header = header.child(
                kit::button("orbit-expand", Some(Icon::Expand), t(cx, "orbit.expand"), kit::ButtonKind::Secondary, true, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(super::view::OrbitEvent::ExitCompact))),
            );
        }
        let detail = self.detail_panel(cx);
        let stale = matches!(self.vm.read(cx).conn, crate::vm::source::Conn::Offline { .. }) && !self.data.sessions.is_empty();
        let main = if self.compact {
            self.compact_body(cx)
        } else if self.board_mode() {
            self.board_main(cx)
        } else {
            self.list(cx)
        };
        let banner = stale.then(|| kit::banner(Icon::Info, Status::Waiting, cx).mx(Space::MD).child(t(cx, "board.stale")));
        let main = div().flex_1().min_h_0().flex().flex_col().when(stale, |d| d.opacity(0.9)).children(banner).child(main);
        let body = div().flex_1().min_h_0().flex().child(div().flex_1().min_w_0().flex().flex_col().pt(Space::XS).child(main)).children(detail.filter(|_| !self.compact));
        let commands = if self.compact { None } else { self.command_panel(cx) };
        let layers = [self.menu_layer(cx), self.subagent_layer(cx), self.project_layer(cx), self.note_layer(cx), self.notice_layer(cx)];
        kit::canvas_fill(cx)
            .id("orbit")
            .debug_selector(|| "page.orbit".into())
            .key_context("Orbit")
            .track_focus(&self.focus)
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_menu(cx)))
            .child(header)
            .when(!self.compact, |d| d.child(self.toolbar(cx)))
            .child(kit::rule(cx))
            .child(body)
            .children(commands)
            .children(layers.into_iter().flatten())
    }
}

impl OrbitView {
    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.edit.is_some() {
            match ev.keystroke.key.as_str() {
                "enter" if self.edit_composing(cx) => return,
                "enter" => self.commit_edit(cx),
                "escape" => self.cancel_edit(cx),
                _ => return,
            }
            cx.stop_propagation();
            return;
        }
        let typing = gpui::Focusable::focus_handle(self.search.read(cx), cx).is_focused(window);
        match ev.keystroke.key.as_str() {
            "f2" if !typing && !self.compact => {
                let Some(r) = self.selected.clone() else { return };
                self.start_rename(r, cx);
            }
            "escape" if self.menu.is_some() || self.ui.subagents.is_some() || self.ui.project_menu.is_some() => self.close_menu(cx),
            "escape" if self.selected.is_some() => self.select(None, cx),
            "escape" if self.compact => cx.emit(super::view::OrbitEvent::ExitCompact),
            "`" if !typing && !ev.keystroke.modifiers.modified() => self.toggle_commands(cx),
            _ if !typing && self.board_key(ev, cx) => {}
            _ => return,
        }
        cx.stop_propagation();
    }
}
