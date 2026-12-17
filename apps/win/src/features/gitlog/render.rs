use super::model::{SPLIT_DEFAULT, clamp_split, columns_for, graph_width, split_from_drag, wants_more};
use super::view::{LogView, Menu};
use crate::ui::i18n::{I18n, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::log_graph::{graph_cell, palette};
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::git_log::UNAVAILABLE;
use crate::vm::prefs_store;
use crate::vm::status::Status;
use crate::vm::tree::project_name;
use core_vm::git_refs::{DatePreset, RefKind, has_filters, label_text, parse_decorations};
use core_vm::git_view::short_date;
use gpui::{
    AnyElement, ClickEvent, Context, DragMoveEvent, EmptyView, FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Render, SharedString, Window, canvas, div, prelude::*,
    relative, uniform_list,
};
use std::ops::Range;

fn error_key(e: &str) -> &'static str {
    match e {
        "no-git" => "log.error.noGit",
        UNAVAILABLE => "log.error.unavailable",
        _ => "log.error.failed",
    }
}

impl LogView {
    fn commit_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let th = theme(cx).clone();
        let colors = palette(&th);
        let lanes = core_vm::graph::graph_width(&self.state.rows);
        let cols = columns_for(self.table_w.get(), graph_width(lanes));
        let remotes: Vec<String> = self.state.refs.as_ref().map(|r| r.remotes.iter().map(|g| g.name.clone()).collect()).unwrap_or_default();
        let head = self.state.refs.as_ref().and_then(|r| r.head.hash.clone());
        let locale = cx.global::<I18n>().locale().as_str();
        let zone = super::view::zone();
        if let Some(last) = range.end.checked_sub(1) {
            if wants_more(last, self.state.commits.len()) {
                self.request_more_later(cx);
            }
        }
        range
            .filter_map(|ix| Some((ix, self.state.commits.get(ix)?.clone(), self.state.rows.get(ix)?.clone())))
            .map(|(ix, c, graph)| {
                let sel = self.state.selected.as_deref() == Some(c.hash.as_str());
                let is_head = head.as_deref() == Some(c.hash.as_str());
                let inner = if sel { th.fill_strong } else { th.surface };
                let mut row = kit::list_row(("log-row", ix), sel, cx)
                    .h(Size::LOG_ROW)
                    .gap(Space::SM)
                    .child(graph_cell(graph, lanes, colors, is_head, inner));
                if c.parents.len() > 1 {
                    row = row.child(kit::icon(Icon::Branch, Tone::Tertiary, cx));
                }
                for l in parse_decorations(&c.refs, &remotes) {
                    let tone = match l.kind {
                        RefKind::Tag => Tone::Status(Status::Waiting),
                        RefKind::Remote => Tone::Tertiary,
                        _ => Tone::Accent,
                    };
                    let text = if l.kind == RefKind::Head { t(cx, "log.table.head") } else { SharedString::from(label_text(&l)) };
                    row = row.child(kit::tone_chip(None, text, tone, cx).h(Size::KBD));
                }
                let mut subject = kit::truncate(SharedString::from(c.subject.clone())).text_color(th.ink);
                if is_head {
                    subject = subject.font_weight(FontWeight::SEMIBOLD);
                }
                row = row.child(subject);
                if cols.author {
                    row = row.child(kit::truncate(SharedString::from(c.author.clone())).flex_none().w(Size::LOG_AUTHOR));
                }
                if cols.date {
                    row = row.child(kit::truncate(SharedString::from(short_date(c.time * 1000, locale, &zone))).flex_none().w(Size::LOG_DATE));
                }
                row.on_click(cx.listener(move |this, _, window, cx| {
                    this.select_index(ix, cx);
                    window.focus(&this.focus, cx);
                }))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.toggle_menu(Menu::Row { at: ev.position, ix }, cx)))
                .into_any_element()
            })
            .collect()
    }

    pub(super) fn request_more_later(&self, cx: &mut Context<Self>) {
        let seen = self.state.commits.len();
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |v, cx| {
                if v.state.commits.len() == seen {
                    v.request_more(cx);
                }
            });
        })
        .detach();
    }

    fn filter_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = &self.state.filters;
        let branch_label = match &f.branch {
            Some(b) => SharedString::from(b.trim_start_matches("refs/heads/").trim_start_matches("refs/remotes/").trim_start_matches("refs/tags/").to_owned()),
            None => t(cx, "log.filter.branch.all"),
        };
        let user_label = f.author.clone().map(SharedString::from).unwrap_or_else(|| t(cx, "log.filter.user.all"));
        let toggles = kit::segmented(cx)
            .child(kit::segment("log-regex", ".*", f.regex, cx).tooltip(kit::tip(t(cx, "log.filter.regex"))).on_click(cx.listener(|this, _, _, cx| this.toggle_regex(cx))))
            .child(kit::segment("log-case", "Aa", f.match_case, cx).tooltip(kit::tip(t(cx, "log.filter.case"))).on_click(cx.listener(|this, _, _, cx| this.toggle_case(cx))));
        let mut dates = kit::segmented(cx);
        for (id, key, preset, value) in [
            ("log-d-any", "log.filter.date.any", DatePreset::Any, "any"),
            ("log-d-day", "log.filter.date.day", DatePreset::Day, "24h"),
            ("log-d-week", "log.filter.date.week", DatePreset::Week, "7d"),
            ("log-d-month", "log.filter.date.month", DatePreset::Month, "30d"),
            ("log-d-custom", "log.filter.date.custom", DatePreset::Custom, "custom"),
        ] {
            dates = dates.child(kit::segment(id, t(cx, key), f.date == preset, cx).on_click(cx.listener(move |this, _, _, cx| this.set_date(value, cx))));
        }
        let any = has_filters(f);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::SM)
            .px(Space::LG)
            .py(Space::SM)
            .border_b_1()
            .border_color(theme(cx).line)
            .child(div().flex_1().min_w(Size::LOG_SEARCH_MIN).child(self.text_input.clone()))
            .child(toggles)
            .child(kit::chip("log-branch", Some(Icon::Branch), branch_label, cx).cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.toggle_menu(Menu::Branch, cx))))
            .child(kit::chip("log-user", Some(Icon::Account), user_label, cx).cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.toggle_menu(Menu::User, cx))))
            .child(dates)
            .when(f.date == DatePreset::Custom, |d| {
                d.child(div().w(Size::LOG_DAY).child(self.from_input.clone())).child(div().w(Size::LOG_DAY).child(self.to_input.clone()))
            })
            .child(div().w(Size::SIDE_MIN).child(self.path_input.clone()))
            .when(any, |d| d.child(kit::icon_button("log-clear", Icon::Close, cx).tooltip(kit::tip(t(cx, "log.filter.clear"))).on_click(cx.listener(|this, _, _, cx| this.clear_filters(cx)))))
            .child(kit::icon_button("log-refresh", Icon::Refresh, cx).tooltip(kit::tip(t(cx, "log.filter.refresh"))).on_click(cx.listener(|this, _, _, cx| this.reload(cx))))
            .into_any_element()
    }

    fn failure(&self, code: &str, cx: &mut Context<Self>) -> AnyElement {
        let filtered = has_filters(&self.state.filters);
        let mut buttons = kit::button_row().justify_center();
        if filtered {
            buttons = buttons.child(kit::button("log-err-clear", None, t(cx, "log.filter.clear"), kit::ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.clear_filters(cx))));
        }
        buttons = buttons.child(kit::button("log-err-retry", None, t(cx, "log.table.retry"), kit::ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.reload(cx))));
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(Space::MD)
            .p(Space::XL)
            .child(kit::icon(Icon::Error, Tone::Status(Status::Error), cx))
            .child(kit::body(t(cx, error_key(code)), cx))
            .children(filtered.then(|| kit::caption(t(cx, "log.table.errorHint"), cx)))
            .child(buttons)
            .into_any_element()
    }

    fn table(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.state;
        let filtered = has_filters(&s.filters);
        if s.loading && s.commits.is_empty() {
            return kit::shimmer(8, cx).p(Space::XL).into_any_element();
        }
        if let Some(e) = s.page_error.clone().or_else(|| s.error.clone().filter(|_| s.commits.is_empty())) {
            return self.failure(&e, cx);
        }
        if s.commits.is_empty() {
            return if filtered {
                kit::empty_state(Icon::Search, t(cx, "log.table.empty"), t(cx, "log.table.flatNote"), cx).into_any_element()
            } else {
                kit::empty_state(Icon::Branch, t(cx, "log.table.emptyRepo"), SharedString::default(), cx).into_any_element()
            };
        }
        let (w, h) = (self.table_w.clone(), self.table_h.clone());
        let probe = canvas(
            move |b, _, cx| {
                let (nw, nh) = (f32::from(b.size.width), f32::from(b.size.height));
                if (w.get() - nw).abs() > 0.5 || (h.get() - nh).abs() > 0.5 {
                    w.set(nw);
                    h.set(nh);
                    cx.refresh_windows();
                }
            },
            |_, _, _, _| (),
        )
        .absolute()
        .size_full();
        let list = uniform_list("log-table", s.commits.len(), cx.processor(|this, r: Range<usize>, _, cx| this.commit_rows(r, cx))).track_scroll(&self.table).size_full();
        div()
            .relative()
            .size_full()
            .child(probe)
            .child(list)
            .children(s.loading_more.then(|| div().absolute().bottom_0().left_0().p(Space::XS).child(kit::caption(t(cx, "log.table.loadingMore"), cx))))
            .children(self.copied.then(|| div().absolute().bottom_0().right_0().p(Space::MD).child(kit::tag(t(cx, "log.copied"), cx))))
            .into_any_element()
    }

    fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.menu.clone()?;
        match menu {
            Menu::Row { at, ix } => {
                let item = |id: &'static str, key: &str, cx: &mut Context<Self>, f: fn(&mut LogView, usize, &mut Context<LogView>)| {
                    kit::menu_item(id, false, cx).child(kit::body(t(cx, key), cx)).on_click(cx.listener(move |this, _, _, cx| f(this, ix, cx)))
                };
                let body = div()
                    .flex()
                    .flex_col()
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
                    refs.extend(r.remotes.iter().flat_map(|g| g.refs.iter().map(|x| (x.reference.clone(), format!("{}/{}", g.name, x.name)))));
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowDrag(pub &'static str);

impl LogView {
    fn row_divider(&self, cx: &mut Context<Self>) -> AnyElement {
        let hit = div()
            .id("log-rows-hit")
            .absolute()
            .left_0()
            .right_0()
            .top(-(Size::SEAM_HIT / 2.0))
            .h(Size::SEAM_HIT)
            .cursor_row_resize()
            .hover({
                let focus = theme(cx).focus;
                move |s| s.bg(focus.opacity(0.25))
            })
            .on_drag(RowDrag("log-rows"), |_, _, _, cx| cx.new(|_| EmptyView))
            .on_click(cx.listener(|this, ev: &ClickEvent, _, cx| {
                if ev.click_count() >= 2 {
                    this.reset_split(cx);
                }
            }));
        kit::rule(cx).relative().child(hit).into_any_element()
    }
}

impl Render for LogView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tick_refresh_later(cx);
        let frac = prefs_store::try_get(cx).and_then(|p| p.log_split).map_or(SPLIT_DEFAULT, clamp_split);
        let summary = match &self.state.refs {
            Some(r) => SharedString::from(r.head.branch.clone().unwrap_or_default()),
            None => SharedString::default(),
        };
        let head = kit::pane_header(cx)
            .child(kit::icon(Icon::Commit, Tone::Tertiary, cx))
            .child(kit::strong(SharedString::from(project_name(&self.repo)), Tone::Primary, cx).flex_none())
            .child(kit::crumb_sep(cx))
            .child(kit::truncate(summary))
            .children(Some(self.state.commits.len()).filter(|n| *n > 0).map(|n| kit::caption(t_args(cx, "log.count", &[("count", n.to_string())]), cx)));
        let (detail, menu) = (self.detail_panel(cx), self.menu_layer(cx));
        let full = self.diff_full;
        let table = if full { div().into_any_element() } else { self.table(cx) };
        div()
            .id("gitlog")
            .key_context("GitLog")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                if matches!(this.menu, Some(Menu::Row { .. })) {
                    this.menu = None;
                    cx.notify();
                }
            }))
            .child(head)
            .child(self.filter_bar(cx))
            .child(
                div()
                    .id("gitlog-body")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .on_drag_move(cx.listener(|this, ev: &DragMoveEvent<RowDrag>, _: &mut Window, cx| {
                        if ev.drag(cx).0 != "log-rows" {
                            return;
                        }
                        let (y, h) = (f32::from(ev.event.position.y - ev.bounds.top()), f32::from(ev.bounds.size.height));
                        this.set_split(split_from_drag(y, h), cx);
                    }))
                    .when(!full, |d| {
                        d.child(
                            div()
                                .id("log-table-box")
                                .track_focus(&self.focus)
                                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
                                .h(relative(frac))
                                .flex_none()
                                .child(table),
                        )
                        .child(self.row_divider(cx))
                    })
                    .child(
                        div()
                            .id("log-detail-box")
                            .flex_1()
                            .min_h_0()
                            .when(full, |d| d.track_focus(&self.focus).on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx))))
                            .child(detail),
                    ),
            )
            .children(menu)
    }
}
