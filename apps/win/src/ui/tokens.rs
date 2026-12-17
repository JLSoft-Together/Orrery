use gpui::{Pixels, px};

pub mod parts;
pub mod shell;

pub struct Space;

impl Space {
    pub const XXS: Pixels = px(2.0);
    pub const XS: Pixels = px(4.0);
    pub const SM: Pixels = px(6.0);
    pub const MD: Pixels = px(8.0);
    pub const LG: Pixels = px(10.0);
    pub const XL: Pixels = px(12.0);
    pub const XXL: Pixels = px(14.0);
    pub const PAD: Pixels = px(16.0);
    pub const X3L: Pixels = px(18.0);
    pub const PAD_LG: Pixels = px(20.0);
    pub const X4L: Pixels = px(24.0);
    pub const TREE_INDENT: Pixels = px(10.0);
}

pub struct Radius;

impl Radius {
    pub const TAG: Pixels = px(6.0);
    pub const CONTROL: Pixels = px(8.0);
    pub const CARD: Pixels = px(12.0);
    pub const DIALOG: Pixels = px(18.0);
}

pub struct Size;

impl Size {
    pub const ICON: Pixels = px(14.0);
    pub const LOG_ROW: Pixels = px(24.0);
    pub const LOG_AUTHOR: Pixels = px(130.0);
    pub const LOG_DATE: Pixels = px(140.0);
    pub const LOG_SEARCH_MIN: Pixels = px(180.0);
    pub const LOG_DAY: Pixels = px(110.0);
    pub const BRANCH_MAX: Pixels = px(96.0);
    pub const ICON_LG: Pixels = px(24.0);
    pub const DOT: Pixels = px(8.0);
    pub const ROW: Pixels = px(32.0);
    pub const CONTROL: Pixels = px(28.0);
    pub const CHIP: Pixels = px(24.0);
    pub const SEG: Pixels = px(22.0);
    pub const KBD: Pixels = px(18.0);
    pub const TAG: Pixels = px(16.0);
    pub const PANE_HEAD: Pixels = px(34.0);
    pub const TAB_STRIP: Pixels = px(36.0);
    pub const STATUS_BAR: Pixels = px(28.0);
    pub const RAIL: Pixels = px(264.0);
    pub const RAIL_COMPACT: Pixels = px(208.0);
    pub const RAIL_ICONS: Pixels = px(48.0);
    pub const PEEK_W: Pixels = px(288.0);
    pub const BOARD_STRIP: Pixels = px(40.0);
    pub const BOARD_CARD: Pixels = px(64.0);
    pub const BOARD_COL_MIN: Pixels = px(180.0);
    pub const BOARD_MAX_H: Pixels = px(320.0);
    pub const OVERVIEW_W: Pixels = px(248.0);
    pub const OVERVIEW_H: Pixels = px(148.0);
    pub const CMD_SESSION_W: Pixels = px(200.0);
    pub const CMD_TOOL_W: Pixels = px(72.0);
    pub const CMD_TIME_W: Pixels = px(56.0);
    pub const CMD_LIST_MAX: Pixels = px(180.0);
    pub const BANNER: Pixels = px(40.0);
    pub const TOAST_W: Pixels = px(360.0);
    pub const AGE: Pixels = px(26.0);
    pub const METER_W: Pixels = px(48.0);
    pub const METER_H: Pixels = px(6.0);
    pub const CTX_METER_W: Pixels = px(220.0);
    pub const QR_MODULE: Pixels = px(5.0);
    pub const SHOT_H: Pixels = px(320.0);
    pub const PALETTE_W: Pixels = px(560.0);
    pub const PALETTE_LIST: Pixels = px(360.0);
    pub const PALETTE_ROW: Pixels = px(52.0);
    pub const BUBBLE_MAX: Pixels = px(640.0);
    pub const CARD_MAX: Pixels = px(560.0);
    pub const EMPTY_MAX: Pixels = px(420.0);
    pub const TAB_MAX: Pixels = px(210.0);
    pub const HAIRLINE: Pixels = px(1.0);
    pub const NONE: Pixels = px(0.0);
    pub const DIALOG: Pixels = px(640.0);
    pub const DIALOG_SM: Pixels = px(400.0);
    pub const SHEET_W: Pixels = px(420.0);
    pub const TOAST_GAP: Pixels = px(8.0);
    pub const OPTION: Pixels = px(40.0);
    pub const OPTION_COMPACT: Pixels = px(36.0);
    pub const RADIO: Pixels = px(14.0);
    pub const PAGE_HEAD: Pixels = px(48.0);
    pub const GROUP_HEAD: Pixels = px(28.0);
    pub const SEAM_HIT: Pixels = px(8.0);
    pub const FIND_W: Pixels = px(340.0);
    pub const INBOX_MAX: Pixels = px(860.0);
    pub const CARET: Pixels = px(2.0);
    pub const DROP_EDGE: Pixels = px(56.0);
    pub const TREE: Pixels = px(240.0);
    pub const GUTTER: Pixels = px(44.0);
    pub const CODE_ROW: Pixels = px(18.0);
    pub const SETTINGS_W: Pixels = px(940.0);
    pub const SETTINGS_H: Pixels = px(660.0);
    pub const STEP: Pixels = px(36.0);
    pub const SIDE: Pixels = px(220.0);
    pub const SIDE_MIN: Pixels = px(160.0);
    pub const COMMENT_W: Pixels = px(420.0);
    pub const SETTINGS_NAV: Pixels = px(200.0);
    pub const KEYS_W: Pixels = px(180.0);
    pub const TIMELINE_H: Pixels = px(10.0);
    pub const STRIP_W: Pixels = px(140.0);
    pub const STATUS_W: Pixels = px(104.0);
    pub const DETAIL_W: Pixels = px(420.0);
    pub const LANE_LABEL_W: Pixels = px(150.0);
    pub const MENU_W: Pixels = px(220.0);
    pub const STAT_W: Pixels = px(150.0);
    pub const BAR_LABEL_W: Pixels = px(92.0);
    pub const SWITCH_W: Pixels = px(30.0);
    pub const SWITCH_H: Pixels = px(18.0);
    pub const SWITCH_KNOB: Pixels = px(14.0);
    pub const CHECK: Pixels = px(15.0);
    pub const CHECK_ICON: Pixels = px(11.0);
    pub const BAR_H: Pixels = px(8.0);
    pub const STAT_MIN: Pixels = px(120.0);
    pub const MODAL_W: Pixels = px(760.0);
    pub const MODAL_H: Pixels = px(560.0);
    pub const MODAL_SM: Pixels = px(520.0);
    pub const COL_XS: Pixels = px(56.0);
    pub const COL_SM: Pixels = px(88.0);
    pub const COL_MD: Pixels = px(140.0);
    pub const COL_LG: Pixels = px(220.0);
    pub const HEAT_CELL: Pixels = px(14.0);
    pub const TREEMAP_H: Pixels = px(220.0);
    pub const LOG_MAX: Pixels = px(420.0);
}

pub struct Type;

impl Type {
    pub const XS: Pixels = px(11.5);
    pub const SM: Pixels = px(12.0);
    pub const BASE: Pixels = px(13.0);
    pub const MD: Pixels = px(14.0);
    pub const LG: Pixels = px(15.0);
    pub const TERM: Pixels = px(12.5);
    pub const X3S: Pixels = px(10.0);
    pub const X2S: Pixels = px(11.0);
    pub const DETAIL: Pixels = px(12.5);
    pub const XL: Pixels = px(18.0);
    pub const XXL: Pixels = px(20.0);
    pub const X3L: Pixels = px(24.0);
    pub const X3S_LINE: Pixels = px(14.0);
    pub const X2S_LINE: Pixels = px(16.0);
    pub const SM_LINE: Pixels = px(16.0);
    pub const BASE_LINE: Pixels = px(20.0);
    pub const MD_LINE: Pixels = px(20.0);
    pub const LG_LINE: Pixels = px(21.0);
    pub const XL_LINE: Pixels = px(28.0);
    pub const XXL_LINE: Pixels = px(28.0);
    pub const X3L_LINE: Pixels = px(32.0);
}
