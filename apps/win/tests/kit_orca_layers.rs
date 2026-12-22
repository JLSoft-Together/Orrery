use super::kit_orca_support;

use gpui::{AnyElement, App, IntoElement, TestAppContext, div, prelude::*, px};
use kit_orca_support::{bounds, near, stage, wh};
use orrery_win::ui::icons::Icon;
use orrery_win::ui::kit::{self, Dialog, DialogSize, Empty, EmptyKind, ToastHost, ToastKind, ToastQueue, ToastSpec};
use orrery_win::ui::theme::{ThemeId, contrast_ratio, theme};

fn centered(el: impl IntoElement) -> AnyElement {
    div().absolute().inset_0().flex().items_center().justify_center().child(el).into_any_element()
}

fn tall() -> impl IntoElement {
    div().h(px(2000.0)).w_full().child("body")
}

fn save(cx: &App) -> impl IntoElement {
    kit::button("save", None, "Save", kit::ButtonKind::Primary, true, cx).debug_selector(|| "save".into())
}

#[gpui::test]
fn the_free_dialog_is_520_with_20_padding_and_scrolls_its_body(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        let body = div().debug_selector(|| "body".into()).child(tall());
        centered(kit::dialog(Icon::Folder, "Title", body, save(cx), cx).debug_selector(|| "dlg".into()))
    });
    let (dlg, body, foot) = (bounds(cx, "dlg"), bounds(cx, "body"), bounds(cx, "save"));
    near("width", dlg.size.width, 520.0);
    near("pad", body.origin.x - dlg.origin.x, 21.0);
    assert!(dlg.origin.y >= px(0.0) && dlg.bottom() <= px(700.0), "{dlg:?}");
    assert!(foot.bottom() < dlg.bottom() && foot.origin.y > dlg.origin.y, "{foot:?}");
    near("foot pad", dlg.bottom() - foot.bottom(), 21.0);
    near("body height", body.size.height, 2000.0);
}

#[gpui::test]
fn dialog_sizes_are_420_480_520_680(cx: &mut TestAppContext) {
    for (size, want) in [(DialogSize::Sm, 420.0), (DialogSize::Md, 480.0), (DialogSize::Lg, 520.0), (DialogSize::Xl, 680.0)] {
        let cx = stage(ThemeId::NeutralDark, cx, move |_, cx| Dialog::new("d", Icon::Folder, "Title", div().child("body"), save(cx)).size(size).on_close(|_, _| {}).into_any_element());
        let dlg = bounds(cx, "kit.dialog.d");
        near("width", dlg.size.width, want);
        let x = bounds(cx, "kit.dialog.d.close");
        near("close right", dlg.right() - x.center().x, 25.0);
        near("close top", x.center().y - dlg.origin.y, 25.0);
        assert!(bounds(cx, "save").bottom() < dlg.bottom());
    }
}

#[gpui::test]
fn a_tall_dialog_component_keeps_its_footer_and_the_x_closes_it(cx: &mut TestAppContext) {
    use std::cell::Cell;
    use std::rc::Rc;
    let closed = Rc::new(Cell::new(0));
    let sink = closed.clone();
    let cx = stage(ThemeId::NeutralDark, cx, move |_, cx| {
        let sink = sink.clone();
        Dialog::new("d", Icon::Folder, "Title", tall(), save(cx)).on_close(move |_, _| sink.set(sink.get() + 1)).into_any_element()
    });
    let dlg = bounds(cx, "kit.dialog.d");
    assert!(dlg.origin.y >= px(0.0) && dlg.bottom() <= px(700.0), "{dlg:?}");
    near("foot pad", dlg.bottom() - bounds(cx, "save").bottom(), 21.0);
    let at = bounds(cx, "kit.dialog.d.close").center();
    cx.simulate_click(at, gpui::Modifiers::none());
    assert_eq!(closed.get(), 1);
}

