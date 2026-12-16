use core_vm::motion::{Mode, Token};
use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};
use orrery_win::ui::kit::{Button, Segmented, SegItem, SegRole, SegmentedModel, Spinner, ToastHost, ToastKind, ToastQueue, ToastSpec};
use orrery_win::ui::motion::{self, SpinnerPlan};
use orrery_win::ui::theme::{Theme, ThemeId};

struct Gallery {
    loading: bool,
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut q = ToastQueue::default();
        q.push(ToastSpec::new("t", ToastKind::Info, "T"), 0);
        div()
            .child(Spinner::new("s", "Wait"))
            .child(Button::new("b", "Go").loading(self.loading))
            .child(Segmented::new("seg", SegmentedModel::new(vec![SegItem::new("a", "A"), SegItem::new("b", "B")], 0, SegRole::Radiogroup)))
            .child(ToastHost::new(&q))
    }
}

fn mount(mode: Option<Mode>, cx: &mut TestAppContext) -> gpui::Entity<Gallery> {
    cx.update(|cx| {
        cx.set_global(Theme::load(ThemeId::Galaxy));
        motion::install(mode.map(Mode::as_str), false, cx);
    });
    let (view, vcx) = cx.add_window_view(|_, _| Gallery { loading: true });
    vcx.run_until_parked();
    view
}

#[gpui::test]
fn off_mode_renders_everything_without_animation(cx: &mut TestAppContext) {
    let _view = mount(Some(Mode::Off), cx);
    cx.update(|cx| {
        let p = motion::prefs(cx);
        assert_eq!(motion::spinner_plan(&p, true), SpinnerPlan::Static);
        for t in Token::ALL {
            assert!(motion::animation(t, core_vm::motion::Ease::Standard, cx).is_none());
        }
    });
}

#[gpui::test]
fn reduced_mode_has_no_rotation_but_short_fades(cx: &mut TestAppContext) {
    let _view = mount(Some(Mode::Reduced), cx);
    cx.update(|cx| {
        assert_eq!(motion::spinner_plan(&motion::prefs(cx), true), SpinnerPlan::Static);
        assert!(motion::animation(Token::Fast, core_vm::motion::Ease::Enter, cx).is_some());
        assert!(motion::animation(Token::Press, core_vm::motion::Ease::Enter, cx).is_none());
    });
}

#[gpui::test]
fn full_mode_rotates_only_while_window_visible(cx: &mut TestAppContext) {
    let _view = mount(Some(Mode::Full), cx);
    cx.update(|cx| {
        let p = motion::prefs(cx);
        motion::set_visible(true);
        assert_eq!(motion::spinner_plan(&p, motion::visible()), SpinnerPlan::Rotating);
        motion::set_visible(false);
        assert_eq!(motion::spinner_plan(&p, motion::visible()), SpinnerPlan::Static);
        motion::set_visible(true);
    });
}

#[gpui::test]
fn stored_pref_beats_os_and_set_pref_updates_state(cx: &mut TestAppContext) {
    cx.update(|cx| {
        motion::install(None, true, cx);
        assert_eq!(motion::mode(cx), Mode::Reduced);
        motion::set_pref(Some(Mode::Full), cx);
        assert_eq!(motion::mode(cx), Mode::Full);
        motion::set_pref(None, cx);
        assert_eq!(motion::mode(cx), Mode::Reduced);
    });
}
