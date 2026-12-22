use super::kit_orca_support;

use gpui::{IntoElement, TestAppContext, div, prelude::*};
use kit_orca_support::{near, stage, wh};
use orrery_win::ui::theme::ThemeId;
use orrery_win::ui::tokens::parts::SettingRow;
use gpui::px;

#[gpui::test]
fn a_setting_row_stacks_a_14_label_and_a_12_hint_with_a_4px_gap(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        let row = orrery_win::ui::kit::setting_row("Label", Some("Hint".into()), div().child("x"), cx).debug_selector(|| "row".into());
        div().w(px(600.0)).child(row).into_any_element()
    });
    let want = f32::from(SettingRow::LABEL_LINE + SettingRow::TEXT_GAP + SettingRow::HINT_LINE) + 4.0;
    near("row height", px(wh(cx, "row").1), want);
    assert_eq!(f32::from(SettingRow::LABEL), 14.0);
    assert_eq!(f32::from(SettingRow::HINT), 12.0);
}
