use super::view::FilesView;
use crate::ui::i18n::t;
use crate::ui::kit::{Tone, mono, notice};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use super::md_rows::MdRow;
use core_vm::markdown::{MdBlock, Span};
use gpui::{AnyElement, App, Context, FontStyle, FontWeight, HighlightStyle, InteractiveText, SharedString, StyledText, Window, div, list, prelude::*, relative};
use std::ops::Range;
use std::rc::Rc;

pub const MD_MAX_COLS: f32 = 768.0;

type LinkFn = Rc<dyn Fn(&str, &mut Window, &mut App)>;

fn inline(id: String, spans: &[Span], link: &LinkFn, cx: &App) -> AnyElement {
    let th = theme(cx);
    let (accent, code_bg) = (th.accent, th.fill);
    let mut text = String::new();
    let mut hl: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut ranges = Vec::new();
    let mut hrefs: Vec<String> = Vec::new();
    for s in spans.iter().filter(|s| !s.text.is_empty()) {
        let r = text.len()..text.len() + s.text.len();
        text.push_str(&s.text);
        if s.bold || s.italic || s.code || s.href.is_some() {
            let style = HighlightStyle {
                color: (s.code || s.href.is_some()).then_some(accent),
                font_weight: s.bold.then_some(FontWeight::BOLD),
                font_style: s.italic.then_some(FontStyle::Italic),
                background_color: s.code.then_some(code_bg),
                underline: s.href.is_some().then_some(gpui::UnderlineStyle { thickness: Size::HAIRLINE, color: Some(accent), wavy: false }),
                ..Default::default()
            };
            hl.push((r.clone(), style));
        }
        if let Some(h) = &s.href {
            ranges.push(r);
            hrefs.push(h.clone());
        }
    }
    let styled = StyledText::new(SharedString::from(text)).with_highlights(hl);
    if ranges.is_empty() {
        return styled.into_any_element();
    }
    let link = link.clone();
    InteractiveText::new(id, styled)
        .on_click(ranges, move |ix, window: &mut Window, cx: &mut App| {
            if let Some(h) = hrefs.get(ix) {
                link(h, window, cx);
            }
        })
        .into_any_element()
}

fn boxed(row: MdRow, cx: &App) -> gpui::Div {
    let th = theme(cx);
    let r = shape::radius(Corner::Control, cx);
    div()
        .w_full()
        .min_w_0()
        .border_l_1()
        .border_r_1()
        .border_color(th.line)
        .overflow_hidden()
        .when(row.first, |d| d.border_t_1().rounded_t(r))
        .when(row.last, |d| d.border_b_1().rounded_b(r))
}

fn table_row(row: MdRow, cells: &[Vec<Span>], weights: &[f64], link: &LinkFn, cx: &App) -> AnyElement {
    let th = theme(cx);
    let cell = |(c, spans): (usize, &Vec<Span>)| {
        div()
            .w(relative(weights.get(c).copied().unwrap_or(0.0) as f32))
            .min_w_0()
            .px(Space::MD)
            .py(Space::XS)
            .when(row.first, |d| d.font_weight(FontWeight::SEMIBOLD))
            .child(inline(format!("files.md.{}.{}.{c}", row.block, row.part), spans, link, cx))
    };
    boxed(row, cx)
        .flex()
        .text_size(Type::SM)
        .text_color(th.ink)
        .when(row.first, |d| d.bg(th.fill))
        .when(!row.first, |d| d.border_t_1())
        .children(cells.iter().enumerate().map(cell))
        .into_any_element()
}

fn block_row(row: MdRow, b: &MdBlock, link: &LinkFn, cx: &App) -> AnyElement {
    let th = theme(cx);
    let id = format!("files.md.{}.{}", row.block, row.part);
    match b {
        MdBlock::Heading { scale, spans, .. } => div().text_size(Type::BASE * (*scale as f32)).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(inline(id, spans, link, cx)).into_any_element(),
        MdBlock::Para { spans } => div().text_size(Type::BASE).text_color(th.ink).child(inline(id, spans, link, cx)).into_any_element(),
        MdBlock::Quote { spans } => div().pl(Space::XL).border_l_2().border_color(th.line_strong).text_size(Type::BASE).text_color(th.ink_muted).child(inline(id, spans, link, cx)).into_any_element(),
        MdBlock::Rule => div().h(Size::HAIRLINE).w_full().bg(th.line).into_any_element(),
        MdBlock::Code { lines, .. } => {
            let text = lines.get(row.part).filter(|l| !l.is_empty()).cloned().unwrap_or_else(|| " ".to_owned());
            boxed(row, cx)
                .px(Space::LG)
                .when(row.first, |d| d.pt(Space::MD))
                .when(row.last, |d| d.pb(Space::MD))
                .bg(th.canvas)
                .child(mono(SharedString::from(text), Tone::Primary, cx).whitespace_nowrap())
                .into_any_element()
        }
        MdBlock::List { items } => {
            let Some(it) = items.get(row.part) else { return div().into_any_element() };
            div()
                .flex()
                .gap(Space::MD)
                .text_size(Type::BASE)
                .text_color(th.ink)
                .child(div().flex_none().min_w(Space::X3L).text_color(th.ink_muted).child(SharedString::from(it.marker.clone())))
                .child(div().flex_1().min_w_0().child(inline(id, &it.spans, link, cx)))
                .into_any_element()
        }
        MdBlock::Table { head, rows, weights } => {
            let cells = if row.part == 0 { Some(head) } else { rows.get(row.part - 1) };
            cells.map_or_else(|| div().into_any_element(), |c| table_row(row, c, weights, link, cx))
        }
    }
}

impl FilesView {
    fn md_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        self.md_drawn += 1;
        let Some(doc) = self.doc.md.clone() else { return div().into_any_element() };
        let Some(row) = doc.rows.get(ix).copied() else { return div().into_any_element() };
        let Some(b) = doc.blocks.get(row.block) else { return div().into_any_element() };
        let entity = cx.entity();
        let link: LinkFn = Rc::new(move |href, _, cx| {
            let href = href.to_owned();
            entity.update(cx, |v, cx| v.open_link(&href, cx));
        });
        let end = ix + 1 == doc.rows.len();
        let in_list = matches!(b, MdBlock::List { .. }) && !row.last;
        div()
            .w_full()
            .child(
                div()
                    .w_full()
                    .max_w(Size::HAIRLINE * MD_MAX_COLS)
                    .mx_auto()
                    .px(Space::X4L)
                    .when(ix == 0, |d| d.pt(Space::X4L))
                    .when(row.last && !end, |d| d.pb(Space::LG))
                    .when(in_list, |d| d.pb(Space::XS))
                    .when(end, |d| d.pb(Space::X4L))
                    .child(block_row(row, b, &link, cx)),
            )
            .into_any_element()
    }

    pub(super) fn md_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let trimmed = self.doc.md.as_ref().is_some_and(|d| d.trimmed);
        let rows = list(self.doc.md_list.clone(), cx.processor(|this, ix: usize, _, cx| this.md_row(ix, cx))).size_full();
        div()
            .id("files-md")
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .children(trimmed.then(|| notice(t(cx, "files.md.trimmed"), cx).flex_none().mx(Space::LG)))
            .child(div().flex_1().min_h_0().child(rows))
            .into_any_element()
    }
}
