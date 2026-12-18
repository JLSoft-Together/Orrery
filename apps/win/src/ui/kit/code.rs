use crate::ui::fonts;
use crate::ui::syntax::{Span, SyntaxKind};
use crate::ui::theme::{SyntaxColors, Theme, hsla, mix, theme};
use crate::ui::tokens::parts::CodeView;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, App, Div, ElementId, HighlightStyle, Hsla, Pixels, SharedString, Stateful, StyledText, div, prelude::*};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineTone {
    Plain,
    Added,
    Removed,
    Hunk,
    Meta,
    Target,
}

pub struct CodeLine<'a> {
    pub gutters: &'a [Option<u32>],
    pub text: &'a str,
    pub tone: LineTone,
    pub marks: &'a [Range<usize>],
    pub current: Option<Range<usize>>,
    pub spans: &'a [Span],
    pub wrap: bool,
    pub selected: bool,
}

impl<'a> CodeLine<'a> {
    pub fn plain(gutters: &'a [Option<u32>], text: &'a str, tone: LineTone) -> CodeLine<'a> {
        CodeLine { gutters, text, tone, marks: &[], current: None, spans: &[], wrap: false, selected: false }
    }
}

pub fn syntax_color(kind: SyntaxKind, s: &SyntaxColors) -> Hsla {
    match kind {
        SyntaxKind::Keyword => s.keyword,
        SyntaxKind::String => s.string,
        SyntaxKind::Comment => s.comment,
        SyntaxKind::Number => s.number,
        SyntaxKind::Type => s.ty,
        SyntaxKind::Function => s.func,
        SyntaxKind::Key => s.key,
        SyntaxKind::Punct => s.punct,
    }
}

pub fn merge_highlights(text: &str, colors: &[(Range<usize>, Hsla)], backs: &[(Range<usize>, Hsla)]) -> Vec<(Range<usize>, HighlightStyle)> {
    let ok = |r: &Range<usize>| r.start < r.end && r.end <= text.len() && text.is_char_boundary(r.start) && text.is_char_boundary(r.end);
    let mut cuts: Vec<usize> = colors.iter().chain(backs).filter(|(r, _)| ok(r)).flat_map(|(r, _)| [r.start, r.end]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut out: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let pick = |list: &[(Range<usize>, Hsla)]| list.iter().rev().find(|(r, _)| ok(r) && r.start <= a && b <= r.end).map(|(_, c)| *c);
        let (color, background_color) = (pick(colors), pick(backs));
        if color.is_none() && background_color.is_none() {
            continue;
        }
        let style = HighlightStyle { color, background_color, ..Default::default() };
        match out.last_mut() {
            Some((r, s)) if r.end == a && *s == style => r.end = b,
            _ => out.push((a..b, style)),
        }
    }
    out
}

pub const MONO_ADVANCE: f32 = 0.6;

pub fn gutter_width(total_lines: usize) -> Pixels {
    let digits = total_lines.max(1).to_string().len() as f32;
    (CodeView::TEXT * MONO_ADVANCE * digits + Space::MD).max(Size::GUTTER)
}

pub const ROW_TINT: f32 = 0.16;
pub const GUTTER_TINT: f32 = 0.28;
pub const SELECT_TINT: f32 = 0.22;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowFill {
    pub row: Option<Hsla>,
    pub gutter: Option<Hsla>,
}

pub fn row_fill(tone: LineTone, selected: bool, th: &Theme) -> RowFill {
    let tint = |c: Hsla| RowFill { row: Some(mix(th.surface, c, ROW_TINT)), gutter: Some(mix(th.surface, c, GUTTER_TINT)) };
    let base = match tone {
        LineTone::Added => tint(th.diff_add),
        LineTone::Removed => tint(th.diff_del),
        LineTone::Hunk => RowFill { row: Some(mix(th.surface, th.ink, 0.05)), gutter: Some(mix(th.surface, th.ink, 0.09)) },
        LineTone::Target => RowFill { row: Some(mix(th.surface, th.ink, 0.10)), gutter: Some(mix(th.surface, th.ink, 0.16)) },
        LineTone::Plain | LineTone::Meta => RowFill { row: None, gutter: None },
    };
    if !selected {
        return base;
    }
    let row = mix(base.row.unwrap_or(th.surface), th.focus, SELECT_TINT);
    RowFill { row: Some(row), gutter: Some(mix(row, th.focus, SELECT_TINT)) }
}

