use super::code::{CodeLine, LineExt, LineTone, code_line_ext};
use super::diff_model::{DiffKind, DiffRowItem};
use super::diff_select::snap_nearest;
use super::text::{Tone, caption, icon, mono};
use super::tip::tip;
use crate::ui::fonts;
use crate::ui::icons::Icon;
use crate::ui::syntax::Span;
use crate::ui::theme::{Theme, mix, theme};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{AnyElement, App, Div, ElementId, Hsla, Pixels, SharedString, Stateful, TextRun, Window, div, prelude::*};
use std::ops::Range;

pub const CURRENT_TINT: f32 = 0.10;
pub const MARK_TINT: f32 = 0.38;
pub const TEXT_SELECT_TINT: f32 = 0.34;

pub struct RowPaint<'a> {
    pub spans: &'a [Span],
    pub wrap: bool,
    pub selected: bool,
    pub current: bool,
    pub action: Option<Option<AnyElement>>,
    pub text_sel: Option<Range<usize>>,
}

pub fn select_color(th: &Theme) -> Hsla {
    mix(th.surface, th.focus, TEXT_SELECT_TINT)
}

pub fn text_left(has_lead: bool) -> Pixels {
    let lead = if has_lead { Size::CODE_ROW } else { Size::NONE };
    Size::GUTTER * 2.0 + lead + Space::LG
}

pub fn col_at_x(window: &Window, text: &str, x: Pixels) -> usize {
    if text.is_empty() {
        return 0;
    }
    let run = TextRun { len: text.len(), font: fonts::mono(), color: gpui::black(), background_color: None, underline: None, strikethrough: None };
    let shaped = window.text_system().shape_line(SharedString::from(text.to_owned()), Type::SM, &[run], None);
    snap_nearest(text, shaped.closest_index_for_x(x))
}

pub fn tone_of(kind: DiffKind) -> LineTone {
    match kind {
        DiffKind::Add => LineTone::Added,
        DiffKind::Del => LineTone::Removed,
        DiffKind::Ctx => LineTone::Plain,
        DiffKind::Note => LineTone::Meta,
    }
}

pub fn mark_color(kind: DiffKind, th: &Theme) -> Option<Hsla> {
    match kind {
        DiffKind::Add => Some(mix(th.surface, th.diff_add, MARK_TINT)),
        DiffKind::Del => Some(mix(th.surface, th.diff_del, MARK_TINT)),
        _ => None,
    }
}

pub fn row_height() -> gpui::Pixels {
    Size::CODE_ROW + Space::XS
}

pub fn diff_row(id: impl Into<ElementId>, row: &DiffRowItem, paint: RowPaint<'_>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let gutters = [row.old, row.new];
    let line = CodeLine {
        gutters: &gutters,
        text: &row.text,
        tone: tone_of(row.kind),
        marks: &row.marks,
        current: None,
        spans: paint.spans,
        wrap: paint.wrap,
        selected: paint.selected,
    };
    let select = paint.text_sel.filter(|r| r.start < r.end).map(|r| (r, select_color(th)));
    let ext = LineExt { lead: paint.action, mark_color: mark_color(row.kind, th), select };
    let el = code_line_ext(id, line, ext, cx);
    if !paint.current {
        return el;
    }
    let overlay = div().absolute().top_0().left_0().size_full().bg(th.accent.opacity(CURRENT_TINT));
    let bar = div().absolute().top_0().left_0().bottom_0().w(Size::HAIRLINE * 2.0).bg(th.accent);
    el.relative().child(overlay).child(bar)
}

pub fn revert_button(id: impl Into<ElementId>, label: SharedString, enabled: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let tone = if enabled { Tone::Secondary } else { Tone::Tertiary };
    div()
        .id(id)
        .size(Size::CODE_ROW)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .tooltip(tip(label))
        .child(icon(Icon::Undo, tone, cx))
}

pub fn fold_row(id: impl Into<ElementId>, label: SharedString, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (bg, hover) = (th.hover.opacity(0.5), th.hover);
    div()
        .id(id)
        .w_full()
        .min_w_full()
        .h(row_height())
        .flex()
        .flex_none()
        .items_center()
        .gap(Space::SM)
        .px(Space::MD)
        .bg(bg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(mono(SharedString::from("\u{22EF}"), Tone::Tertiary, cx))
        .child(caption(label, cx))
}

pub fn gap_row(id: impl Into<ElementId>, content: impl IntoElement, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .min_w_full()
        .h(row_height())
        .flex()
        .flex_none()
        .items_center()
        .gap(Space::SM)
        .px(Space::MD)
        .text_size(Type::SM)
        .text_color(theme(cx).ink_muted)
        .child(mono(SharedString::from("\u{22EF}"), Tone::Tertiary, cx))
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeId;

    #[test]
    fn mark_tint_is_stronger_than_row_tint() {
        for id in ThemeId::CORE {
            let th = Theme::load(id);
            let dist = |a: Hsla, b: Hsla| {
                let (a, b) = (gpui::Rgba::from(a), gpui::Rgba::from(b));
                (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs()
            };
            for k in [DiffKind::Add, DiffKind::Del] {
                let m = mark_color(k, &th).expect("mark");
                let row = super::super::code::row_fill(tone_of(k), false, &th).row.expect("row");
                assert!(dist(m, th.surface) > dist(row, th.surface), "{} {k:?}", id.as_str());
            }
            assert!(mark_color(DiffKind::Ctx, &th).is_none());
        }
    }

    #[test]
    fn select_color_differs_from_surface_and_marks() {
        for id in ThemeId::CORE {
            let th = Theme::load(id);
            let sel = select_color(&th);
            assert_ne!(sel, th.surface, "{}", id.as_str());
            for k in [DiffKind::Add, DiffKind::Del] {
                assert_ne!(Some(sel), mark_color(k, &th), "{} {k:?}", id.as_str());
            }
        }
    }

    #[test]
    fn text_left_counts_gutters_lead_and_sign() {
        assert_eq!(text_left(false), gpui::px(98.0));
        assert_eq!(text_left(true), gpui::px(116.0));
    }

    #[test]
    fn tones_follow_kind() {
        assert_eq!(tone_of(DiffKind::Add), LineTone::Added);
        assert_eq!(tone_of(DiffKind::Note), LineTone::Meta);
    }
}
