use super::md_inline::{Ink, LinkFn, code_text, inline};
use super::look;
use super::md_rows::{MdRow, cell_bases};
use super::view::FilesView;
use crate::ui::i18n::t;
use crate::ui::kit::{self, notice};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use core_vm::markdown::{MdBlock, Span};
use gpui::{AnyElement, App, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, div, list, prelude::*, relative};
use std::rc::Rc;

pub const MD_MAX_COLS: f32 = 768.0;
const BODY_LINE: f32 = 1.7;
const HEAD_LINE: f32 = 1.3;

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

fn table_row(row: MdRow, cells: &[Vec<Span>], weights: &[f64], ink: &Ink, cx: &App) -> AnyElement {
    let th = theme(cx);
    let bases = cell_bases(cells);
    let cell = |(c, spans): (usize, &Vec<Span>)| {
        div()
            .w(relative(weights.get(c).copied().unwrap_or(0.0) as f32))
            .min_w_0()
            .px(Space::MD)
            .py(Space::XS)
            .when(row.first, |d| d.font_weight(FontWeight::SEMIBOLD))
            .child(inline(format!("files.md.{}.{}.{c}", row.block, row.part), spans, bases.get(c).copied().unwrap_or(0), ink, cx))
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

fn block_row(row: MdRow, b: &MdBlock, ink: &Ink, cx: &App) -> AnyElement {
    let th = theme(cx);
    let id = format!("files.md.{}.{}", row.block, row.part);
    match b {
        MdBlock::Heading { level, spans, .. } => div().text_size(Type::BASE * look::heading_scale(*level)).line_height(relative(HEAD_LINE)).font_weight(look::heading_weight(*level)).text_color(th.ink).child(inline(id, spans, 0, ink, cx)).into_any_element(),
        MdBlock::Para { spans } => div().text_size(Type::BASE).line_height(relative(BODY_LINE)).text_color(th.ink).child(inline(id, spans, 0, ink, cx)).into_any_element(),
        MdBlock::Quote { spans } => div().pl(Space::XL).border_l_2().border_color(th.line_strong).text_size(Type::BASE).line_height(relative(BODY_LINE)).text_color(th.ink_muted).child(inline(id, spans, 0, ink, cx)).into_any_element(),
        MdBlock::Rule => div().h(Size::HAIRLINE).w_full().bg(th.line).into_any_element(),
        MdBlock::Code { lines, .. } => {
            let text = lines.get(row.part).cloned().unwrap_or_default();
            boxed(row, cx)
                .px(Space::LG)
                .when(row.first, |d| d.pt(Space::MD))
                .when(row.last, |d| d.pb(Space::MD))
                .bg(th.canvas)
                .child(kit::mono_holder(cx).child(code_text(&text, ink)))
                .into_any_element()
        }
        MdBlock::List { items } => {
            let Some(it) = items.get(row.part) else { return div().into_any_element() };
            div()
                .flex()
                .gap(Space::MD)
                .text_size(Type::BASE)
                .line_height(relative(BODY_LINE))
                .text_color(th.ink)
                .child(div().flex_none().min_w(Space::X3L).text_color(th.ink_muted).child(gpui::SharedString::from(it.marker.clone())))
                .child(div().flex_1().min_w_0().child(inline(id, &it.spans, 0, ink, cx)))
                .into_any_element()
        }
        MdBlock::Table { head, rows, weights } => {
            let cells = if row.part == 0 { Some(head) } else { rows.get(row.part - 1) };
            cells.map_or_else(|| div().into_any_element(), |c| table_row(row, c, weights, ink, cx))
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
            entity.update(cx, |v, cx| v.click_link(&href, cx));
        });
        let len = match doc.items.get(ix) {
            Some(kit::DiffItem::Row(r)) => r.text.len(),
            _ => 0,
        };
        let select = self.fsel.sel.and_then(|s| s.span(ix, len)).filter(|r| r.start < r.end);
        let ink = Ink { link: &link, layouts: &self.md_layouts, row: ix, select, color: kit::diff_select_color(theme(cx)) };
        let end = ix + 1 == doc.rows.len();
        let in_list = matches!(b, MdBlock::List { .. }) && !row.last;
        div()
            .id(("files-md-row", ix))
            .w_full()
            .cursor_text()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| this.text_press(ix, ev, window, cx)))
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, window, cx| this.text_drag(ix, ev, window, cx)))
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
                    .child(block_row(row, b, &ink, cx)),
            )
            .into_any_element()
    }

    pub(super) fn md_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.md_layouts.borrow_mut().clear();
        let trimmed = self.doc.md.as_ref().is_some_and(|d| d.trimmed);
        let rows = list(self.doc.md_list.clone(), cx.processor(|this, ix: usize, _, cx| this.md_row(ix, cx))).size_full();
        let body = self.code_stage(div().size_full().child(rows).into_any_element(), cx);
        div()
            .id("files-md")
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .children(trimmed.then(|| notice(t(cx, "files.md.trimmed"), cx).flex_none().mx(Space::LG)))
            .child(div().flex_1().min_h_0().child(body))
            .into_any_element()
    }
}
