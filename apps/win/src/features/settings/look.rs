use crate::ui::chrome::hairline;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::parts::SettingsPage as S;
use gpui::{App, Div, FontWeight, SharedString, div, prelude::*};

pub fn page_title(title: impl Into<SharedString>, cx: &App) -> Div {
    div().flex_none().text_size(S::TITLE).line_height(S::TITLE * 1.25).font_weight(FontWeight::SEMIBOLD).text_color(theme(cx).ink).child(title.into())
}

pub fn stack() -> Div {
    div().flex().flex_col().gap(crate::ui::tokens::Space::XL).min_w_0()
}

pub fn group(title: impl Into<SharedString>, cx: &App) -> Div {
    stack().child(group_title(title, cx))
}

pub fn group_title(title: impl Into<SharedString>, cx: &App) -> Div {
    kit::text(title, S::GROUP_TITLE, Tone::Primary, cx).font_weight(FontWeight::SEMIBOLD)
}

pub fn field(title: impl Into<SharedString>, content: impl IntoElement, cx: &App) -> Div {
    group(title, cx).child(content)
}

pub fn card(cx: &App) -> Div {
    let th = theme(cx);
    div()
        .debug_selector(|| "set-card".into())
        .flex()
        .flex_col()
        .min_w_0()
        .px(S::CARD_PAD_X)
        .rounded(S::CARD_RADIUS)
        .border_1()
        .border_color(hairline(th))
        .bg(th.raised)
}

pub fn cell(i: usize, cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex()
        .items_center()
        .min_h(S::ROW_MIN_H)
        .py(S::ROW_PAD_Y)
        .when(i == 0, |d| d.debug_selector(|| "set-cell".into()))
        .when(i > 0, |d| d.border_t_1().border_color(th.line))
}

pub fn card_of(rows: Vec<Div>, cx: &App) -> Div {
    let mut c = card(cx);
    for (i, r) in rows.into_iter().enumerate() {
        c = c.child(cell(i, cx).child(r.w_full().min_w_0()));
    }
    c
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orca_numbers_are_the_spec_numbers() {
        assert_eq!(f32::from(S::COLUMN), 720.0);
        assert_eq!(f32::from(S::ROW_MIN_H), 44.0);
        assert_eq!(f32::from(S::ROW_PAD_Y), 9.0);
        assert_eq!(f32::from(S::CARD_RADIUS), 14.0);
    }
}
