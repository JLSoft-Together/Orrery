use super::refs_model::{depth_of, expanded_of, is_head, shown_as_filter};
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use core_vm::git_refs::{RefKind, RefRow, Section};
use gpui::{AnyElement, App, Context, KeyDownEvent, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;

fn short(hash: Option<&str>) -> String {
    super::model::short_hash(hash.unwrap_or_default())
}

pub(super) fn ref_icon(kind: RefKind, current: bool, favorite: bool) -> Icon {
    match (kind, current, favorite) {
        (RefKind::Tag, ..) => Icon::Commit,
        (_, true, _) => Icon::Check,
        (_, _, true) => Icon::Pin,
        _ => Icon::Branch,
    }
}

impl LogView {
    fn section_label(&self, section: Section, cx: &App) -> SharedString {
        let head = self.state.refs.as_ref().map(|r| &r.head);
        match section {
            Section::Head if head.is_some_and(|h| h.branch.as_deref().unwrap_or_default().is_empty()) => {
                t_args(cx, "log.refs.detached", &[("hash", short(head.and_then(|h| h.hash.as_deref())))])
            }
            Section::Head => t(cx, "log.refs.head"),
            Section::Local => t(cx, "log.refs.local"),
            Section::Remote => t(cx, "log.refs.remote"),
            Section::Tags => t(cx, "log.refs.tags"),
        }
    }

    pub fn ref_tip(row: &RefRow, cx: &App) -> Option<SharedString> {
        let RefRow::Ref { name, current, tracked, ahead, behind, gone, favorite, .. } = row else { return None };
        let mut parts = vec![name.clone()];
        for (on, key) in [(*current, "log.refs.current"), (*favorite, "log.branches.favoriteMark"), (*gone, "log.refs.gone"), (*tracked && !*gone, "log.refs.tracked")] {
            if on {
                parts.push(t(cx, key).to_string());
            }
        }
        for (n, key) in [(*ahead, "log.refs.ahead"), (*behind, "log.refs.behind")] {
            if n > 0 {
                parts.push(t_args(cx, key, &[("n", n.to_string())]).to_string());
            }
        }
        Some(SharedString::from(parts.join(", ")))
    }

    fn ref_row(&self, ix: usize, row: &RefRow, tree_focused: bool, cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx).clone();
        let here = self.ops.refs.focused.as_deref() == Some(row.id());
        let picked = shown_as_filter(row, self.state.filters.branch.as_deref());
        let ring = if here && tree_focused { th.focus } else { gpui::transparent_black() };
        let pad = kit::indent(depth_of(row) as u8);
        let mut d = kit::list_row(("log-ref", ix), picked, cx).h(Size::LOG_ROW).gap(Space::SM).pl(pad).border_1().border_color(ring).when(here && !picked, |d| d.bg(th.hover));
        let fold = kit::fold_slot(("log-ref-fold", ix));
        d = d.child(match expanded_of(row) {
            Some(open) => fold.child(kit::icon(if open { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx)),
            None => fold,
        });
        d = match row {
            RefRow::Section { section, .. } => {
                let label = kit::truncate(self.section_label(*section, cx)).flex_1().text_color(th.ink);
                let d = if is_head(row) { d.child(kit::icon(Icon::Check, Tone::Accent, cx).flex_none()) } else { d };
                d.child(label)
            }
            RefRow::Folder { name, .. } => d.child(kit::icon(Icon::Folder, Tone::Tertiary, cx).flex_none()).child(kit::truncate(SharedString::from(name.clone())).flex_1()),
            RefRow::Ref { leaf, ref_kind, current, favorite, ahead, behind, gone, .. } => {
                let tone = if *current { Tone::Accent } else { Tone::Tertiary };
                let mark = |glyph: Icon, n: i64, cx: &mut Context<Self>| div().flex().flex_none().items_center().child(kit::icon(glyph, Tone::Tertiary, cx)).child(kit::caption(n.to_string(), cx));
                d.child(kit::icon(ref_icon(*ref_kind, *current, *favorite), tone, cx).flex_none())
                    .child(kit::truncate(SharedString::from(leaf.clone())).flex_1().text_color(th.ink))
                    .children((*current && *favorite).then(|| kit::icon(Icon::Pin, Tone::Tertiary, cx).flex_none()))
                    .children((*ahead > 0).then(|| mark(Icon::ChevronUp, *ahead, cx)))
                    .children((*behind > 0).then(|| mark(Icon::ChevronDown, *behind, cx)))
                    .children(gone.then(|| kit::tone_chip(None, t(cx, "log.refs.gone"), Tone::Status(Status::Error), cx).h(Size::KBD).flex_none()))
            }
        };
        let d = match Self::ref_tip(row, cx) {
            Some(tip) => d.tooltip(kit::tip(tip)),
            None => d,
        };
        d.on_click(cx.listener(move |this, _, window, cx| {
            let h = this.ops.refs.focus.clone();
            window.focus(&h, cx);
            this.click_ref(ix, cx);
        }))
        .into_any_element()
    }

    pub(super) fn refs_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let body = if self.state.refs.is_none() {
            if self.state.error.is_some() { div().into_any_element() } else { kit::shimmer(6, cx).p(Space::MD).into_any_element() }
        } else if self.ops.refs.filtered_out() {
            kit::caption(t(cx, "log.refs.none"), cx).p(Space::MD).into_any_element()
        } else {
            let rows = cx.processor(|this, range: Range<usize>, window: &mut Window, cx| {
                let focused = this.ops.refs.focus.is_focused(window);
                range.filter_map(|i| Some((i, this.ops.refs.rows.get(i)?.clone()))).map(|(i, r)| this.ref_row(i, &r, focused, cx)).collect::<Vec<_>>()
            });
            uniform_list("log-refs-list", self.ops.refs.rows.len(), rows).track_scroll(&self.ops.refs.scroll).size_full().into_any_element()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_none().p(Space::SM).child(self.ops.refs.input.clone()).on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "down" {
                    cx.stop_propagation();
                    let h = this.ops.refs.focus.clone();
                    window.focus(&h, cx);
                    this.focus_ref(0, cx);
                }
            })))
            .child(
                div()
                    .id("log-refs-tree")
                    .track_focus(&self.ops.refs.focus)
                    .flex_1()
                    .min_h_0()
                    .px(Space::XS)
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_tree_key(ev, cx)))
                    .child(body),
            )
            .into_any_element()
    }
}
