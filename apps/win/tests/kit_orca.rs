use super::kit_orca_support;

use gpui::{IntoElement, TestAppContext, div, prelude::*, px};
use kit_orca_support::{bounds, near, stage, wh};
use orrery_win::ui::icons::Icon;
use orrery_win::ui::kit::{self, ButtonKind, CheckState, Toggle, ToggleKind, ToggleModel};
use orrery_win::ui::theme::ThemeId;

#[gpui::test]
fn default_buttons_use_the_orca_heights(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralDark, cx, |_, cx| {
        div()
            .flex()
            .child(kit::button("a", None, "Save", ButtonKind::Primary, true, cx).debug_selector(|| "plain".into()))
            .child(kit::icon_button("b", Icon::Close, cx).debug_selector(|| "icon".into()))
            .into_any_element()
    });
    near("button", bounds(cx, "plain").size.height, 32.0);
    assert_eq!(wh(cx, "icon"), (24.0, 24.0));
}

#[gpui::test]
fn menu_rows_are_26_and_popovers_pad_6(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        div()
            .flex()
            .child(
                kit::popover(cx)
                    .debug_selector(|| "pop".into())
                    .w(px(220.0))
                    .child(kit::menu_item("m", false, cx).debug_selector(|| "row".into()).child(kit::icon(Icon::Copy, kit::Tone::Secondary, cx)).child(kit::truncate("Copy path")).child(kit::kbd("F2", cx)))
                    .child(kit::menu_item("m2", true, cx).debug_selector(|| "two".into()).child(div().flex().flex_col().child(kit::body("Title", cx)).child(kit::caption("Đường dẫn ổ", cx)))),
            )
            .into_any_element()
    });
    let (pop, row) = (bounds(cx, "pop"), bounds(cx, "row"));
    near("menu row", row.size.height, 26.0);
    near("menu pad", row.origin.x - pop.origin.x, 7.0);
    assert!(bounds(cx, "two").size.height >= px(32.0));
}

#[gpui::test]
fn toggles_match_the_orca_sizes(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        let t = |kind| Toggle::new("t", ToggleModel::new(kind, CheckState::On));
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(kit::switch("s", true, true, cx).debug_selector(|| "switch".into()))
            .child(kit::checkbox("c", true, true, cx).debug_selector(|| "check".into()))
            .child(kit::radio(true, cx).debug_selector(|| "radio".into()))
            .child(div().debug_selector(|| "t-switch".into()).child(t(ToggleKind::Switch)))
            .child(div().debug_selector(|| "t-check".into()).child(t(ToggleKind::Checkbox)))
            .child(div().debug_selector(|| "t-radio".into()).child(t(ToggleKind::Radio)))
            .into_any_element()
    });
    for (id, want) in [("switch", (36.0, 20.0)), ("check", (16.0, 16.0)), ("radio", (16.0, 16.0)), ("t-switch", (36.0, 20.0)), ("t-check", (16.0, 16.0)), ("t-radio", (16.0, 16.0))] {
        assert_eq!(wh(cx, id), want, "{id}");
    }
}

#[gpui::test]
fn keycaps_and_segments_match_orca(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralDark, cx, |_, cx| {
        div()
            .flex()
            .items_start()
            .child(kit::kbd("K", cx).debug_selector(|| "key".into()))
            .child(kit::segmented(cx).debug_selector(|| "seg".into()).child(kit::segment("x", "One", true, cx).debug_selector(|| "cell".into())))
            .into_any_element()
    });
    assert_eq!(wh(cx, "key"), (24.0, 20.0));
    near("segmented", bounds(cx, "seg").size.height, 28.0);
    near("segment", bounds(cx, "cell").size.height, 24.0);
}

#[gpui::test]
fn every_button_size_keeps_its_height_and_grows_with_its_label(cx: &mut TestAppContext) {
    use orrery_win::ui::kit::{Button, ButtonSize};
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        let free = ButtonSize::ALL.map(|s| div().debug_selector(move || format!("free-{s:?}")).child(kit::button_sized(("f", s as usize), Some(Icon::Plus), "Thêm", ButtonKind::Secondary, s, true, cx)));
        let built = ButtonSize::ALL.map(|s| Button::new(format!("{s:?}"), "Thêm").size(s));
        let icons = ButtonSize::ALL.map(|s| div().debug_selector(move || format!("icon-{s:?}")).child(kit::icon_button_sized(("i", s as usize), Icon::Close, s, cx)));
        div().flex().items_start().children(free).children(built).children(icons).child(Button::new("long", "Thêm phiên mới vào dự án")).into_any_element()
    });
    for (free, built, icon, h) in [
        ("free-Lg", "kit.button.Lg", "icon-Lg", 36.0),
        ("free-Md", "kit.button.Md", "icon-Md", 32.0),
        ("free-Sm", "kit.button.Sm", "icon-Sm", 28.0),
        ("free-Xs", "kit.button.Xs", "icon-Xs", 24.0),
    ] {
        near(free, bounds(cx, free).size.height, h);
        near(built, bounds(cx, built).size.height, h);
        assert_eq!(wh(cx, icon), (h, h), "{icon}");
    }
    assert!(bounds(cx, "kit.button.long").size.width > bounds(cx, "kit.button.Md").size.width);
}

