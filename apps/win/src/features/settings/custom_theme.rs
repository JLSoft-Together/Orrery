use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, ColorModel, ColorPicker, Tone};
use crate::ui::theme::{ThemeId, set_inputs, set_theme, theme};
use crate::ui::tokens::Space;
use crate::vm::custom_theme as ct;
use crate::vm::prefs_store;
use crate::vm::status::Status;
use gpui::{App, Context, Div, SharedString, div, prelude::*};
use ui_base::theme::custom::CustomThemeConfig;

pub fn current(cx: &App) -> CustomThemeConfig {
    prefs_store::try_get(cx).map(ct::config).unwrap_or_else(ct::seed)
}

pub fn apply_custom(cfg: &CustomThemeConfig, cx: &mut App) {
    prefs_store::update(cx, |p| ct::store(p, cfg));
    refresh(cx);
}

pub fn reset_custom(cx: &mut App) {
    prefs_store::update(cx, ct::reset);
    refresh(cx);
}

fn refresh(cx: &mut App) {
    if let Some(p) = prefs_store::try_get(cx) {
        set_inputs(ct::inputs(p));
    }
    let id = theme(cx).id;
    set_theme(id, cx);
    cx.refresh_windows();
}

pub fn use_custom(cx: &mut App) {
    let dark = theme(cx).id.is_dark();
    if let Some(id) = ThemeId::parse(if dark { "custom-dark" } else { "custom-light" }) {
        super::apply_theme(id, cx);
    }
}

impl SettingsView {
    pub(super) fn custom_theme_group(&self, cx: &mut Context<Self>) -> Div {
        let cfg = current(cx);
        let dark = theme(cx).id.is_dark();
        let on_custom = theme(cx).id.source().0 == "custom";
        let picker = ColorPicker::new("custom-accent", ColorModel::from_hex(&cfg.accent)).on_change(|m, _, cx| {
            if let Some(next) = ct::with_accent(&current(cx), &m.hex()) {
                apply_custom(&next, cx);
            }
        });
        let accent = kit::setting_row(t(cx, "w6.theme.accent"), Some(t(cx, "w6.theme.accentHint")), kit::mono(SharedString::from(cfg.accent.clone()), Tone::Secondary, cx), cx);
        let mut swatches = div().flex().flex_wrap().items_center().gap(Space::SM);
        for (i, hex) in cfg.recent.iter().enumerate() {
            let pick = hex.clone();
            swatches = swatches.child(
                div()
                    .id(SharedString::from(format!("custom-recent-{i}")))
                    .w(crate::ui::tokens::Size::TAG)
                    .h(crate::ui::tokens::Size::TAG)
                    .rounded_full()
                    .border_1()
                    .border_color(theme(cx).line_strong)
                    .bg(kit::hex_color(hex))
                    .cursor_pointer()
                    .on_click(cx.listener(move |_, _, _, cx| {
                        if let Some(next) = ct::with_accent(&current(cx), &pick) {
                            apply_custom(&next, cx);
                        }
                    })),
            );
        }
        let keep = kit::button("custom-theme-keep", Some(Icon::Pin), t(cx, "w6.theme.keep"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| apply_custom(&ct::remember(&current(cx)), cx)));
        let glow = kit::switch("custom-theme-autoglow", cfg.auto_glow, true, cx).on_click(cx.listener(|_, _, _, cx| {
            let cur = current(cx);
            apply_custom(&ct::with_auto_glow(&cur, !cur.auto_glow), cx);
        }));
        let step = ct::clarity_step(&cfg);
        let mut seg = kit::segmented(cx);
        for (s, key) in ct::CLARITY_STEPS.into_iter().zip(["w6.theme.clarity.low", "w6.theme.clarity.mid", "w6.theme.clarity.high"]) {
            seg = seg.child(kit::segment(SharedString::from(format!("custom-clarity-{s}")), t(cx, key), s == step, cx).on_click(cx.listener(move |_, _, _, cx| apply_custom(&ct::with_clarity(&current(cx), s), cx))));
        }
        let random = kit::button("custom-theme-random", Some(Icon::Refresh), t(cx, "w6.theme.random"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| apply_custom(&ct::random_palette(&current(cx), ct::time_seed()), cx)));
        let use_it = kit::button("custom-theme-use", Some(Icon::Theme), t(cx, "w6.theme.use"), ButtonKind::Primary, !on_custom, cx).on_click(cx.listener(|_, _, _, cx| use_custom(cx)));
        let reset = kit::button("custom-theme-reset", Some(Icon::Undo), t(cx, "w6.theme.reset"), ButtonKind::Secondary, !ct::is_default(&cfg), cx).on_click(cx.listener(|_, _, _, cx| reset_custom(cx)));
        let mut rows = vec![
            div().flex().flex_col().gap(Space::MD).child(accent).child(picker).child(div().flex().items_center().gap(Space::MD).child(swatches).child(keep)),
            kit::setting_row(t(cx, "w6.theme.autoGlow"), Some(t(cx, "w6.theme.autoGlowHint")), glow, cx),
            kit::setting_row(t(cx, "w6.theme.clarity"), None, seg, cx),
            div().flex().items_center().justify_end().gap(Space::MD).child(random).child(reset).child(use_it),
        ];
        if ct::adjusted(&cfg, dark) {
            rows.insert(1, div().flex().items_center().gap(Space::SM).child(kit::icon(Icon::Info, Tone::Status(Status::Waiting), cx)).child(kit::caption(t(cx, "w6.theme.adjusted"), cx)));
        }
        super::look::field(t(cx, "w6.theme.title"), super::look::card_of(rows, cx), cx)
    }
}
