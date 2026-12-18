use gpui::{Pixels, px};

pub struct MdPreview;

impl MdPreview {
    pub const CELL_PAD_X: Pixels = px(14.0);
    pub const CELL_PAD_Y: Pixels = px(8.0);
    pub const TABLE_SCALE: f32 = 0.95;
    pub const HEAD_SCALE: f32 = 0.85;
    pub const COL_MIN: Pixels = px(120.0);
    pub const CODE_PAD_X: Pixels = px(18.0);
    pub const CODE_PAD_Y: Pixels = px(14.0);
    pub const CODE_RADIUS: Pixels = px(8.0);
    pub const CODE_LINE: f32 = 1.55;
    pub const QUOTE_PAD_X: Pixels = px(13.0);
    pub const QUOTE_PAD_Y: Pixels = px(6.5);
    pub const QUOTE_BAR: Pixels = px(3.0);
    pub const QUOTE_RADIUS: Pixels = px(6.0);
    pub const QUOTE_TINT: f32 = 0.03;
    pub const STRIPE: f32 = 0.33;
}

pub struct FileMark;

impl FileMark {
    pub const GAP: Pixels = px(8.0);
}

pub struct Editor;

impl Editor {
    pub const TEXT: Pixels = px(14.0);
    pub const ROW: Pixels = px(19.0);
    pub const SCROLLBAR: Pixels = px(14.0);
    pub const PAD_TOP: Pixels = px(6.0);
    pub const FIND_MIN: Pixels = px(140.0);
    pub const FIND_H: Pixels = px(26.0);
}