#[gpui::test]
fn a_context_menu_pads_6_and_a_long_one_stays_in_the_window(cx: &mut TestAppContext) {
    use std::cell::Cell;
    use std::rc::Rc;
    let count = Rc::new(Cell::new(3usize));
    let n = count.clone();
    let cx = stage(ThemeId::NeutralDark, cx, move |_, cx| {
        let rows = (0..n.get()).map(|i| kit::menu_item(("row", i), false, cx).when(i == 0, |d| d.debug_selector(|| "first".into())).child("Item"));
        let col = div().flex().flex_col().children(rows);
        kit::context_menu(gpui::point(px(300.0), px(400.0)), col, cx)
    });
    let (menu, first) = (bounds(cx, "kit.floating"), bounds(cx, "first"));
    near("pad x", first.origin.x - menu.origin.x, 7.0);
    near("pad y", first.origin.y - menu.origin.y, 7.0);
    near("height", menu.size.height, 3.0 * 26.0 + 14.0);
    count.set(80);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let menu = bounds(cx, "kit.floating");
    assert!(menu.origin.y >= px(0.0) && menu.bottom() <= px(700.0), "{menu:?}");
    near("long row", bounds(cx, "first").size.height, 26.0);
}

#[gpui::test]
fn the_menu_component_is_at_least_176_wide_with_26_rows(cx: &mut TestAppContext) {
    use orrery_win::ui::kit::{Menu, MenuEntry};
    cx.update(|cx| cx.set_global(orrery_win::ui::theme::Theme::load(ThemeId::NeutralLight)));
    let (_, cx) = cx.add_window_view(|_, cx| Menu::new("m", vec![MenuEntry::item("a", "Copy").with_keys("Ctrl+C"), MenuEntry::Separator, MenuEntry::item("b", "Off").disabled()], cx));
    cx.run_until_parked();
    near("min width", bounds(cx, "kit.menu.m.level0").size.width, 176.0);
    near("row", bounds(cx, "kit.menu.m.a").size.height, 26.0);
    near("off row", bounds(cx, "kit.menu.m.b").size.height, 26.0);
    let gap = bounds(cx, "kit.menu.m.b").origin.y - bounds(cx, "kit.menu.m.a").bottom();
    near("rule", gap, 13.0);
}

#[gpui::test]
fn compact_switch_badges_and_keys_match_orca(cx: &mut TestAppContext) {
    use orrery_win::ui::kit::{Chip, ChipTone};
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        div()
            .flex()
            .items_start()
            .child(kit::switch_compact("s", false, true, cx).debug_selector(|| "small".into()))
            .child(Chip::new("c", ChipTone::Done, "Done"))
            .child(kit::tone_chip(None, "Gone", kit::Tone::Primary, cx).debug_selector(|| "tone".into()))
            .child(kit::tag("main", cx).debug_selector(|| "tag".into()))
            .child(kit::kbd("Ctrl+Shift+K", cx).debug_selector(|| "keys".into()))
            .into_any_element()
    });
    assert_eq!(wh(cx, "small"), (24.0, 14.0));
    near("badge", bounds(cx, "kit.chip.c").size.height, 22.0);
    near("tone", bounds(cx, "tone").size.height, 22.0);
    near("tag", bounds(cx, "tag").size.height, 16.0);
    near("keys", bounds(cx, "keys").size.height, 20.0);
    assert!(bounds(cx, "keys").size.width > px(60.0));
}

#[test]
fn every_status_has_an_icon_and_words_in_both_languages() {
    use orrery_win::vm::status::Status;
    let read = |l: &str| std::fs::read_to_string(format!("{}/i18n/{l}.json", env!("CARGO_MANIFEST_DIR"))).expect("i18n");
    let (en, vi) = (read("en"), read("vi"));
    for s in [Status::Waiting, Status::Error, Status::Working, Status::Idle, Status::Done, Status::Stale, Status::Unknown] {
        assert!(!s.icon().name().is_empty());
        let key = format!("\"{}\":", s.key());
        assert!(en.contains(&key) && vi.contains(&key), "{key}");
    }
}

#[gpui::test]
fn fields_match_the_orca_heights(cx: &mut TestAppContext) {
    use gpui::AppContext;
    use orrery_win::ui::kit::{FieldSize, Select, SelectModel, SelectOption, TextArea, TextInput};
    let (big, small, pick, area) = cx.update(|cx| {
        cx.set_global(orrery_win::ui::theme::Theme::load(ThemeId::NeutralDark));
        let options = vec![SelectOption::new("a", "Alpha")];
        (
            cx.new(|cx| TextInput::new("Name".into(), None, cx).named("big").framed(FieldSize::Lg)),
            cx.new(|cx| TextInput::new("Name".into(), None, cx).named("small").framed(FieldSize::Sm)),
            cx.new(|cx| Select::new("pick", "Pick", SelectModel::new(options, None, false), cx)),
            cx.new(|cx| TextArea::new("area", "Prompt".into(), cx)),
        )
    });
    let opener = pick.clone();
    let cx = stage(ThemeId::NeutralDark, cx, move |_, _| {
        div().w(px(300.0)).flex().flex_col().child(big.clone()).child(small.clone()).child(area.clone()).child(pick.clone()).into_any_element()
    });
    near("input", bounds(cx, "kit.input.big").size.height, 36.0);
    near("small input", bounds(cx, "kit.input.small").size.height, 28.0);
    near("textarea", bounds(cx, "kit.textarea.area").size.height, 64.0);
    near("select", bounds(cx, "kit.select.pick").size.height, 36.0);
    cx.update(|window, cx| window.focus(&gpui::Focusable::focus_handle(&opener, cx), cx));
    cx.simulate_keystrokes("enter");
    near("select row", bounds(cx, "kit.select.pick.a").size.height, 32.0);
}
