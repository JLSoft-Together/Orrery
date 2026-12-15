use crate::ui::fonts;
use crate::ui::theme::{hsla, mix, theme};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Div, ElementId, HighlightStyle, SharedString, Stateful, StyledText, div, prelude::*};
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
}

pub fn code_line(id: impl Into<ElementId>, line: CodeLine<'_>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (bg, ink) = match line.tone {
        LineTone::Plain => (None, th.ink),
        LineTone::Added => (Some(mix(th.surface, th.diff_add, 0.16)), th.ink),
        LineTone::Removed => (Some(mix(th.surface, th.diff_del, 0.16)), th.ink),
        LineTone::Hunk => (Some(th.fill), th.ink_muted),
        LineTone::Meta => (None, th.ink_faint),
        LineTone::Target => (Some(th.fill_strong), th.ink),
    };
    let mut row = div().id(id).h(Size::CODE_ROW).w_full().flex().items_center().font(fonts::mono()).text_size(Type::SM).whitespace_nowrap().overflow_hidden();
    if let Some(bg) = bg {
        row = row.bg(bg);
    }
    for g in line.gutters {
        let label = g.map(|n| n.to_string()).unwrap_or_default();
        row = row.child(div().w(Size::GUTTER).flex_none().pr(Space::MD).text_right().text_color(th.ink_faint).child(SharedString::from(label)));
    }
    let sign = match line.tone {
        LineTone::Added => "+",
        LineTone::Removed => "-",
        _ => "",
    };
    let marker = if line.tone == LineTone::Added { th.diff_add } else { th.diff_del };
    row = row.child(div().w(Space::LG).flex_none().text_color(marker).child(SharedString::from(sign)));
    let (find, active) = (hsla(th.term.find_match), hsla(th.term.find_active));
    let mut hl: Vec<(Range<usize>, HighlightStyle)> = line
        .marks
        .iter()
        .filter(|r| r.end <= line.text.len() && line.text.is_char_boundary(r.start) && line.text.is_char_boundary(r.end))
        .map(|r| (r.clone(), HighlightStyle { background_color: Some(if Some(r) == line.current.as_ref() { active } else { find }), ..Default::default() }))
        .collect();
    hl.sort_by_key(|(r, _)| r.start);
    hl.dedup_by(|b, a| b.0.start < a.0.end);
    let text = StyledText::new(SharedString::from(line.text.to_owned())).with_highlights(hl);
    row.child(div().flex_1().min_w_0().text_color(ink).child(text))
}
