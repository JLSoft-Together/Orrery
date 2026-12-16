use gpui::{AnyElement, Context, FocusHandle, IntoElement, Render, TestAppContext, Window, div, prelude::*};
use orrery_win::ui::kit::{
    Button, ButtonKind, CheckState, Chip, ChipTone, Select, SelectEvent, SelectModel, SelectOption, SegItem, SegRole, Segmented, SegmentedModel, Slider, SliderModel, TextArea, TextAreaEvent, TextInput, Toggle,
    ToggleKind, ToggleModel,
};
use orrery_win::ui::theme::{Theme, ThemeId};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Button,
    Toggle,
    Slider,
    Segmented,
    Chips,
}

struct Atoms {
    mode: Mode,
    focus: FocusHandle,
    hits: Rc<Cell<u32>>,
    disabled: bool,
    loading: bool,
    toggle: ToggleModel,
    slider: SliderModel,
    seg: SegmentedModel,
}

impl Render for Atoms {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let hits = self.hits.clone();
        let el: AnyElement = match self.mode {
            Mode::Button => Button::new("go", "Go")
                .kind(ButtonKind::Primary)
                .focus(self.focus.clone())
                .disabled(self.disabled)
                .loading(self.loading)
                .on_click(move |_, _| hits.set(hits.get() + 1))
                .into_any_element(),
            Mode::Toggle => Toggle::new("t", self.toggle)
                .focus(self.focus.clone())
                .on_change(move |st, _, cx| {
                    me.update(cx, |a, cx| {
                        a.toggle.state = st;
                        cx.notify();
                    })
                })
                .into_any_element(),
            Mode::Slider => Slider::new("s", self.slider)
                .focus(self.focus.clone())
                .on_change(move |v, _, cx| {
                    me.update(cx, |a, cx| {
                        a.slider.value = v;
                        cx.notify();
                    })
                })
                .into_any_element(),
            Mode::Segmented => Segmented::new("seg", self.seg.clone())
                .focus(self.focus.clone())
                .on_select(move |i, _, cx| {
                    me.update(cx, |a, cx| {
                        a.seg.selected = i;
                        cx.notify();
                    })
                })
                .into_any_element(),
            Mode::Chips => div().children(ChipTone::ALL.map(|t| Chip::new(t.key(), t, t.key()))).into_any_element(),
        };
        div().size_full().child(el)
    }
}

fn atoms(mode: Mode, cx: &mut TestAppContext) -> (gpui::Entity<Atoms>, &mut gpui::VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (view, vcx) = cx.add_window_view(|window, cx| {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Atoms {
            mode,
            focus,
            hits: Rc::new(Cell::new(0)),
            disabled: false,
            loading: false,
            toggle: ToggleModel::new(ToggleKind::Switch, CheckState::Off),
            slider: SliderModel::new(0.0, 100.0, 5.0, 50.0),
            seg: SegmentedModel::new(vec![SegItem::new("a", "A"), SegItem::new("b", "B").disabled(), SegItem::new("c", "C")], 0, SegRole::Radiogroup),
        }
    });
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui::test]
fn button_space_and_enter_activate(cx: &mut TestAppContext) {
    let (v, cx) = atoms(Mode::Button, cx);
    cx.simulate_keystrokes("space");
    cx.simulate_keystrokes("enter");
    assert_eq!(v.read_with(cx, |a, _| a.hits.get()), 2);
    cx.simulate_keystrokes("a");
    assert_eq!(v.read_with(cx, |a, _| a.hits.get()), 2);
}

