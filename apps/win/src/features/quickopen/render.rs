use crate::ui::kit::quick_look as look;
use super::view::{QuickOpenView, QuickPhase};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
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
        let th = theme(cx);
        let hover = th.hover;
        let base = div()
            .id(("qo-row", i))
            .debug_selector(move || format!("qo-row-{i}"))
            .h(look::ROW_H)
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .gap(look::ROW_GAP)
            .px(look::ROW_PAD_X)
            .rounded(look::ROW_RADIUS)
            .text_size(look::ROW_TEXT)
            .whitespace_nowrap()
            .overflow_hidden()
            .cursor_pointer();
        let base = if i == self.list.selected { base.bg(th.extra.palette_selected).text_color(th.ink) } else { base.text_color(th.ink).hover(move |s| s.bg(hover)) };
        let mut row = base
            .child(kit::icon(Icon::File, Tone::Tertiary, cx).size(look::ROW_ICON))
            .child(runs_el(&name, accent, false).flex_none())
            .child(runs_el(&dir, accent, false).flex_1().text_color(th.ink_muted));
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
            QuickPhase::Loading => kit::shimmer(5, cx).p(look::LIST_PAD).into_any_element(),
            QuickPhase::Failed(e) => note(e.key(), cx),
            QuickPhase::Ready if self.list.is_empty() => note("quick.none", cx),
            QuickPhase::Ready => {
                let mut list = div().id("qo-list").max_h(look::LIST_MAX).p(look::LIST_PAD).flex().flex_col().overflow_hidden();
                for i in self.list.window() {
                    list = list.child(self.row(i, cx));
                }
                list.into_any_element()
            }
        }
    }
}

impl Render for QuickOpenView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx);
        let (line, floating) = (th.line, th.extra.floating_line);
        let chip = self.list.result.line.map(|n| kit::tag(t_args(cx, "quick.line", &[("line", n.to_string())]), cx));
        let count = t_args(cx, "quick.count", &[("shown", self.list.len().to_string()), ("total", self.total.to_string())]);
        let cut = self.truncated.then(|| kit::caption(t(cx, "quick.cut"), cx).px(Space::MD).pb(Space::XS));
        let field = div()
            .id("quick-field")
            .debug_selector(|| "quick-field".into())
            .h(look::FIELD_H)
            .flex_none()
            .px(look::FIELD_PAD_X)
            .border_b_1()
            .border_color(line)
            .flex()
            .items_center()
            .gap(Space::XS)
            .child(div().flex_1().min_w_0().child(self.input.clone()))
            .children(chip);
        let keys = div()
            .flex()
            .items_center()
            .gap(look::FOOT_GAP)
            .child(kit::kbd_compact("Enter", cx))
            .child(t(cx, "quick.foot.open"))
            .child(kit::kbd_compact("Esc", cx))
            .child(t(cx, "quick.foot.close"))
            .child(kit::kbd_compact("\u{2191}\u{2193}", cx))
            .child(t(cx, "quick.foot.move"));
        let foot = div()
            .id("quick-foot")
            .debug_selector(|| "quick-foot".into())
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .px(look::FOOT_PAD_X)
            .py(look::FOOT_PAD_Y)
            .border_t_1()
            .border_color(line.opacity(look::FOOT_LINE_ALPHA))
            .text_size(look::FOOT_TEXT)
            .text_color(theme(cx).ink_muted)
            .child(count)
            .child(keys);
        kit::popover(cx)
            .id("quick-open")
            .debug_selector(|| "quick-open".into())
            .key_context("QuickOpen")
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(look::W.min(window.viewport_size().width * look::W_SHARE))
            .p_0()
            .rounded(look::RADIUS)
            .border_color(floating)
            .child(field)
            .child(self.body(cx))
            .children(cut)
            .child(foot)
    }
}
