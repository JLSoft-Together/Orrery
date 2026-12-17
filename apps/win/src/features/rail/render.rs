use super::dnd::{Target, project_above, ref_at};
use super::rows::{RailRow, RowKind, SessionFit, show_model};
use super::view::{RailEvent, RailNav, RailView, session_avail};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, DraggedSession, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::machines::MachineReach;
use crate::vm::orbit::StatusFilter;
use crate::vm::prefs::RailMode;
use crate::vm::source::Conn;
use crate::vm::status::Status;
use crate::vm::tree::Provider;
use gpui::{AnyElement, ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent, SharedString, Stateful, Window, div, prelude::*, uniform_list};
use std::ops::Range;

const QUERY_SHOW_MAX: usize = 40;

fn clip_query(q: &str) -> String {
    if q.chars().count() <= QUERY_SHOW_MAX {
        return q.to_owned();
    }
    let head: String = q.chars().take(QUERY_SHOW_MAX).collect();
    format!("{head}...")
}

impl RailView {
    fn session_row(&self, ix: usize, row: &RailRow, base: Stateful<gpui::Div>, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Session { id, title, status, provider, model, age, pinned, snoozed, note } = &row.kind else { return base.into_any_element() };
        let full = self.mode == RailMode::Full;
        let agent = if *provider == Provider::Codex { Icon::Codex } else { Icon::Claude };
        let model = model.clone().filter(|m| {
            let fit = SessionFit {
                avail: f32::from(session_avail(self.width(), row.depth, full)),
                title: f32::from(kit::text_width(window, title, Type::BASE)),
                tag: f32::from(kit::tag_width(window, m)),
                gap: f32::from(Space::SM),
            };
            full && show_model(&fit) && !pinned && !snoozed && !note
        });
        let editing = self.renaming.as_ref().filter(|(r, _)| r == id).map(|(_, i)| i.clone());
        let name: AnyElement = match editing {
            Some(input) => div().flex_1().min_w_0().child(input).into_any_element(),
            None => kit::truncate(SharedString::from(title.clone())).into_any_element(),
        };
        let (menu_id, hover_id) = (id.clone(), id.clone());
        let menu_ref = ref_at(&self.rows, ix);
        let mut r = base
            .tooltip(kit::tip(t(cx, status.key())))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| match &menu_ref {
                    Some(r) => this.open_menu_ref(r.clone(), ev.position, cx),
                    None => this.open_menu(&menu_id, ev.position, cx),
                }),
            )
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover_row(&hover_id, *on, cx)))
            .child(kit::status_icon(*status, cx))
            .when(full, |r| r.child(kit::icon(agent, Tone::Tertiary, cx)))
            .child(name)
            .when(*note, |r| r.child(kit::icon(Icon::Comment, Tone::Tertiary, cx)))
            .when(*snoozed, |r| r.child(kit::icon(Icon::Snooze, Tone::Tertiary, cx)))
            .when(*pinned, |r| r.child(kit::icon(Icon::Pin, Tone::Accent, cx)))
            .when_some(model, |r, m| r.child(kit::tag(m, cx)))
            .child(kit::caption(age.clone().unwrap_or_default(), cx).w(Size::AGE).flex_none().text_right());
        let lead = if *pinned { Icon::Pin } else { Icon::Terminal };
        r = r.on_drag(DraggedSession(id.clone()), kit::drag_ghost_at(SharedString::from(title.clone()), lead));
        self.drop_target(r, Target::Session(id.clone()), cx).into_any_element()
    }

    fn icon_row(&self, ix: usize, row: &RailRow, sel: bool, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Session { id, title, status, .. } = &row.kind else { return div().into_any_element() };
        let (menu_id, hover_id) = (id.clone(), id.clone());
        kit::list_row(("rail-row", ix), sel, cx)
            .justify_center()
            .px(Space::XXS)
            .tooltip(kit::tip(SharedString::from(format!("{title}, {}", t(cx, status.key())))))
            .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| this.click(ix, ev.modifiers(), cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_menu(&menu_id, ev.position, cx)))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover_row(&hover_id, *on, cx)))
            .child(kit::status_icon(*status, cx))
            .into_any_element()
    }

    fn render_row(&self, ix: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let row = &self.rows[ix];
        let sel = matches!(&row.kind, RowKind::Session { id, .. } if self.selected.as_deref() == Some(id) || self.multi.contains(id));
        if self.mode == RailMode::Icons {
            return self.icon_row(ix, row, sel, cx);
        }
        let mut fold = kit::fold_slot(("fold", ix)).on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.fold(ix, cx);
        }));
        if row.foldable {
            fold = fold.child(kit::icon(if row.open { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx));
        }
        let base = kit::list_row(("rail-row", ix), sel, cx)
            .gap(Space::SM)
            .pl(kit::indent(row.depth))
            .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| this.click(ix, ev.modifiers(), cx)))
            .child(fold);
        let base = if sel && self.multi.len() > 1 { base.border_1().border_color(theme(cx).accent) } else { base };
        match &row.kind {
            RowKind::Machine { name, count, role, reach, .. } => {
                let label = match name {
                    Some(n) => t_args(cx, "rail.peer", &[("name", n.clone()), ("count", count.to_string())]),
                    None => t_args(cx, "rail.machine", &[("os", os_name().into()), ("count", count.to_string())]),
                };
                let (tone, reach_key) = match reach {
                    MachineReach::Online => (Tone::Status(Status::Done), "reach.online"),
                    MachineReach::Stale => (Tone::Status(Status::Waiting), "reach.stale"),
                    MachineReach::Offline => (Tone::Tertiary, "reach.offline"),
                };
                base.tooltip(kit::tip(t(cx, reach_key)))
                    .child(kit::dot(tone, cx))
                    .child(kit::truncate(label))
                    .when_some(*role, |r, role| r.child(kit::tag(t(cx, role.key()), cx)))
                    .into_any_element()
            }
            RowKind::Project { .. } => self.project_row(ix, row, base, cx),
            RowKind::Worktree { branch, count } => {
                let name: SharedString = branch.clone().map_or_else(|| t(cx, "rail.noBranch"), SharedString::from);
                let row = base.child(kit::icon(Icon::Branch, Tone::Tertiary, cx)).child(kit::truncate(name)).child(kit::count(*count, cx));
                match project_above(&self.rows, ix) {
                    Some((machine, path)) => self.drop_target(row, Target::Project { machine, path }, cx).into_any_element(),
                    None => row.into_any_element(),
                }
            }
            RowKind::Session { .. } => self.session_row(ix, row, base, window, cx),
            RowKind::Agent { label, status, tool } => base
                .text_size(Type::SM)
                .tooltip(kit::tip(t(cx, status.key())))
                .child(kit::status_icon(*status, cx))
                .child(kit::icon(Icon::Agent, Tone::Tertiary, cx))
                .child(kit::truncate(SharedString::from(label.clone())))
                .when_some(tool.clone(), |r, tool| r.child(kit::tag(tool, cx)))
                .into_any_element(),
        }
    }

    fn nav_row(&self, id: &'static str, icon: Icon, key: &str, nav: RailNav, cx: &mut Context<Self>) -> Stateful<gpui::Div> {
        let on = self.nav == nav && nav != RailNav::None;
        let row = kit::list_row(id, on, cx).child(kit::icon(icon, Tone::Secondary, cx));
        if self.mode == RailMode::Icons {
            return row.justify_center().px(Space::XXS).tooltip(kit::tip(t(cx, key)));
        }
        row.child(kit::truncate(t(cx, key)).text_color(Tone::Primary.color(theme(cx))))
    }

    fn mode_button(&self, cx: &mut Context<Self>) -> Stateful<gpui::Div> {
        kit::icon_button("rail-mode", Icon::Sidebar, cx).tooltip(kit::tip(t_args(cx, "rail.mode.tip", &[("mode", t(cx, self.mode.next().key()).to_string())]))).on_click(
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.cycle_mode(cx);
            }),
        )
    }

    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let waiting = self.tree.waiting;
        let icons = self.mode == RailMode::Icons;
        let search =
            kit::list_row("rail-search", false, cx).child(kit::icon(Icon::Search, Tone::Secondary, cx)).on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenPalette)));
        let search = if icons {
            search.justify_center().px(Space::XXS)
        } else {
            search.child(kit::truncate(t(cx, "rail.search"))).child(kit::kbd("Ctrl+K", cx)).child(self.mode_button(cx))
        };
        let mut col = div().flex().flex_col().gap(Space::XXS);
        if icons {
            col = col.child(kit::list_row("rail-mode-row", false, cx).justify_center().px(Space::XXS).child(self.mode_button(cx)));
        }
        let mut seg = kit::segmented(cx);
        for f in [StatusFilter::All, StatusFilter::Needs, StatusFilter::Running, StatusFilter::Done] {
            seg = seg.child(kit::segment(SharedString::from(format!("rail-filter-{}", f.key())), t(cx, f.key()), self.status_filter == f, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.set_status_filter(f, cx);
                },
            )));
        }
        col.child(search)
            .when(!icons, |c| c.child(div().flex().child(seg)))
            .when(!icons && self.tree.session_count > 0, |c| {
                c.child(
                    div()
                        .px(Space::MD)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(self.filter.clone()),
                )
            })
            .child(
                self.nav_row("rail-inbox", Icon::Inbox, "rail.inbox", RailNav::Inbox, cx)
                    .when(waiting > 0 && !icons, |r| r.child(kit::attention_badge(waiting, cx)))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenInbox))),
            )
            .child(
                self.nav_row("rail-orbit", Icon::Orbit, "rail.orbit", RailNav::Orbit, cx)
                    .when(!icons, |r| r.child(kit::count(self.tree.session_count, cx)))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenOrbit))),
            )
            .when(!icons, |c| {
                c.child(kit::list_row("rail-tasks", false, cx).child(kit::icon(Icon::Tasks, Tone::Secondary, cx)).child(kit::truncate(t(cx, "rail.tasks"))))
                    .child(kit::menu_section(t(cx, "rail.projects"), cx))
            })
            .when(icons, |c| c.child(kit::rule(cx).my(Space::XS)))
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(Space::XXS)
            .child(self.nav_row("rail-settings", Icon::Gear, "rail.settings", RailNav::None, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenSettings))))
            .child(self.nav_row("rail-help", Icon::Help, "rail.help", RailNav::None, cx))
    }

    pub(super) fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let vm = self.vm.read(cx);
        let waiting_first_data = matches!(vm.conn, Conn::Connecting) && !vm.received;
        if self.tree.session_count == 0 {
            if waiting_first_data {
                return kit::shimmer(5, cx).into_any_element();
            }
            if self.mode == RailMode::Icons {
                return div().into_any_element();
            }
            return kit::empty_state(Icon::Terminal, t(cx, "rail.empty.title"), t(cx, "rail.empty.body"), cx).into_any_element();
        }
        if self.rows.is_empty() && (self.is_filtering() || self.status_filter != StatusFilter::All) {
            return self.no_match(cx);
        }
        uniform_list("rail-list", self.rows.len(), cx.processor(|this, range: Range<usize>, window, cx| range.map(|ix| this.render_row(ix, window, cx)).collect::<Vec<_>>()))
            .track_scroll(&self.scroll)
            .flex_1()
            .into_any_element()
    }

    fn no_match(&self, cx: &mut Context<Self>) -> AnyElement {
        let filtering = self.is_filtering();
        let title = if filtering { t_args(cx, "rail.filter.none", &[("query", clip_query(self.query.trim()))]) } else { t(cx, "rail.filter.noneStatus") };
        let mut col = div().flex().flex_col().items_center().gap(Space::SM).p(Space::LG).child(kit::icon(Icon::Search, Tone::Tertiary, cx)).child(kit::caption(title, cx));
        if filtering {
            col = col.child(
                kit::button("rail-filter-palette", Some(Icon::Search), t(cx, "rail.filter.palette"), kit::ButtonKind::Secondary, true, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.open_palette_for_filter(cx))),
            );
        }
        col.into_any_element()
    }
}
