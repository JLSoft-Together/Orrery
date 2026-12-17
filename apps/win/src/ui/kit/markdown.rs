use super::e2e::{e2e_id, e2e_part};
use super::text::{Tone, mono};
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use core_vm::markdown::{Item, MdBlock, Span};
use gpui::{AnyElement, App, FontStyle, FontWeight, HighlightStyle, Hsla, InteractiveText, SharedString, StyledText, Window, div, prelude::*, px, relative};
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Runs {
    pub text: String,
    pub styles: Vec<(Range<usize>, RunStyle)>,
    pub links: Vec<(Range<usize>, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunStyle {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub link: bool,
}

pub fn runs(spans: &[Span]) -> Runs {
    let mut out = Runs::default();
    for s in spans {
        if s.text.is_empty() {
            continue;
        }
        let range = out.text.len()..out.text.len() + s.text.len();
        out.text.push_str(&s.text);
        if s.bold || s.italic || s.code || s.href.is_some() {
            out.styles.push((range.clone(), RunStyle { bold: s.bold, italic: s.italic, code: s.code, link: s.href.is_some() }));
        }
        if let Some(h) = &s.href {
            out.links.push((range, h.clone()));
        }
    }
    out
}

pub fn mono_holder(cx: &App) -> gpui::Div {
    div().text_size(Type::SM).text_color(theme(cx).ink).font(crate::ui::fonts::mono()).whitespace_nowrap()
}

fn highlights(r: &Runs, accent: Hsla, code_bg: Hsla) -> Vec<(Range<usize>, HighlightStyle)> {
    r.styles
        .iter()
        .map(|(range, st)| {
            let style = HighlightStyle {
                color: (st.link || st.code).then_some(accent),
                font_weight: st.bold.then_some(FontWeight::BOLD),
                font_style: st.italic.then_some(FontStyle::Italic),
                background_color: st.code.then_some(code_bg),
                underline: st.link.then(|| gpui::UnderlineStyle { thickness: px(1.0), color: Some(accent), wavy: false }),
                ..Default::default()
            };
            (range.clone(), style)
        })
        .collect()
}

fn inline(id: String, spans: &[Span], cx: &App) -> AnyElement {
    let th = theme(cx);
    let r = runs(spans);
    let styled = StyledText::new(SharedString::from(r.text.clone())).with_highlights(highlights(&r, th.accent, th.fill));
    let ranges: Vec<Range<usize>> = r.links.iter().map(|(a, _)| a.clone()).collect();
    let hrefs: Vec<String> = r.links.into_iter().map(|(_, h)| h).collect();
    InteractiveText::new(id, styled)
        .on_click(ranges, move |ix, _: &mut Window, cx: &mut App| {
            if let Some(h) = hrefs.get(ix) {
                cx.open_url(h);
            }
        })
        .into_any_element()
}

fn block(name: &str, ix: usize, b: &MdBlock, cx: &App) -> AnyElement {
    let th = theme(cx).clone();
    let id = |p: &str| format!("kit.markdown.{name}.{ix}.{p}");
    match b {
        MdBlock::Heading { scale, spans, .. } => div().id(e2e_part("markdown", name, &format!("{ix}.heading"))).text_size(Type::BASE * (*scale as f32)).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(inline(id("t"), spans, cx)).into_any_element(),
        MdBlock::Para { spans } => div().text_size(Type::BASE).text_color(th.ink).child(inline(id("t"), spans, cx)).into_any_element(),
        MdBlock::Quote { spans } => div().pl(Space::XL).border_l_2().border_color(th.line_strong).text_size(Type::BASE).text_color(th.ink_muted).child(inline(id("t"), spans, cx)).into_any_element(),
        MdBlock::Rule => div().h(Size::HAIRLINE).w_full().bg(th.line).into_any_element(),
        MdBlock::Code { lines, .. } => div()
            .id(e2e_part("markdown", name, &format!("{ix}.code")))
            .flex()
            .flex_col()
            .px(Space::LG)
            .py(Space::MD)
            .rounded(shape::radius(Corner::Control, cx))
            .border_1()
            .border_color(th.line)
            .bg(th.canvas)
            .overflow_hidden()
            .children(lines.iter().map(|l| mono(SharedString::from(if l.is_empty() { " ".to_owned() } else { l.clone() }), Tone::Primary, cx).whitespace_nowrap()))
            .into_any_element(),
        MdBlock::List { items } => div().flex().flex_col().gap(Space::XS).children(items.iter().enumerate().map(|(i, it): (usize, &Item)| {
            div()
                .flex()
                .gap(Space::MD)
                .text_size(Type::BASE)
                .text_color(th.ink)
                .child(div().flex_none().min_w(Space::X3L).text_color(th.ink_muted).child(SharedString::from(it.marker.clone())))
                .child(div().flex_1().min_w_0().child(inline(id(&format!("i{i}")), &it.spans, cx)))
        })).into_any_element(),
        MdBlock::Table { head, rows, weights } => {
            let cell = |c: usize, spans: &[Span], tag: String, bold: bool| {
                div().w(relative(weights.get(c).copied().unwrap_or(0.0) as f32)).min_w_0().px(Space::MD).py(Space::XS).when(bold, |d| d.font_weight(FontWeight::SEMIBOLD)).child(inline(tag, spans, cx))
            };
            let mut t = div().id(e2e_part("markdown", name, &format!("{ix}.table"))).flex().flex_col().rounded(shape::radius(Corner::Control, cx)).border_1().border_color(th.line).text_size(Type::SM).text_color(th.ink).overflow_hidden();
            t = t.child(div().flex().bg(th.fill).children(head.iter().enumerate().map(|(c, s)| cell(c, s, id(&format!("h{c}")), true))));
            for (r, row) in rows.iter().enumerate() {
                t = t.child(div().flex().border_t_1().border_color(th.line).children(row.iter().enumerate().map(|(c, s)| cell(c, s, id(&format!("r{r}c{c}")), false))));
            }
            t.into_any_element()
        }
    }
}

#[derive(IntoElement)]
pub struct Markdown {
    name: SharedString,
    blocks: Rc<Vec<MdBlock>>,
}

impl Markdown {
    pub fn new(name: impl Into<SharedString>, blocks: Rc<Vec<MdBlock>>) -> Markdown {
        Markdown { name: name.into(), blocks }
    }

    pub fn parse(name: impl Into<SharedString>, src: &str) -> Markdown {
        Markdown::new(name, Rc::new(core_vm::markdown::layout(src)))
    }
}

impl RenderOnce for Markdown {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div().id(e2e_id("markdown", &self.name)).flex().flex_col().gap(Space::LG).w_full().min_w_0();
        for (i, b) in self.blocks.iter().enumerate() {
            root = root.child(block(&self.name, i, b, cx));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_track_byte_ranges_of_styled_and_linked_spans() {
        let blocks = core_vm::markdown::layout("plain **bold** `c` [go](https://a.dev) é");
        let MdBlock::Para { spans } = &blocks[0] else { panic!() };
        let r = runs(spans);
        assert_eq!(r.text, "plain bold c go é");
        let bold = r.styles.iter().find(|(_, s)| s.bold).unwrap();
        assert_eq!(&r.text[bold.0.clone()], "bold");
        let code = r.styles.iter().find(|(_, s)| s.code).unwrap();
        assert_eq!(&r.text[code.0.clone()], "c");
        assert_eq!(r.links.len(), 1);
        assert_eq!(&r.text[r.links[0].0.clone()], "go");
        assert_eq!(r.links[0].1, "https://a.dev");
        assert!(r.text.is_char_boundary(r.text.len() - 2));
    }

    #[test]
    fn plain_text_has_no_styles() {
        let blocks = core_vm::markdown::layout("hello world");
        let MdBlock::Para { spans } = &blocks[0] else { panic!() };
        let r = runs(spans);
        assert!(r.styles.is_empty() && r.links.is_empty());
    }
}
