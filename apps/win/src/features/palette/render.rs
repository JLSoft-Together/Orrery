use super::scope::Scope;
use super::view::{Line, PaletteItem, PaletteView, Row, Section};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, e2e_id, e2e_part, mark, Tone};
use crate::ui::tokens::parts::Palette;
use crate::ui::tokens::{Size, Space, Type};
use gpui::Pixels;

fn shown_label(item: &PaletteItem, cx: &gpui::App) -> SharedString {
    match item.section {
        Section::Sessions | Section::Projects => SharedString::from(crate::vm::share::name(cx, &item.label)),
        _ => item.label.clone(),
    }
}

fn row_h() -> Pixels {
    Palette::ROW_PAD_Y * 2.0 + Type::MD_LINE
}
use gpui::{AnyElement, Context, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;

impl PaletteView {
    fn header_el(&self, sec: Option<Section>, cx: &mut Context<Self>) -> AnyElement {
        let label = sec.map_or_else(|| t(cx, "palette.files"), |s| t(cx, s.key()));
        div().h(row_h()).flex().items_end().child(kit::menu_section(label, cx)).into_any_element()
    }

    fn row_el(&self, pos: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.rows.get(pos).copied() else { return div().into_any_element() };
        let sel = pos == self.selected;
        let name = match row {
            Row::Item(ix) => shown_label(&self.items[ix], cx),
            Row::More(_, n) => t_args(cx, "palette.more", &[("count", n.to_string())]),
            Row::File(i) => SharedString::from(self.index.files.get(i).cloned().unwrap_or_default()),
        };
        let node = mark(e2e_part("row", "palette", &pos.to_string()), "option").label(name).value(if sel { "selected" } else { "" });
        let base = kit::menu_item(("palette-row", pos), sel, cx).h(row_h()).when(pos == 0, |r| r.debug_selector(|| "pal-row".into())).children(node).on_click(cx.listener(move |this, _, _, cx| this.activate(row, cx)));
        match row {
            Row::Item(ix) => {
                let item = &self.items[ix];
                base.child(kit::icon(item.icon, Tone::Secondary, cx))
                    .child(kit::truncate(shown_label(item, cx)))
                    .when_some(item.hint.clone(), |r, h| r.child(kit::kbd(h, cx)))
                    .into_any_element()
            }
            Row::More(_, n) => {
                base.child(kit::icon(Icon::More, Tone::Tertiary, cx)).child(kit::caption(t_args(cx, "palette.more", &[("count", n.to_string())]), cx)).into_any_element()
            }
            Row::File(i) => {
                let rel = self.index.files.get(i).cloned().unwrap_or_default();
                base.child(kit::icon(Icon::File, Tone::Secondary, cx)).child(kit::path_label(&rel, kit::path_chars(if self.wide { Palette::JUMP_W } else { Palette::W }, Size::GUTTER), cx)).into_any_element()
            }
        }
    }

    fn line_els(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|ix| self.lines.get(ix).copied())
            .map(|l| match l {
                Line::Header(sec) => self.header_el(sec, cx),
                Line::Row(pos) => self.row_el(pos, cx),
            })
            .collect()
    }

    fn list_el(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.rows.is_empty() {
            let key = match self.scope {
                Scope::Files if self.index.root.is_none() => "palette.noRoot",
                Scope::Files if self.index.loading => "palette.indexing",
                _ => "palette.empty",
            };
            return div()
                .debug_selector(|| "pal-empty".into())
                .w_full()
                .py(Palette::EMPTY_PAD_Y)
                .flex()
                .justify_center()
                .child(kit::caption(t(cx, key), cx).text_size(Palette::ROW_TEXT))
                .children(mark(e2e_id("empty", "palette"), "status"))
                .into_any_element();
        }
        let h = (row_h() * self.lines.len() as f32).min(Palette::LIST_MAX_MAIN);
        let list = uniform_list("palette-list", self.lines.len(), cx.processor(|this, r: Range<usize>, _, cx| this.line_els(r, cx))).track_scroll(&self.scroll).h(h);
        div().debug_selector(|| "pal-list".into()).child(list).children(mark(e2e_id("list", "palette"), "listbox").value(self.rows.len().to_string())).into_any_element()
    }

    fn tabs_el(&self, cx: &mut Context<Self>) -> AnyElement {
        let th = crate::ui::theme::theme(cx).clone();
        let mut chips = div().flex().items_center().gap(Space::XS);
        for s in Scope::TABS {
            let n = self.count(s);
            let on = s == self.scope;
            let label = SharedString::from(format!("{} {}", t(cx, s.key()), n));
            let node = mark(e2e_part("segmented", "palette-scope", s.name()), "tab").label(label.clone()).value(n.to_string());
            let chip = div()
                .id(s.id())
                .debug_selector(move || format!("pal-chip-{}", s.name()))
                .h(Palette::CHIP_H)
                .flex_none()
                .px(Palette::CHIP_PAD_X)
                .flex()
                .items_center()
                .rounded(Palette::CHIP_RADIUS)
                .text_size(Palette::CHIP_TEXT)
                .whitespace_nowrap()
                .cursor_pointer()
                .child(label)
                .children(node)
                .on_click(cx.listener(move |this, _, _, cx| this.set_tab(s, cx)));
            let ink = th.ink;
            let chip = if on { chip.bg(th.extra.menu_hover).text_color(th.ink) } else { chip.text_color(th.ink_muted).hover(move |h| h.text_color(ink)) };
            chips = chips.child(chip);
        }
        chips.into_any_element()
    }
}

impl Render for PaletteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cut = self.file_hits.1 || (self.scope == Scope::Files && self.index.cut);
        let clear = (!self.query.is_empty()).then(|| {
            let id = e2e_id("button", "palette-clear");
            kit::icon_button(id.clone(), Icon::Close, cx).on_click(cx.listener(|this, _, _, cx| this.set_query("", cx))).children(mark(id, "button").label(t(cx, "palette.clear")))
        });
        let input = div()
            .debug_selector(|| "pal-field".into())
            .h(Palette::FIELD_H)
            .border_b_1()
            .border_color(crate::ui::theme::theme(cx).line)
            .flex_none()
            .px(Space::XL)
            .flex()
            .items_center()
            .gap(Space::XS)
            .child(div().flex_1().min_w_0().child(self.input.clone()))
            .children(clear)
            .children(mark(e2e_id("input", "palette"), "combobox").value(self.query.clone()));
        kit::popover(cx)
            .id("palette")
            .key_context("Palette")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(super::layout::frame_width(self.wide, window.viewport_size().width))
            .p_0()
            .rounded(Palette::RADIUS)
            .debug_selector(|| "pal-frame".into())
            .child(input)
            .child(div().px(Space::MD).pt(Space::XS).child(self.tabs_el(cx)))
            .child(kit::rule(cx).my(Space::XS))
            .child(self.list_el(cx))
            .when(cut, |p| p.child(kit::caption(t(cx, "palette.filesCut"), cx).px(Space::MD).py(Space::XS)))
            .child(div().border_t_1().border_color(crate::ui::theme::theme(cx).line).px(Space::XL).py(Palette::FOOT_PAD_Y).flex().justify_end().child(kit::caption(t(cx, "palette.prefixHint"), cx).text_size(Palette::FOOT_TEXT).line_height(gpui::relative(Palette::FOOT_LINE))))
    }
}
