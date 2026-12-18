use super::code::{CodeLine, LineExt, LineTone, RowFill, merge_highlights, syntax_color};
use crate::ui::fonts;
use crate::ui::theme::{Theme, hsla, mix, theme};
use crate::ui::tokens::parts::{CodeView, NoteCard};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, Hsla, SharedString, Stateful, StyledText, div, prelude::*};
use std::ops::Range;

pub fn flatten(base: Hsla, over: Hsla) -> Hsla {
    mix(Hsla { a: 1.0, ..base }, Hsla { a: 1.0, ..over }, over.a)
}

pub fn diff_fill(tone: LineTone, selected: bool, th: &Theme) -> RowFill {
    let e = &th.extra;
    let level = |row: Hsla, gutter: Hsla| RowFill { row: Some(flatten(th.surface, row)), gutter: Some(flatten(th.surface, gutter)) };
    let base = match tone {
        LineTone::Added => level(e.diff_add_bg, e.diff_add_gutter),
        LineTone::Removed => level(e.diff_del_bg, e.diff_del_gutter),
        LineTone::Hunk => RowFill { row: Some(mix(th.surface, th.ink, 0.05)), gutter: Some(mix(th.surface, th.ink, 0.09)) },
        LineTone::Target => RowFill { row: Some(mix(th.surface, th.ink, 0.10)), gutter: Some(mix(th.surface, th.ink, 0.16)) },
        LineTone::Plain | LineTone::Meta => RowFill { row: None, gutter: None },
    };
    if !selected {
        return base;
    }
    let row = mix(base.row.unwrap_or(th.surface), th.focus, NoteCard::RING_ALPHA);
    RowFill { row: Some(row), gutter: Some(mix(base.gutter.unwrap_or(th.surface), th.focus, NoteCard::RING_GUTTER_ALPHA)) }
}

pub fn diff_word(tone: LineTone, th: &Theme) -> Option<Hsla> {
    let word = match tone {
        LineTone::Added => th.extra.diff_add_word,
        LineTone::Removed => th.extra.diff_del_word,
        _ => return None,
    };
    let row = diff_fill(tone, false, th).row.unwrap_or(th.surface);
    Some(flatten(row, word))
}

pub fn diff_code_line(id: impl Into<ElementId>, line: CodeLine<'_>, ext: LineExt, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let ink = match line.tone {
        LineTone::Hunk => th.ink_muted,
        LineTone::Meta => th.ink_faint,
        _ => th.ink,
    };
    let fill = diff_fill(line.tone, line.selected, th);
    let mut row = div().id(id).w_full().min_w_full().flex().flex_none().rounded_none().font(fonts::mono()).text_size(Type::SM);
    row = if line.wrap { row.min_h(CodeView::ROW).items_start() } else { row.h(CodeView::ROW).items_center().whitespace_nowrap() };
    if let Some(bg) = fill.row {
        row = row.bg(bg);
    }
    for g in line.gutters {
        let label = g.map(|n| n.to_string()).unwrap_or_default();
        let mut cell = div().w(Size::GUTTER).flex_none().self_stretch().pr(Space::MD).text_right().text_color(th.ink_faint).child(SharedString::from(label));
        if let Some(gb) = fill.gutter {
            cell = cell.bg(gb);
        }
        row = row.child(cell);
    }
    let sign = match line.tone {
        LineTone::Added => "+",
        LineTone::Removed => "-",
        _ => "",
    };
    if let Some(lead) = ext.lead {
        let mut cell = div().w(CodeView::ROW).h(CodeView::ROW).flex_none().flex().items_center().justify_center();
        if let Some(child) = lead {
            cell = cell.child(child);
        }
        row = row.child(cell);
    }
    let marker = if line.tone == LineTone::Added { th.diff_add } else { th.diff_del };
    row = row.child(div().w(Space::LG).flex_none().text_color(marker).child(SharedString::from(sign)));
    if line.selected {
        row = row.relative().child(div().absolute().top_0().left_0().bottom_0().w(NoteCard::BAR).bg(th.focus));
    }
    let (find, active) = (hsla(th.term.find_match), hsla(th.term.find_active));
    let mut backs: Vec<(Range<usize>, Hsla)> = line.marks.iter().map(|r| (r.clone(), ext.mark_color.unwrap_or(if Some(r) == line.current.as_ref() { active } else { find }))).collect();
    if let Some(chosen) = ext.select {
        backs.push(chosen);
    }
    let colors: Vec<(Range<usize>, Hsla)> =
        if matches!(line.tone, LineTone::Meta | LineTone::Hunk) { Vec::new() } else { line.spans.iter().map(|s| (s.range.clone(), syntax_color(s.kind, &th.syntax))).collect() };
    let hl = merge_highlights(line.text, &colors, &backs);
    let text = StyledText::new(SharedString::from(line.text.to_owned())).with_highlights(hl);
    let body = div().text_color(ink).child(text);
    row.child(if line.wrap { body.flex_1().min_w_0() } else { body.flex_none() })
}
