use super::kit_orca_support;

use gpui::{IntoElement, TestAppContext, div, prelude::*, px};
use kit_orca_support::{near, stage, wh};
use orrery_win::ui::kit::{self, CodeLine, LineTone};
use orrery_win::ui::theme::ThemeId;
use orrery_win::ui::tokens::parts::CodeView;
use orrery_win::ui::tokens::Size;

#[gpui::test]
fn a_code_viewer_row_is_19px_while_a_diff_row_stays_18px(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralLight, cx, |_, cx| {
        let gutters = [Some(1u32)];
        let code = kit::code_line("code", CodeLine::plain(&gutters, "let x = 1;", LineTone::Plain), cx).debug_selector(|| "code".into());
        let diff = kit::diff_code_line("diff", CodeLine::plain(&gutters, "let x = 1;", LineTone::Plain), kit::LineExt::default(), cx).debug_selector(|| "diff".into());
        div().w(px(600.0)).child(code).child(diff).into_any_element()
    });
    near("code row", px(wh(cx, "code").1), 19.0);
    near("diff row", px(wh(cx, "diff").1), 19.0);
    assert_eq!(f32::from(CodeView::ROW), 19.0);
    assert_eq!(f32::from(CodeView::TEXT), 14.0);
    assert_eq!(f32::from(Size::CODE_ROW), 18.0);
}

#[test]
fn a_viewer_scroll_counts_visible_rows_at_19px() {
    let rows = kit::visible_rows(0.0, 190.0, f32::from(CodeView::ROW), 100);
    assert_eq!(rows, 0..10);
}
