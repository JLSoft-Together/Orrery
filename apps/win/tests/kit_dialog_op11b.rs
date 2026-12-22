use super::kit_orca_support;

use gpui::{px, IntoElement, TestAppContext, div, prelude::*};
use kit_orca_support::{near, stage, wh};
use orrery_win::ui::icons::Icon;
use orrery_win::ui::kit::{self, DialogSize};
use orrery_win::ui::theme::ThemeId;

fn through_a_view_wrapper(size: DialogSize, cx: &mut TestAppContext) -> f32 {
    let cx = stage(ThemeId::NeutralLight, cx, move |_, cx| {
        let dlg = kit::dialog_sized(size, Icon::Folder, "Title", div().child("body"), div().child("foot"), cx).debug_selector(|| "dlg".into());
        div().absolute().inset_0().flex().items_center().justify_center().child(div().child(dlg)).into_any_element()
    });
    wh(cx, "dlg").0
}

#[gpui::test]
fn a_sized_dialog_inside_a_shrink_wrapper_keeps_its_nominal_width(cx: &mut TestAppContext) {
    for (size, want) in [(DialogSize::Sm, 420.0), (DialogSize::Md, 480.0), (DialogSize::Lg, 520.0), (DialogSize::Xl, 680.0)] {
        near("width", px(through_a_view_wrapper(size, cx)), want);
    }
}
