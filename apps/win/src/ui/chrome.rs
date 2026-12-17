use super::theme::{Theme, hsla_of};
use gpui::{App, BoxShadow, Hsla, Pixels, point, px};
use ui_base::theme::elevation::{Chrome, LayerSpec, Level, ShadowSpec};
use ui_base::theme::extra::{self, Layer};
use ui_base::theme::pane::{PaneChrome, PaneColors};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneHsla {
    pub border: Hsla,
    pub seam: Hsla,
    pub tab_hover: Hsla,
    pub tab_active: Hsla,
    pub tab_active_accent: Hsla,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneStyle {
    pub geom: PaneChrome,
    pub colors: PaneHsla,
}

#[derive(Clone, Copy, Debug)]
pub struct Tints {
    pub hover: Hsla,
    pub selected: Hsla,
    pub accent: Hsla,
}

pub fn box_shadow(s: ShadowSpec) -> BoxShadow {
    layer_box(&s.into())
}

fn layer_box(s: &LayerSpec) -> BoxShadow {
    BoxShadow { color: hsla_of(s.color), offset: point(px(0.0), px(f32::from(s.dy))), blur_radius: px(f32::from(s.blur)), spread_radius: px(f32::from(s.spread)), inset: s.inset }
}

pub fn level_for(layer: Layer) -> Level {
    match layer {
        Layer::Control | Layer::Card => Level::Raised,
        Layer::Menu | Layer::Popover | Layer::Dialog | Layer::Palette | Layer::Toast | Layer::Floating => Level::Floating,
    }
}

pub fn layer_shadow(th: &Theme, layer: Layer) -> Vec<BoxShadow> {
    let (src, scheme) = th.id.source();
    match extra::native(src, scheme) {
        Some(n) => n.shadows.get(layer).iter().map(layer_box).collect(),
        None => level_shadow(&th.elev, level_for(layer)),
    }
}

pub fn level_shadow(chrome: &Chrome, level: Level) -> Vec<BoxShadow> {
    chrome.shadow(level).map(box_shadow).into_iter().collect()
}

pub fn ring(th: &Theme, level: Level) -> Option<(Pixels, Hsla)> {
    th.elev.ring(level).map(|(w, c)| (px(f32::from(w)), hsla_of(c)))
}

pub fn hairline(th: &Theme) -> Hsla {
    hsla_of(th.elev.hairline)
}

pub fn tints(th: &Theme) -> Tints {
    Tints { hover: hsla_of(th.elev.tint_hover), selected: hsla_of(th.elev.tint_selected), accent: hsla_of(th.elev.tint_accent) }
}

pub fn pane(th: &Theme) -> PaneStyle {
    let c: PaneColors = PaneChrome::colors(&th.elev);
    let h = hsla_of;
    PaneStyle { geom: PaneChrome::of(&th.shape), colors: PaneHsla { border: h(c.border), seam: h(c.seam), tab_hover: h(c.tab_hover), tab_active: h(c.tab_active), tab_active_accent: h(c.tab_active_accent) } }
}

pub fn pane_of(cx: &App) -> PaneStyle {
    pane(super::theme::theme(cx))
}