#[gpui::test]
fn a_toast_card_is_416_with_a_32_action_and_a_round_close(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralDark, cx, |_, _| {
        let mut q = ToastQueue::default();
        let mut spec = ToastSpec::new("t", ToastKind::Success, "Đã lưu").action("undo", "Hoàn tác");
        spec.body = Some("Bố cục mới".into());
        q.push(spec, 0);
        ToastHost::new(&q).on_action(|_, _, _| {}).on_dismiss(|_, _, _| {}).into_any_element()
    });
    let (card, close, act) = (bounds(cx, "kit.toast.t"), bounds(cx, "kit.toast.t.close"), bounds(cx, "kit.button.toast.t.action"));
    near("width", card.size.width, 416.0);
    near("right gap", px(1000.0) - card.right(), 16.0);
    near("bottom gap", px(700.0) - card.bottom(), 16.0);
    assert_eq!((close.size.width, close.size.height), (px(24.0), px(24.0)));
    assert!(close.origin.x < card.origin.x && close.origin.y < card.origin.y);
    near("action", act.size.height, 32.0);
    near("action bottom", card.bottom() - act.bottom(), 15.0);
}

#[gpui::test]
fn a_tooltip_waits_600ms_and_is_inverted(cx: &mut TestAppContext) {
    use std::time::Duration;
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        let b = kit::icon_button("b", Icon::Close, cx).debug_selector(|| "hover-me".into()).tooltip(kit::tip("Open".into()));
        div().p(px(100.0)).child(b).into_any_element()
    });
    let at = bounds(cx, "hover-me").center();
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(590));
    cx.run_until_parked();
    assert!(cx.debug_bounds("kit.tooltip").is_none());
    cx.executor().advance_clock(Duration::from_millis(20));
    cx.run_until_parked();
    near("height", bounds(cx, "kit.tooltip").size.height, 28.0);
    cx.update(|_, cx| {
        for id in ThemeId::ALL {
            orrery_win::ui::theme::set_theme(id, cx);
            let th = theme(cx);
            assert!(contrast_ratio(th.ink, th.canvas) >= 4.5, "{}", id.as_str());
        }
    });
}

#[gpui::test]
fn empty_states_draw_a_48_ring(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        div()
            .size_full()
            .flex()
            .child(div().w(px(400.0)).child(Empty::new("e", EmptyKind::Error, "Failed").body("Try again")))
            .child(div().w(px(400.0)).debug_selector(|| "free".into()).child(kit::empty_state(Icon::Inbox, "Nothing".into(), "Nothing here".into(), cx)))
            .into_any_element()
    });
    assert_eq!(wh(cx, "kit.empty.e.ring"), (48.0, 48.0));
    assert_eq!(wh(cx, "kit.empty.free.ring"), (48.0, 48.0));
}

fn over(top: gpui::Hsla, under: gpui::Hsla) -> gpui::Hsla {
    let a = top.a;
    orrery_win::ui::theme::mix(gpui::Hsla { a: 1.0, ..under }, gpui::Hsla { a: 1.0, ..top }, a)
}

#[test]
fn kit_text_stays_readable_on_every_theme() {
    use orrery_win::ui::theme::{Theme, hsla_of};
    let mut low = Vec::new();
    for id in ThemeId::ALL {
        let th = Theme::load(id);
        let raised = over(th.raised, th.canvas);
        let notice = over(th.extra.notice_bg, th.canvas);
        let track = over(hsla_of(th.tokens.seg_track), raised);
        let thumb = over(hsla_of(th.tokens.seg_thumb), track);
        let cap = over(th.control.opacity(0.7), raised);
        for (what, ink, bg) in [
            ("menu", th.ink, raised),
            ("menu hover", th.ink, over(th.extra.menu_hover, raised)),
            ("menu pressed", th.ink, over(th.fill_strong, raised)),
            ("menu keys", th.ink_muted, raised),
            ("menu danger", th.extra.menu_danger, raised),
            ("toast", th.ink, notice),
            ("toast body", th.ink_muted, notice),
            ("segment", kit::segment_ink(&th), track),
            ("segment on", hsla_of(th.tokens.seg_on_ink), thumb),
            ("keycap", th.ink_muted, cap),
            ("tooltip", th.canvas, th.ink),
            ("field", th.ink, over(kit::button_paint(kit::ButtonKind::Secondary, kit::ButtonState::Default, &th).bg, raised)),
        ] {
            let got = contrast_ratio(over(ink, bg), bg);
            if got < 4.5 {
                low.push(format!("{} {what} {got:.2}", id.as_str()));
            }
        }
    }
    assert!(low.is_empty(), "{low:#?}");
}
