use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use core_vm::markdown::Span;
use gpui::{AnyElement, App, FontStyle, FontWeight, HighlightStyle, Hsla, InteractiveText, SharedString, StyledText, TextLayout, Window, prelude::*};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

pub type LinkFn = Rc<dyn Fn(&str, &mut Window, &mut App)>;
pub type Layouts = Rc<RefCell<HashMap<usize, Vec<(usize, TextLayout)>>>>;

pub struct Ink<'a> {
    pub link: &'a LinkFn,
    pub layouts: &'a Layouts,
    pub row: usize,
    pub select: Option<Range<usize>>,
    pub color: Hsla,
}

pub fn local(select: &Option<Range<usize>>, base: usize, len: usize) -> Option<Range<usize>> {
    let s = select.as_ref()?;
    let (a, b) = (s.start.max(base), s.end.min(base + len));
    (a < b).then(|| a - base..b - base)
}

pub fn overlay(hl: Vec<(Range<usize>, HighlightStyle)>, sel: Range<usize>, color: Hsla) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut cuts = vec![sel.start, sel.end];
    cuts.extend(hl.iter().flat_map(|(r, _)| [r.start, r.end]));
    cuts.sort_unstable();
    cuts.dedup();
    let mut out: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let base = hl.iter().find(|(r, _)| r.start <= a && b <= r.end).map(|(_, s)| *s);
        let inside = sel.start <= a && b <= sel.end;
        match (base, inside) {
            (None, false) => {}
            (base, inside) => {
                let mut style = base.unwrap_or_default();
                if inside {
                    style.background_color = Some(color);
                }
                out.push((a..b, style));
            }
        }
    }
    out
}

fn run_style(s: &Span, accent: Hsla, code_bg: Hsla) -> Option<HighlightStyle> {
    (s.bold || s.italic || s.code || s.href.is_some()).then(|| HighlightStyle {
        color: (s.code || s.href.is_some()).then_some(accent),
        font_weight: s.bold.then_some(FontWeight::BOLD),
        font_style: s.italic.then_some(FontStyle::Italic),
        background_color: s.code.then_some(code_bg),
        underline: s.href.is_some().then_some(gpui::UnderlineStyle { thickness: Size::HAIRLINE, color: Some(accent), wavy: false }),
        ..Default::default()
    })
}

fn record(ink: &Ink, base: usize, layout: TextLayout) {
    ink.layouts.borrow_mut().entry(ink.row).or_default().push((base, layout));
}

pub fn shown_upper(text: &str) -> String {
    text.chars()
        .map(|c| {
            let up: String = c.to_uppercase().collect();
            if up.chars().count() == 1 && up.len() == c.len_utf8() { up } else { c.to_string() }
        })
        .collect()
}

pub fn inline(id: String, spans: &[Span], base: usize, ink: &Ink, cx: &App) -> AnyElement {
    inline_cased(id, spans, base, ink, false, cx)
}

pub fn inline_cased(id: String, spans: &[Span], base: usize, ink: &Ink, upper: bool, cx: &App) -> AnyElement {
    let th = theme(cx);
    let (accent, code_bg) = (th.accent, th.fill);
    let mut text = String::new();
    let mut hl: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut ranges = Vec::new();
    let mut hrefs: Vec<String> = Vec::new();
    for s in spans.iter().filter(|s| !s.text.is_empty()) {
        let r = text.len()..text.len() + s.text.len();
        text.push_str(&s.text);
        if let Some(style) = run_style(s, accent, code_bg) {
            hl.push((r.clone(), style));
        }
        if let Some(h) = &s.href {
            ranges.push(r);
            hrefs.push(h.clone());
        }
    }
    if let Some(sel) = local(&ink.select, base, text.len()) {
        hl = overlay(hl, sel, ink.color);
    }
    let shown = if upper { shown_upper(&text) } else { text };
    let styled = StyledText::new(SharedString::from(shown)).with_highlights(hl);
    record(ink, base, styled.layout().clone());
    if ranges.is_empty() {
        return styled.into_any_element();
    }
    let link = ink.link.clone();
    InteractiveText::new(id, styled)
        .on_click(ranges, move |ix, window: &mut Window, cx: &mut App| {
            if let Some(h) = hrefs.get(ix) {
                link(h, window, cx);
            }
        })
        .into_any_element()
}

pub fn code_text(text: &str, ink: &Ink) -> AnyElement {
    let shown = if text.is_empty() { " " } else { text };
    let mut hl = Vec::new();
    if let Some(sel) = local(&ink.select, 0, text.len()) {
        hl = overlay(hl, sel, ink.color);
    }
    let styled = StyledText::new(SharedString::from(shown.to_owned())).with_highlights(hl);
    record(ink, 0, styled.layout().clone());
    styled.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bold() -> HighlightStyle {
        HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() }
    }

    #[test]
    fn the_selection_paints_over_styled_runs_without_losing_them() {
        let out = overlay(vec![(2..6, bold())], 4..9, gpui::red());
        let ranges: Vec<_> = out.iter().map(|(r, _)| r.clone()).collect();
        assert_eq!(ranges, [2..4, 4..6, 6..9]);
        assert!(out[0].1.background_color.is_none() && out[0].1.font_weight.is_some());
        assert!(out[1].1.background_color.is_some() && out[1].1.font_weight.is_some());
        assert!(out[2].1.background_color.is_some() && out[2].1.font_weight.is_none());
    }

    #[test]
    fn shown_upper_keeps_every_byte_offset() {
        for text in ["Tên cột", "Mô tả ngắn", "straße", "ǆ ǰ", "plain", "İstanbul", ""] {
            let up = shown_upper(text);
            assert_eq!(up.len(), text.len(), "{text}");
            assert_eq!(up.chars().count(), text.chars().count(), "{text}");
            for (i, _) in text.char_indices() {
                assert!(up.is_char_boundary(i), "{text} at {i}");
            }
        }
        assert_eq!(shown_upper("Tên cột a"), "TÊN CỘT A");
    }

    #[test]
    fn a_row_selection_maps_into_each_cell_of_a_table_row() {
        let sel = Some(3..9);
        assert_eq!(local(&sel, 0, 4), Some(3..4));
        assert_eq!(local(&sel, 5, 3), Some(0..3));
        assert_eq!(local(&sel, 10, 3), None);
        assert_eq!(local(&None, 0, 4), None);
    }
}
