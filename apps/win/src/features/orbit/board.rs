use super::board_model::{self, LaneRow};
use super::board_turn::Reveal;
use super::render::{provider_icon, status_text};
use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space, Type};
use crate::vm::board::BoardColumn;
use crate::vm::ctx_meter::MeterTone;
use crate::vm::machines::SessionRef;
use crate::vm::status::Status;
use crate::vm::tree::age_label;
use gpui::{AnyElement, Context, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, SharedString, div, prelude::*, uniform_list};
use std::ops::Range;

impl OrbitView {
    pub(super) fn row_h(&self) -> Pixels {
        if self.board_compact { Size::ROW } else { Size::BOARD_CARD - Space::XS }
    }

    fn meter_tone(t: MeterTone) -> Tone {
        match t {
            MeterTone::Ok => Tone::Accent,
            MeterTone::Warn => Tone::Status(Status::Waiting),
            MeterTone::Over => Tone::Status(Status::Error),
        }
    }

    fn subagent_button(&self, si: usize, key: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let s = &self.data.sessions[si];
        let n = board_model::dots(&s.counts);
        if n == 0 {
            return None;
        }
        let r = SessionRef::new(&s.machine, &s.id);
        let mut dots = div().flex().items_center().gap(Space::XXS);
        for a in s.agents.iter().take(n) {
            dots = dots.child(kit::dot(Tone::Status(a.status), cx));
        }
        let label = t_args(cx, "card.subagents", &[("count", s.agents.len().to_string())]);
        Some(
            div()
                .id(SharedString::from(format!("board-sub-{key}")))
                .flex()
                .flex_none()
                .items_center()
                .gap(Space::XS)
                .cursor_pointer()
                .tooltip(kit::tip(label))
                .child(dots)
                .child(kit::caption(SharedString::from(s.agents.len().to_string()), cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_subagents(r.clone(), cx);
                }))
                .into_any_element(),
        )
    }

    pub(super) fn track(&self, r: &SessionRef) -> gpui::Canvas<()> {
        let (map, key) = (self.ui.bounds.clone(), r.clone());
        gpui::canvas(
            move |b, _, _| {
                map.borrow_mut().insert(key, b);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    pub(super) fn board_card(&self, si: usize, key: &str, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.data.sessions[si];
        let r = SessionRef::new(&s.machine, &s.id);
        let sel = self.selected.as_ref() == Some(&r);
        let snoozed = self.data.snoozed.contains(&r);
        let title = self.card_title(&r, &s.title, cx);
        let th = theme(cx);
        let warn = crate::vm::prefs_store::try_get(cx).map_or(crate::vm::ctx_meter::CONTEXT_WARN_DEFAULT, |p| p.context_warn);
        let live = self.vm.read(cx).state_for(&r).map(|st| board_model::card_live(st, &s.id, warn)).unwrap_or_default();
        let (r1, r2, r3, r4, r5, r6) = (r.clone(), r.clone(), r.clone(), r.clone(), r.clone(), r);
        let age = kit::caption(s.idle_secs.map(age_label).unwrap_or_default(), cx).flex_none();
        let sk = board_model::skey(s);
        let id = SharedString::from(format!("board-{key}-{sk}"));
        let group = SharedString::from(format!("bc-{sk}"));
        let mut card = kit::status_row(id, s.status, sel, cx)
            .group(group.clone())
            .child(self.track(&r4))
            .on_click(cx.listener(move |this, _, _, cx| this.select(Some(r1.clone()), cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_menu_mouse(r2.clone(), ev.position, cx)));
        if !self.board_compact {
            card = card.on_hover(cx.listener(move |this, on: &bool, _, cx| this.card_hover(r5.clone(), *on, cx)));
        }
        let marks = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XS)
            .when(s.pinned, |d| d.child(kit::icon(Icon::Pin, Tone::Accent, cx)))
            .when(snoozed, |d| d.child(kit::icon(Icon::Snooze, Tone::Tertiary, cx)))
            .when(s.note.is_some(), |d| d.child(kit::icon(Icon::Comment, Tone::Tertiary, cx)));
        let more = kit::icon_button(SharedString::from(format!("board-more-{sk}")), Icon::More, cx)
            .tooltip(kit::tip(t(cx, "card.more")))
            .invisible()
            .group_hover(group, |st| st.visible())
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.open_menu_key(r3.clone(), cx);
            }));
        let more = if sel { more.visible() } else { more };
        let subs = self.subagent_button(si, key, cx);
        if self.board_compact {
            card = card.child(kit::status_icon(s.status, cx)).child(title.flex_1().min_w_0()).child(marks).children(subs).child(age).child(more);
            return card.into_any_element();
        }
        let line1 = div().flex().items_center().gap(Space::SM).min_w_0().child(kit::status_icon(s.status, cx)).child(title.flex_1().min_w_0()).child(marks).children(subs).child(more);
        let status: AnyElement = match live.file.clone() {
            Some(f) if s.status == Status::Working => div().flex().items_center().gap(Space::XS).child(kit::icon(Icon::File, Tone::Status(Status::Working), cx)).child(kit::truncate(SharedString::from(board_model::clip_status(&f))).text_color(th.ink_muted)).into_any_element(),
            _ => kit::status_label(s.status, SharedString::from(board_model::clip_status(&status_text(s, cx))), cx).into_any_element(),
        };
        let reveal = if self.is_revealed(&r6) { self.card_reveal(&r6, cx) } else { Reveal::Normal };
        let normal = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .min_w_0()
            .text_size(Type::SM)
            .child(kit::icon(provider_icon(s.provider), Tone::Tertiary, cx))
            .child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &s.project))).text_color(th.ink_faint))
            .child(div().max_w(Size::STATUS_W).overflow_hidden().child(status))
            .children(live.meter.map(|m| {
                let txt = board_model::meter_text(&m);
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(Space::XS)
                    .child(kit::meter(m.fill as f64 * 100.0, Self::meter_tone(m.tone), cx))
                    .children(txt.map(|x| kit::caption(SharedString::from(x), cx)))
            }))
            .child(div().flex_1())
            .child(age);
        let line2 = if matches!(reveal, Reveal::Normal) { normal.into_any_element() } else { self.reveal_line(&r6, reveal, &sk, cx) };
        card.h(self.row_h()).flex_col().items_stretch().justify_center().gap(Space::XS).py(Space::XS).child(line1).child(line2).into_any_element()
    }

    fn column_head(&self, c: BoardColumn, n: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let st = c.status();
        let collapse = n == 0 && self.open_columns.contains(&c);
        div()
            .h(Size::GROUP_HEAD)
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .child(kit::status_label(st, t(cx, c.key()), cx))
            .child(div().flex_1())
            .child(kit::count(n, cx))
            .when(collapse, |d| {
                d.child(
                    kit::icon_button(SharedString::from(format!("board-fold-{}", c.index())), Icon::ChevronRight, cx)
                        .tooltip(kit::tip(t(cx, "board.fold")))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_column(c, cx))),
                )
            })
    }

    fn column_strip(&self, c: BoardColumn, cx: &mut Context<Self>) -> AnyElement {
        let st = c.status();
        let th = theme(cx);
        let hover = th.hover;
        div()
            .id(SharedString::from(format!("board-strip-{}", c.index())))
            .w(Size::BOARD_STRIP)
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Space::SM)
            .py(Space::MD)
            .rounded(Radius::CONTROL)
            .border_1()
            .border_color(th.line)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .tooltip(kit::tip(t(cx, c.key())))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_column(c, cx)))
            .child(kit::status_icon(st, cx))
            .child(kit::count(0, cx))
            .into_any_element()
    }

    fn column(&self, c: BoardColumn, cx: &mut Context<Self>) -> AnyElement {
        let n = self.data.board.column(c).len();
        if n == 0 && !self.open_columns.contains(&c) {
            return self.column_strip(c, cx);
        }
        let th = theme(cx);
        let body: AnyElement = if n == 0 {
            kit::caption(t(cx, "orbit.board.empty"), cx).px(Space::MD).py(Space::SM).into_any_element()
        } else if c == BoardColumn::Done {
            self.done_list(cx)
        } else {
            uniform_list(
                SharedString::from(format!("board-col-{}", c.index())),
                n,
                cx.processor(move |this, range: Range<usize>, _, cx| {
                    range.filter_map(|i| this.data.board.column(c).get(i).copied()).map(|si| this.board_card(si, &c.index().to_string(), cx)).collect::<Vec<_>>()
                }),
            )
            .track_scroll(&self.ui.scrolls[c.index()])
            .flex_1()
            .into_any_element()
        };
        div()
            .flex_1()
            .min_w(Size::BOARD_COL_MIN)
            .h_full()
            .flex()
            .flex_col()
            .rounded(Radius::CONTROL)
            .border_1()
            .border_color(th.line)
            .bg(th.surface)
            .p(Space::XS)
            .child(self.column_head(c, n, cx))
            .child(body)
            .into_any_element()
    }

    fn lane_head(&self, li: usize, ended: bool, cx: &mut Context<Self>) -> AnyElement {
        let l = &self.data.bview.lanes[li];
        let th = theme(cx);
        let by_agent = l.agent.is_some();
        let name: SharedString = if ended {
            t(cx, "board.lane.ended")
        } else if by_agent {
            t(
                cx,
                match l.agent.as_deref() {
                    Some("claude") => "board.agent.claude",
                    Some("codex") => "board.agent.codex",
                    _ => "board.agent.other",
                },
            )
        } else if l.name.is_empty() {
            t(cx, "board.lane.none")
        } else {
            SharedString::from(crate::vm::share::name(cx, &l.name))
        };
        let ic = match (ended, l.agent.as_deref()) {
            (true, _) => Icon::Check,
            (_, Some("codex")) => Icon::Codex,
            (_, Some("claude")) => Icon::Claude,
            (_, Some(_)) => Icon::Agent,
            _ => Icon::Folder,
        };
        let count = if ended { l.ended.len() } else { l.active.len() };
        let warn = !ended && l.needs > 0;
        let mut head = div()
            .id(SharedString::from(format!("board-lane-{}-{}", li, ended)))
            .h(self.row_h())
            .flex()
            .flex_none()
            .items_end()
            .gap(Space::SM)
            .px(Space::MD)
            .pb(Space::XS)
            .child(kit::icon(ic, Tone::Secondary, cx))
            .child(kit::strong(name, if ended { Tone::Tertiary } else { Tone::Primary }, cx).flex_none())
            .child(kit::count(count, cx))
            .child(div().flex_1());
        if warn {
            head = head.child(kit::status_label(Status::Waiting, t_args(cx, "board.lane.needs", &[("count", l.needs.to_string())]), cx));
            head = head.border_l_2().border_color(Status::Waiting.color(th));
        }
        head.into_any_element()
    }

    fn lanes_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let n = self.data.bview.rows.len();
        if n == 0 {
            return kit::empty_state(Icon::Filter, t(cx, "orbit.noMatch.title"), t(cx, "orbit.noMatch.body"), cx).into_any_element();
        }
        let th = theme(cx);
        let list = uniform_list(
            "board-lanes",
            n,
            cx.processor(|this, range: Range<usize>, _, cx| {
                range
                    .map(|i| match this.data.bview.rows[i] {
                        LaneRow::Head(li) => this.lane_head(li, false, cx),
                        LaneRow::EndedHead(li) => this.lane_head(li, true, cx),
                        LaneRow::Card(si) => this.board_card(si, "lane", cx),
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.ui.scrolls[4])
        .flex_1();
        div().flex_1().min_w_0().flex().flex_col().rounded(Radius::CONTROL).border_1().border_color(th.line).bg(th.surface).p(Space::XS).child(list).into_any_element()
    }

    pub(super) fn board_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut row = div()
            .id("orbit-board")
            .flex_1()
            .min_h_0()
            .flex()
            .gap(Space::MD)
            .p(Space::MD)
            .overflow_x_hidden()
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.board_hover(*on, cx)))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, _| this.ui.mouse = ev.position));
        if self.ui.group_by.lanes() {
            return row.child(self.lanes_view(cx)).into_any_element();
        }
        for c in BoardColumn::ALL {
            row = row.child(self.column(c, cx));
        }
        row.into_any_element()
    }
}
