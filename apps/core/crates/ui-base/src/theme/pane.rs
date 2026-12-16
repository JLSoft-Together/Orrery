use super::elevation::Chrome;
use super::generated::{frame, Shape};
use super::rgba::Rgba;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaneChrome {
    pub card_radius: u16,
    pub border_w: u16,
    pub seam_w: u16,
    pub head_h: u16,
    pub tab_h: u16,
    pub tab_pad_x: u16,
    pub tab_gap: u16,
    pub tab_radius: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaneColors {
    pub border: Rgba,
    pub seam: Rgba,
    pub tab_hover: Rgba,
    pub tab_active: Rgba,
    pub tab_active_accent: Rgba,
}

impl PaneChrome {
    pub fn of(shape: &Shape) -> PaneChrome {
        let card_radius = if shape.is_frame() { frame::PANE_CARD_RADIUS_NEXT } else { shape.radius_card };
        PaneChrome {
            card_radius,
            border_w: frame::PANE_BORDER_W,
            seam_w: frame::PANE_SEAM_W,
            head_h: shape.pane_head,
            tab_h: shape.tab,
            tab_pad_x: frame::PANE_TAB_PAD_X,
            tab_gap: frame::PANE_TAB_GAP,
            tab_radius: shape.tab / 2,
        }
    }

    pub fn colors(chrome: &Chrome) -> PaneColors {
        PaneColors {
            border: chrome.hairline,
            seam: chrome.hairline,
            tab_hover: chrome.tint_hover,
            tab_active: chrome.tint_selected,
            tab_active_accent: chrome.tint_accent,
        }
    }
}
