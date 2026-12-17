use super::theme::{Theme, hsla_of, mix};
use gpui::{App, Hsla};
use gpui_kit::component::theme::{Theme as ComponentTheme, ThemeColor};

pub fn component_colors(th: &Theme) -> ThemeColor {
    let t = th.tokens.as_ref();
    let c = |v| hsla_of(v);
    let over = |base: Hsla, amount: f32| mix(base, th.ink, amount);
    let mut k = ThemeColor::default();
    k.background = th.canvas;
    k.foreground = th.ink;
    k.border = th.line;
    k.input = th.line_strong;
    k.ring = th.focus;
    k.caret = th.accent;
    k.selection = c(t.selection);
    k.link = th.extra.link;
    k.link_hover = c(t.accent_hi);
    k.link_active = c(t.accent_hi);
    k.muted = th.fill;
    k.muted_foreground = th.ink_muted;
    k.accent = th.hover;
    k.accent_foreground = th.ink;
    k.primary = th.accent;
    k.primary_hover = c(t.accent_hi);
    k.primary_active = c(t.accent_hi);
    k.primary_foreground = th.on_accent;
    k.secondary = th.control;
    k.secondary_hover = over(th.control, 0.06);
    k.secondary_active = over(th.control, 0.12);
    k.secondary_foreground = th.ink;
    k.popover = th.raised;
    k.popover_foreground = th.ink;
    k.list = th.surface;
    k.list_even = th.surface;
    k.list_head = th.chrome;
    k.list_hover = th.hover;
    k.list_active = c(t.accent_soft);
    k.list_active_border = c(t.line_accent);
    k.sidebar = th.chrome;
    k.sidebar_foreground = th.ink;
    k.sidebar_border = th.line;
    k.sidebar_accent = th.hover;
    k.sidebar_accent_foreground = th.ink;
    k.sidebar_primary = th.accent;
    k.sidebar_primary_foreground = th.on_accent;
    k.tab = th.chrome;
    k.tab_bar = th.chrome;
    k.tab_active = th.surface;
    k.tab_foreground = th.ink_muted;
    k.tab_active_foreground = th.ink;
    k.title_bar = th.chrome;
    k.title_bar_border = th.line;
    k.status_bar = th.chrome;
    k.status_bar_border = th.line;
    k.table = th.surface;
    k.table_even = th.surface;
    k.table_head = th.chrome;
    k.table_head_foreground = th.ink_muted;
    k.table_hover = th.hover;
    k.table_active = c(t.accent_soft);
    k.table_active_border = c(t.line_accent);
    k.table_row_border = th.line;
    k.scrollbar = Hsla { a: 0.0, ..th.canvas };
    k.scrollbar_thumb = th.extra.scroll_thumb;
    k.scrollbar_thumb_hover = th.extra.scroll_thumb_hover;
    k.overlay = th.scrim;
    k.window_border = th.line_strong;
    k.skeleton = th.fill;
    k.progress_bar = th.accent;
    k.slider_bar = th.accent;
    k.slider_thumb = th.on_accent;
    k.switch = th.fill_strong;
    k.switch_thumb = th.on_accent;
    k.danger = th.error;
    k.danger_hover = over(th.error, 0.08);
    k.danger_active = over(th.error, 0.16);
    k.danger_foreground = th.on_accent;
    k.success = th.done;
    k.success_hover = over(th.done, 0.08);
    k.success_active = over(th.done, 0.16);
    k.success_foreground = th.on_accent;
    k.warning = th.waiting;
    k.warning_hover = over(th.waiting, 0.08);
    k.warning_active = over(th.waiting, 0.16);
    k.warning_foreground = th.on_accent;
    k.info = th.working;
    k.info_hover = over(th.working, 0.08);
    k.info_active = over(th.working, 0.16);
    k.info_foreground = th.on_accent;
    k.chart_1 = c(t.cat_1);
    k.chart_2 = c(t.cat_2);
    k.chart_3 = c(t.cat_3);
    k.chart_4 = c(t.cat_4);
    k.chart_5 = c(t.cat_5);
    k.chart_bullish = th.diff_add;
    k.chart_bearish = th.diff_del;
    k.chart_grid = c(t.grid);
    k.red = c(t.ansi_1);
    k.green = c(t.ansi_2);
    k.yellow = c(t.ansi_3);
    k.blue = c(t.ansi_4);
    k.magenta = c(t.ansi_5);
    k.cyan = c(t.ansi_6);
    k.red_light = c(t.ansi_9);
    k.green_light = c(t.ansi_10);
    k.yellow_light = c(t.ansi_11);
    k.blue_light = c(t.ansi_12);
    k.magenta_light = c(t.ansi_13);
    k.cyan_light = c(t.ansi_14);
    k
}

pub fn apply(th: &Theme, cx: &mut App) {
    if cx.has_global::<ComponentTheme>() {
        let colors = component_colors(th);
        ComponentTheme::update(cx, |c| c.colors = colors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeId;

    #[test]
    fn colors_follow_tokens_for_every_theme() {
        for id in ThemeId::ALL {
            let th = Theme::load(id);
            let k = component_colors(&th);
            assert_eq!(k.primary, th.accent, "{}", id.as_str());
            assert_eq!(k.background, th.canvas);
            assert_eq!(k.foreground, th.ink);
            assert_eq!(k.danger, th.error);
            assert_ne!(k.background, k.foreground);
        }
    }

    #[gpui::test]
    fn apply_updates_global_component_theme(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(ComponentTheme::default());
            let th = Theme::load(ThemeId::Galaxy);
            apply(&th, cx);
            assert_eq!(cx.global::<ComponentTheme>().colors.primary, th.accent);
            let th = Theme::load(ThemeId::OrreryLight);
            apply(&th, cx);
            assert_eq!(cx.global::<ComponentTheme>().colors.primary, th.accent);
        });
    }
}