#[derive(Default)]
pub struct LineExt {
    pub lead: Option<Option<AnyElement>>,
    pub mark_color: Option<Hsla>,
    pub select: Option<(Range<usize>, Hsla)>,
}

pub fn code_line(id: impl Into<ElementId>, line: CodeLine<'_>, cx: &App) -> Stateful<Div> {
    code_line_ext(id, line, LineExt::default(), cx)
}

pub fn code_line_ext(id: impl Into<ElementId>, line: CodeLine<'_>, ext: LineExt, cx: &App) -> Stateful<Div> {
    code_line_sized(id, line, ext, Size::GUTTER, cx)
}

pub fn code_line_sized(id: impl Into<ElementId>, line: CodeLine<'_>, ext: LineExt, gutter: Pixels, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let ink = match line.tone {
        LineTone::Hunk => th.ink_muted,
        LineTone::Meta => th.ink_faint,
        _ => th.ink,
    };
    let fill = row_fill(line.tone, line.selected, th);
    let bg = fill.row;
    let mut row = div().id(id).w_full().min_w_full().flex().flex_none().rounded_none().font(fonts::mono()).text_size(CodeView::TEXT);
    row = if line.wrap { row.min_h(CodeView::ROW).items_start() } else { row.h(CodeView::ROW).items_center().whitespace_nowrap() };
    if let Some(bg) = bg {
        row = row.bg(bg);
    }
    for g in line.gutters {
        let label = g.map(|n| n.to_string()).unwrap_or_default();
        let mut cell = div().w(gutter).flex_none().self_stretch().pr(Space::MD).text_right().text_color(th.ink_faint).child(SharedString::from(label));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_colors_and_backgrounds_without_overlap() {
        let red: Hsla = gpui::red();
        let blue: Hsla = gpui::blue();
        let hl = merge_highlights("let x = 10;", &[(0..3, red), (8..10, blue)], &[(2..9, gpui::green())]);
        let ranges: Vec<_> = hl.iter().map(|(r, _)| r.clone()).collect();
        assert_eq!(ranges, [0..2, 2..3, 3..8, 8..9, 9..10]);
        assert_eq!(hl[1].1.color, Some(red));
        assert!(hl[1].1.background_color.is_some());
        assert!(hl[2].1.color.is_none());
        assert!(merge_highlights("é", &[(0..1, red)], &[]).is_empty());
        assert!(merge_highlights("ab", &[(0..9, red)], &[]).is_empty());
    }

    fn dist(a: Hsla, b: Hsla) -> f32 {
        let (a, b) = (gpui::Rgba::from(a), gpui::Rgba::from(b));
        (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs()
    }

    #[test]
    fn diff_rows_fill_edge_to_edge_with_stronger_gutter() {
        for id in crate::ui::theme::ThemeId::CORE {
            let th = Theme::load(id);
            for (tone, selected) in [(LineTone::Added, false), (LineTone::Removed, false), (LineTone::Plain, true), (LineTone::Added, true), (LineTone::Target, false)] {
                let f = row_fill(tone, selected, &th);
                let (row, gutter) = (f.row.expect("row fill"), f.gutter.expect("gutter fill"));
                assert!(dist(gutter, th.surface) > dist(row, th.surface), "{} {tone:?}", id.as_str());
            }
            assert_eq!(row_fill(LineTone::Plain, false, &th), RowFill { row: None, gutter: None });
        }
    }
}
