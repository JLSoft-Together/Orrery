use super::dnd::{Target, project_above, ref_at};
use super::geom::{GUTTER, META_H, session_avail};
use super::list::own_radius;
use super::mark::{MIN_CONTRAST, status_mark};
use super::rows::{RailRow, RowKind, SessionFit, external_parts, show_model};
use super::view::{RailEvent, RailView};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::{Icon, sized};
use crate::ui::kit::{self, ButtonKind, ButtonSize, DraggedSession, Tone};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::{readable, theme};
use crate::ui::tokens::parts::Tip;
use crate::ui::tokens::shell::{AgentMark, SideTree};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::machines::MachineReach;
use crate::vm::prefs::RailMode;
use crate::vm::status::Status;
use crate::vm::tree::Provider;
use gpui::{AnyElement, App, ClickEvent, Context, Div, FontWeight, Hsla, IntoElement, MouseButton, MouseDownEvent, Role, SharedString, Stateful, Window, div, prelude::*};

const LEAD_INK: f32 = 0.8;
pub(super) const ROW_GROUP: &str = "rail-row";

impl RailView {
    fn shell(&self, ix: usize, label: String, cx: &mut Context<Self>) -> Stateful<Div> {
        let b = self.geom.get(ix);
        let key = &self.rows[ix].key;
        let label = SharedString::from(label);
        let quiet = self.menu.is_none() && self.pmenu.is_none();
        div()
            .id(("rail-row", ix))
            .debug_selector(|| format!("rail.row.{key}"))
            .role(Role::TreeItem)
            .aria_label(label.clone())
            .when(quiet, |d| d.tooltip(kit::tip(label)))
            .tooltip_show_delay(Tip::DELAY)
            .flex()
            .flex_none()
            .items_center()
            .h(b.h)
            .mb(b.gap)
            .whitespace_nowrap()
            .cursor_pointer()
            .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| this.click(ix, ev.modifiers(), cx)))
    }

    fn chevron(&self, ix: usize, row: &RailRow, side: gpui::Pixels, cx: &mut Context<Self>) -> Stateful<Div> {
        let th = theme(cx);
        let hover = th.hover;
        div()
            .id(("fold", ix))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(side)
            .rounded(shape::radius(Corner::Tag, cx))
            .hover(move |s| s.bg(hover))
            .child(sized(if row.open { Icon::ChevronDown } else { Icon::ChevronRight }, th.ink_muted, Space::XL))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.fold(ix, cx);
            }))
    }

    pub(super) fn hover_chevron(&self, ix: usize, row: &RailRow, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = self.chevron(ix, row, SideTree::STATUS_SLOT, cx);
        if row.open { c.invisible().group_hover(ROW_GROUP, |s| s.visible()) } else { c }
    }

    fn child_row(&self, ix: usize, row: &RailRow, label: String, picked: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let inset = SideTree::CARD_MARGIN * 2.0;
        let base = self
            .shell(ix, label, cx)
            .ml(inset)
            .mr(SideTree::CARD_PAD_RIGHT)
            .pl(kit::indent(row.depth) - inset - GUTTER)
            .pr(SideTree::AGENT_PAD_X)
            .gap(SideTree::AGENT_GAP)
            .rounded(own_radius(SideTree::AGENT_RADIUS, Corner::Control, cx))
            .text_size(Type::X2S)
            .line_height(Type::X2S_LINE);
        let th = theme(cx);
        let fill = th.fill;
        if picked { base.bg(th.extra.rail_selected).text_color(th.ink) } else { base.text_color(th.ink.opacity(LEAD_INK)).hover(move |s| s.bg(fill)) }
    }

    fn lead(&self, row: &RailRow, status: Status, cx: &App) -> AnyElement {
        status_mark(status, self.inks.mark(status), AgentMark::BOX_LG, self.turn(cx), &row.key)
    }

    fn session_row(&self, ix: usize, row: &RailRow, sel: bool, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Session { id, title, status, provider, model, age, pinned, snoozed, note } = &row.kind else { return div().into_any_element() };
        let title = &crate::vm::share::name(cx, title);
        let full = self.mode == RailMode::Full;
        let calls = kit::attention(*status);
        let state = t(cx, status.key());
        let base = self.child_row(ix, row, format!("{title}, {state}"), sel, cx);
        let base = if sel && self.multi.len() > 1 { base.border_1().border_color(theme(cx).accent) } else { base };
        let agent = if *provider == Provider::Codex { Icon::Codex } else { Icon::Claude };
        let external = full && self.external.contains(id);
        let model = model.as_ref().filter(|_| full && !calls && !pinned && !snoozed && !note && !external).filter(|m| {
            show_model(&SessionFit {
                avail: f32::from(session_avail(self.width(), row.depth, row.foldable)),
                title: f32::from(kit::text_width(window, title, Type::X2S)),
                tag: f32::from(kit::tag_width(window, m)),
                gap: f32::from(SideTree::AGENT_GAP),
            })
        });
        let editing = self.renaming.as_ref().filter(|(r, _)| r == id && !crate::vm::share::is_on(cx)).map(|(_, i)| i.clone());
        let name: AnyElement = match editing {
            Some(input) => div().flex_1().min_w_0().h_full().overflow_hidden().flex().items_center().child(div().w_full().child(input)).into_any_element(),
            None => kit::truncate(SharedString::from(title.clone())).into_any_element(),
        };
        let (menu_id, hover_id) = (id.clone(), id.clone());
        let badge = |icon: Icon, tone: Tone, cx: &App| sized(icon, tone.color(theme(cx)), Space::XL);
        let r = base
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| match ref_at(&this.rows, ix).filter(|r| r.id == menu_id) {
                    Some(r) => this.open_menu_ref(r, ev.position, cx),
                    None => this.open_menu(&menu_id, ev.position, cx),
                }),
            )
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover_row(&hover_id, *on, cx)))
            .child(self.lead(row, *status, cx))
            .when(full, |r| r.child(sized(agent, theme(cx).ink_muted, SideTree::STATUS_ICON)))
            .child(name)
            .when(*note, |r| r.child(badge(Icon::Comment, Tone::Secondary, cx)))
            .when(*snoozed, |r| r.child(badge(Icon::Snooze, Tone::Secondary, cx)))
            .when(*pinned, |r| r.child(badge(Icon::Pin, Tone::Accent, cx)))
            .when_some(model.cloned(), |r, m| r.child(kit::tag(m, cx)));
        let parts = external_parts(external, calls, self.hover.as_deref() == Some(id.as_str()));
        let r = r.when(parts.tag, |r| r.child(kit::tag(t(cx, "adopt.tag"), cx).debug_selector(|| "adopt.rail".into())));
        let r = if parts.button {
            let adopt = id.clone();
            r.child(
                kit::button_sized(("rail-adopt", ix), Some(Icon::Jump), t(cx, "adopt.open"), ButtonKind::Secondary, ButtonSize::Xs, true, cx)
                    .flex_none()
                    .tooltip(kit::tip(t(cx, "adopt.tip")))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        cx.emit(RailEvent::Adopt(adopt.clone()));
                    })),
            )
        } else {
            r
        };
        let hovered = self.hover.as_deref() == Some(id.as_str()) || self.menu_row() == Some(id.as_str());
        let r = if full && calls {
            r.child(self.state_text(*status, state, cx))
        } else if !parts.age || hovered {
            r
        } else {
            r.child(div().w(Size::AGE).flex_none().text_right().text_color(if sel { theme(cx).ink.opacity(LEAD_INK) } else { self.inks.quiet }).child(age.clone().unwrap_or_default()))
        };
        let r = if hovered {
            let more_id = id.clone();
            r.child(self.more_button(ix, cx).on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                cx.stop_propagation();
                match ref_at(&this.rows, ix).filter(|r| r.id == more_id) {
                    Some(r) => this.open_menu_ref(r, ev.position(), cx),
                    None => this.open_menu(&more_id, ev.position(), cx),
                }
            })))
        } else {
            r
        };
        let r = if row.foldable { r.child(self.chevron(ix, row, Size::ICON, cx)) } else { r };
        let lead = if *pinned { Icon::Pin } else { Icon::Terminal };
        let r = r.on_drag(DraggedSession(id.clone()), kit::drag_ghost_at(SharedString::from(title.clone()), lead));
        self.drop_target(r, Target::Session(id.clone()), cx).into_any_element()
    }

    fn state_text(&self, status: Status, label: SharedString, cx: &App) -> Div {
        let th = theme(cx);
        let ink = if kit::attention(status) { readable(self.inks.mark(status), th.fill_strong, MIN_CONTRAST) } else { th.ink_muted };
        div().debug_selector(|| format!("rail.state.{}", status.key())).flex_none().text_color(ink).child(label)
    }

    fn icon_row(&self, ix: usize, row: &RailRow, sel: bool, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Session { id, title, status, .. } = &row.kind else { return div().into_any_element() };
        let title = &crate::vm::share::name(cx, title);
        let (menu_id, hover_id) = (id.clone(), id.clone());
        let label = format!("{title}, {}", t(cx, status.key()));
        let th = theme(cx);
        let (hover, on) = (th.fill, th.extra.rail_selected);
        self.shell(ix, label, cx)
            .justify_center()
            .mx(Space::XS)
            .rounded(shape::radius(Corner::Control, cx))
            .map(|d| if sel { d.bg(on) } else { d.hover(move |s| s.bg(hover)) })
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_menu(&menu_id, ev.position, cx)))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover_row(&hover_id, *on, cx)))
            .child(self.lead(row, *status, cx))
            .into_any_element()
    }

    fn machine_row(&self, ix: usize, row: &RailRow, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Machine { name, count, role, reach, .. } = &row.kind else { return div().into_any_element() };
        let label = match name {
            Some(n) => t_args(cx, "rail.peer", &[("name", crate::vm::share::name(cx, n)), ("count", count.to_string())]),
            None => t_args(cx, "rail.machine", &[("os", os_name().into()), ("count", count.to_string())]),
        };
        let (tone, reach_key) = match reach {
            MachineReach::Online => (Tone::Status(Status::Done), "reach.online"),
            MachineReach::Stale => (Tone::Status(Status::Waiting), "reach.stale"),
            MachineReach::Offline => (Tone::Tertiary, "reach.offline"),
        };
        let reach = t(cx, reach_key);
        let th = theme(cx);
        let (fill, line, muted) = (th.fill, th.line, th.ink_muted);
        let ink: Hsla = if row.open { th.ink } else { muted };
        let el = self
            .shell(ix, format!("{label}, {reach}"), cx)
            .group(ROW_GROUP)
            .mx(SideTree::NAV_PAD_X)
            .px(SideTree::NAV_PAD_X)
            .gap(SideTree::NAV_GAP)
            .rounded(own_radius(SideTree::HOST_RADIUS, Corner::Control, cx))
            .border_1()
            .border_color(line)
            .bg(fill.opacity(0.7))
            .text_size(Type::SM)
            .line_height(Type::SM_LINE)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .child(sized(Icon::Desktop, muted, Size::ICON))
            .child(kit::dot(tone, cx))
            .child(kit::truncate(label))
            .when_some(*role, |r, role| r.child(kit::tag(t(cx, role.key()), cx)));
        self.row_menu_events(el, row, cx).children(self.row_more(ix, row, cx)).child(self.hover_chevron(ix, row, cx)).into_any_element()
    }

    pub(super) fn project_shell(&self, ix: usize, row: &RailRow, name: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        let th = theme(cx);
        let (ink, muted, hover) = (th.ink, th.ink_muted, th.extra.rail_hover);
        let glyph = div()
            .debug_selector(|| format!("rail.lead.{}", row.key))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(SideTree::PROJECT_ICON)
            .child(sized(Icon::Folder, muted, Size::ICON));
        let name = crate::vm::share::name(cx, name);
        self.shell(ix, name, cx)
            .group(ROW_GROUP)
            .pl(kit::indent(row.depth) - GUTTER)
            .pr(SideTree::GROUP_PAD_X)
            .gap(SideTree::PROJECT_GAP)
            .rounded(own_radius(SideTree::HOST_RADIUS, Corner::Control, cx))
            .text_size(Type::BASE)
            .line_height(Type::SM_LINE)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .hover(move |s| s.bg(hover))
            .child(glyph)
    }

    fn worktree_row(&self, ix: usize, row: &RailRow, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Worktree { branch, count, status } = &row.kind else { return div().into_any_element() };
        let name: SharedString = branch.as_deref().map_or_else(|| t(cx, "rail.noBranch"), |b| SharedString::from(crate::vm::share::name(cx, b)));
        let state = t(cx, status.key());
        let th = theme(cx);
        let (ink, muted, hover) = (th.ink, th.ink_muted, th.extra.rail_hover);
        let pad = SideTree::CARD_PAD_Y + Size::HAIRLINE;
        let glyph = if row.open { sized(Icon::Branch, muted, SideTree::STATUS_ICON).into_any_element() } else { status_mark(*status, self.inks.mark(*status), SideTree::STATUS_ICON, self.turn(cx), &row.key) };
        let slot = div()
            .debug_selector(|| format!("rail.lead.{}", row.key))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(SideTree::STATUS_SLOT)
            .h(Type::BASE_LINE)
            .child(glyph);
        let title = div().flex().items_center().gap(SideTree::AGENT_GAP).h(Type::BASE_LINE).child(kit::truncate(name.clone())).children(super::ci_chip::chip(cx, &self.vm.read(cx).worktrees.table, &row.key)).when(row.open, |d| d.child(kit::count(*count, cx))).children(self.row_more(ix, row, cx)).child(self.hover_chevron(ix, row, cx));
        let text = div().flex_1().min_w_0().flex().flex_col().gap(SideTree::CARD_PAD_Y).child(title).when(!row.open, |d| {
            let total = t_args(cx, "rail.bulk.count", &[("count", count.to_string())]);
            d.child(
                div()
                    .debug_selector(|| "rail-tree.card.meta".into())
                    .flex()
                    .items_center()
                    .gap(SideTree::PROJECT_GAP)
                    .h(META_H)
                    .text_size(Type::X2S)
                    .line_height(META_H)
                    .text_color(muted)
                    .child(self.state_text(*status, state.clone(), cx))
                    .child(kit::truncate(total)),
            )
        });
        let card = self
            .shell(ix, format!("{name}, {state}"), cx)
            .group(ROW_GROUP)
            .items_start()
            .ml(SideTree::CARD_MARGIN)
            .pl(kit::indent(row.depth) - SideTree::CARD_MARGIN - GUTTER)
            .pr(SideTree::CARD_PAD_RIGHT)
            .pt(pad)
            .gap(SideTree::AGENT_GAP)
            .rounded(own_radius(SideTree::CARD_RADIUS, Corner::Control, cx))
            .text_size(Type::BASE)
            .line_height(Type::BASE_LINE)
            .text_color(ink)
            .hover(move |s| s.bg(hover))
            .child(slot)
            .child(text);
        let card = self.row_menu_events(card, row, cx);
        match project_above(&self.rows, ix) {
            Some((machine, path)) => self.drop_target(card, Target::Project { machine, path }, cx).into_any_element(),
            None => card.into_any_element(),
        }
    }

    fn agent_row(&self, ix: usize, row: &RailRow, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Agent { label, status, tool } = &row.kind else { return div().into_any_element() };
        let label = &crate::vm::share::name(cx, label);
        let state = t(cx, status.key());
        self.child_row(ix, row, format!("{label}, {state}"), false, cx)
            .child(self.lead(row, *status, cx))
            .child(sized(Icon::Agent, theme(cx).ink_muted, SideTree::STATUS_ICON))
            .child(kit::truncate(SharedString::from(label.clone())))
            .when_some(tool.clone(), |r, tool| r.child(kit::tag(tool, cx)))
            .into_any_element()
    }

    pub(super) fn render_row(&self, ix: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let row = &self.rows[ix];
        let sel = matches!(&row.kind, RowKind::Session { id, .. } if self.selected.as_deref() == Some(id) || self.multi.contains(id));
        if self.mode == RailMode::Icons {
            return self.icon_row(ix, row, sel, cx);
        }
        match &row.kind {
            RowKind::Machine { .. } => self.machine_row(ix, row, cx),
            RowKind::Project { .. } => self.project_row(ix, row, cx),
            RowKind::Worktree { .. } => self.worktree_row(ix, row, cx),
            RowKind::Session { .. } => self.session_row(ix, row, sel, window, cx),
            RowKind::Agent { .. } => self.agent_row(ix, row, cx),
        }
    }
}