#[gpui::test]
fn button_disabled_and_loading_ignore_keys(cx: &mut TestAppContext) {
    let (v, cx) = atoms(Mode::Button, cx);
    v.update(cx, |a, cx| {
        a.disabled = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("space enter");
    v.update(cx, |a, cx| {
        a.disabled = false;
        a.loading = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("space enter");
    assert_eq!(v.read_with(cx, |a, _| a.hits.get()), 0);
}

#[gpui::test]
fn switch_toggles_with_space(cx: &mut TestAppContext) {
    let (v, cx) = atoms(Mode::Toggle, cx);
    cx.simulate_keystrokes("space");
    assert_eq!(v.read_with(cx, |a, _| a.toggle.state), CheckState::On);
    cx.simulate_keystrokes("space");
    assert_eq!(v.read_with(cx, |a, _| a.toggle.state), CheckState::Off);
}

#[gpui::test]
fn disabled_toggle_ignores_space(cx: &mut TestAppContext) {
    let (v, cx) = atoms(Mode::Toggle, cx);
    v.update(cx, |a, cx| {
        a.toggle.disabled = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("space");
    assert_eq!(v.read_with(cx, |a, _| a.toggle.state), CheckState::Off);
}

#[gpui::test]
fn mixed_checkbox_becomes_on(cx: &mut TestAppContext) {
    let (v, cx) = atoms(Mode::Toggle, cx);
    v.update(cx, |a, cx| {
        a.toggle = ToggleModel::new(ToggleKind::Checkbox, CheckState::Mixed);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("space");
    assert_eq!(v.read_with(cx, |a, _| a.toggle.state), CheckState::On);
}

#[gpui::test]
fn slider_arrows_home_end(cx: &mut TestAppContext) {
    let (v, cx) = atoms(Mode::Slider, cx);
    cx.simulate_keystrokes("right");
    assert_eq!(v.read_with(cx, |a, _| a.slider.value), 55.0);
    cx.simulate_keystrokes("shift-left");
    assert_eq!(v.read_with(cx, |a, _| a.slider.value), 5.0);
    cx.simulate_keystrokes("end");
    assert_eq!(v.read_with(cx, |a, _| a.slider.value), 100.0);
    cx.simulate_keystrokes("home");
    assert_eq!(v.read_with(cx, |a, _| a.slider.value), 0.0);
}

#[gpui::test]
fn segmented_arrows_skip_disabled(cx: &mut TestAppContext) {
    let (v, cx) = atoms(Mode::Segmented, cx);
    cx.simulate_keystrokes("right");
    assert_eq!(v.read_with(cx, |a, _| a.seg.selected), 2);
    cx.simulate_keystrokes("right");
    assert_eq!(v.read_with(cx, |a, _| a.seg.selected), 0);
    cx.simulate_keystrokes("left");
    assert_eq!(v.read_with(cx, |a, _| a.seg.selected), 2);
}

#[gpui::test]
fn eight_chip_tones_render_on_every_theme(cx: &mut TestAppContext) {
    let (_, cx) = atoms(Mode::Chips, cx);
    for id in ThemeId::ALL {
        cx.update(|_, cx| orrery_win::ui::theme::set_theme(id, cx));
        cx.run_until_parked();
    }
}

fn select_view(searchable: bool, cx: &mut TestAppContext) -> (gpui::Entity<Select>, &mut gpui::VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let options = vec![SelectOption::new("a", "Alpha"), SelectOption::new("b", "Beta").disabled(), SelectOption::new("c", "Charlie"), SelectOption::new("d", "Bravo")];
    let (sel, vcx) = cx.add_window_view(|window, cx| {
        let s = Select::new("pick", "Chọn", SelectModel::new(options, None, searchable), cx);
        window.focus(&gpui::Focusable::focus_handle(&s, cx), cx);
        s
    });
    vcx.run_until_parked();
    (sel, vcx)
}

#[gpui::test]
fn select_opens_navigates_and_commits(cx: &mut TestAppContext) {
    let (sel, cx) = select_view(false, cx);
    let changed = Rc::new(Cell::new(0));
    let seen = changed.clone();
    cx.update(|_, cx| {
        cx.subscribe(&sel, move |_, ev: &SelectEvent, _| {
            let SelectEvent::Changed(_) = ev;
            seen.set(seen.get() + 1);
        })
        .detach()
    });
    cx.simulate_keystrokes("down");
    assert!(sel.read_with(cx, |s, _| s.model().open));
    cx.simulate_keystrokes("down enter");
    assert_eq!(sel.read_with(cx, |s, _| s.value()).as_deref(), Some("c"));
    assert!(!sel.read_with(cx, |s, _| s.model().open));
    assert_eq!(changed.get(), 1);
}

#[gpui::test]
fn select_escape_closes_without_change_and_typeahead_works(cx: &mut TestAppContext) {
    let (sel, cx) = select_view(false, cx);
    cx.simulate_keystrokes("enter escape");
    assert!(!sel.read_with(cx, |s, _| s.model().open));
    assert_eq!(sel.read_with(cx, |s, _| s.value()), None);
    cx.simulate_keystrokes("enter b");
    assert_eq!(sel.read_with(cx, |s, _| s.model().active), Some(3));
}

#[gpui::test]
fn combobox_filters_by_typing_and_reports_no_results(cx: &mut TestAppContext) {
    let (sel, cx) = select_view(true, cx);
    cx.simulate_keystrokes("enter c h");
    assert_eq!(sel.read_with(cx, |s, _| s.model().visible()), vec![2]);
    cx.simulate_keystrokes("z");
    assert!(sel.read_with(cx, |s, _| s.model().no_results()));
    cx.simulate_keystrokes("enter");
    assert_eq!(sel.read_with(cx, |s, _| s.value()), None);
    cx.simulate_keystrokes("backspace enter");
    assert_eq!(sel.read_with(cx, |s, _| s.value()).as_deref(), Some("c"));
}

fn search_input(cx: &mut TestAppContext) -> (gpui::Entity<TextInput>, &mut gpui::VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (input, vcx) = cx.add_window_view(|window, cx| {
        let i = TextInput::search("Tìm".into(), "find", cx);
        window.focus(&gpui::Focusable::focus_handle(&i, cx), cx);
        i
    });
    vcx.run_until_parked();
    (input, vcx)
}

#[gpui::test]
fn search_input_types_and_escape_clears(cx: &mut TestAppContext) {
    let (input, cx) = search_input(cx);
    cx.simulate_input("abc");
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "abc");
    cx.simulate_keystrokes("escape");
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "");
    cx.simulate_keystrokes("escape");
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "");
}

#[gpui::test]
fn input_error_and_disabled_states(cx: &mut TestAppContext) {
    let (input, cx) = search_input(cx);
    input.update(cx, |i, cx| i.set_invalid(true, cx));
    assert!(input.read_with(cx, |i, _| i.is_invalid()));
    cx.simulate_input("x");
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "x");
    input.update(cx, |i, cx| i.set_disabled(true, cx));
    cx.simulate_input("y");
    cx.simulate_keystrokes("backspace");
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "x");
    input.update(cx, |i, cx| {
        i.set_disabled(false, cx);
        i.clear(cx);
    });
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "");
}

#[gpui::test]
fn textarea_newline_navigation_submit_and_cap(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let (area, cx) = cx.add_window_view(|window, cx| {
        let a = TextArea::new("prompt", "Nhập".into(), cx).max_lines(3);
        window.focus(&gpui::Focusable::focus_handle(&a, cx), cx);
        a
    });
    cx.run_until_parked();
    let submits = Rc::new(Cell::new(0));
    let seen = submits.clone();
    cx.update(|_, cx| {
        cx.subscribe(&area, move |_, ev: &TextAreaEvent, _| {
            if *ev == TextAreaEvent::Submit {
                seen.set(seen.get() + 1);
            }
        })
        .detach()
    });
    cx.simulate_input("ab");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("cd");
    assert_eq!(area.read_with(cx, |a, _| a.text().to_owned()), "ab\ncd");
    cx.simulate_keystrokes("up");
    cx.simulate_input("X");
    assert_eq!(area.read_with(cx, |a, _| a.text().to_owned()), "abX\ncd");
    cx.simulate_keystrokes("enter enter enter enter");
    assert_eq!(area.read_with(cx, |a, _| (a.line_count(), a.shown_lines())), (6, 3));
    cx.simulate_keystrokes("secondary-enter");
    assert_eq!(submits.get(), 1);
    assert_eq!(area.read_with(cx, |a, _| a.line_count()), 6);
}
