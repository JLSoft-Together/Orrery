use super::view::{QuickOpenView, QuickPhase};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::quick_open::path_runs;
use core_vm::search::fuzzy::Run;
use gpui::{AnyElement, ClickEvent, Context, Div, FontWeight, Hsla, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};

fn runs_el(runs: &[Run], accent: Hsla, bold: bool) -> Div {
    let mut d = div().flex().min_w_0().overflow_hidden().whitespace_nowrap();
    for r in runs {
        let piece = div().child(SharedString::from(r.text.clone()));
        let piece = if r.hit { piece.text_color(accent).font_weight(FontWeight::SEMIBOLD) } else if bold { piece.font_weight(FontWeight::MEDIUM) } else { piece };
        d = d.child(piece);
    }
    d
}

impl QuickOpenView {
    fn row(&self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(hit) = self.list.result.hits.get(i) else { return div().into_any_element() };
        let accent = theme(cx).accent;
        let (dir, name) = path_runs(&hit.path, &hit.positions);
        let mut row = kit::menu_item(("qo-row", i), i == self.list.selected, cx)
            .child(kit::icon(Icon::File, Tone::Secondary, cx))
            .child(runs_el(&name, accent, true).flex_none())
            .child(runs_el(&dir, accent, false).flex_1().text_color(theme(cx).ink_faint));
        if i < self.list.result.recent {
            row = row.child(kit::tag(t(cx, "quick.recent"), cx));
        }
        row.on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
            this.list.selected = i;
            this.commit(ev.modifiers().control, cx);
        }))
        .into_any_element()
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let note = |key: &str, cx: &mut Context<Self>| kit::caption(t(cx, key), cx).p(Space::MD).into_any_element();
        match self.phase {
            QuickPhase::NoRoot => note("quick.noRoot", cx),
            QuickPhase::Loading => kit::shimmer(5, cx).p(Space::MD).into_any_element(),
            QuickPhase::Failed(e) => note(e.key(), cx),
            QuickPhase::Ready if self.list.is_empty() => note("quick.none", cx),
            QuickPhase::Ready => {
                let mut list = div().id("qo-list").max_h(Size::PALETTE_LIST).flex().flex_col().overflow_hidden();
                for i in self.list.window() {
                    list = list.child(self.row(i, cx));
                }
                list.into_any_element()
            }
        }
    }
}

impl Render for QuickOpenView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chip = self.list.result.line.map(|n| kit::tag(t_args(cx, "quick.line", &[("line", n.to_string())]), cx));
        let count = t_args(cx, "quick.count", &[("shown", self.list.len().to_string()), ("total", self.total.to_string())]);
        let cut = self.truncated.then(|| kit::caption(t(cx, "quick.cut"), cx).px(Space::MD).pb(Space::XS));
        kit::popover(cx)
            .id("quick-open")
            .key_context("QuickOpen")
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::PALETTE_W)
            .child(div().px(Space::MD).flex().items_center().gap(Space::XS).child(div().flex_1().min_w_0().child(self.input.clone())).children(chip))
            .child(kit::rule(cx).my(Space::XS))
            .child(self.body(cx))
            .children(cut)
            .child(div().flex().items_center().justify_between().px(Space::MD).pt(Space::SM).child(kit::caption(t(cx, "quick.hint"), cx)).child(kit::caption(count, cx)))
    }
}
