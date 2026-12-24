use gpui::{Pixels, px};
use std::time::Duration;
pub use super::parts_doc::{Editor, FileMark, MdPreview};

pub struct Chat;

impl Chat {
    pub const COLUMN: Pixels = px(736.0);
    pub const MARGIN: Pixels = px(12.0);
    pub const MARGIN_WIDE: Pixels = px(16.0);
    pub const WIDE_FROM: Pixels = px(640.0);
    pub const TEXT: Pixels = px(14.0);
    pub const LINE: f32 = 1.625;
    pub const ROW_GAP: Pixels = px(16.0);
    pub const USER_MAX: f32 = 0.8;
    pub const USER_RADIUS: Pixels = px(14.0);
    pub const USER_PAD_X: Pixels = px(14.0);
    pub const USER_PAD_Y: Pixels = px(10.0);
    pub const USER_ACTION_H: Pixels = px(24.0);
    pub const USER_ACTION_GAP: Pixels = px(4.0);
    pub const TOOL_MIN_H: Pixels = px(26.0);
    pub const TOOL_RADIUS: Pixels = px(8.0);
    pub const TOOL_TEXT: Pixels = px(14.0);
    pub const TOOL_ICON: Pixels = px(14.0);
    pub const TOOL_GAP: Pixels = px(6.0);
    pub const OUTPUT_MAX_H: Pixels = px(256.0);
    pub const OUTPUT_RADIUS: Pixels = px(10.0);
    pub const OUTPUT_PAD: Pixels = px(8.0);
    pub const OUTPUT_TEXT: Pixels = px(12.0);
    pub const OUTPUT_LINE: Pixels = px(16.0);
    pub const RUN_MIN_H: Pixels = px(24.0);
    pub const RUN_PAD_Y: Pixels = px(2.0);
    pub const RUN_TICK: Pixels = px(12.0);
    pub const DIFF_MIN_H: Pixels = px(26.0);
    pub const DIFF_HOVER: f32 = 0.2;
    pub const DIFF_MAX_H: Pixels = px(288.0);
    pub const DIFF_INDENT: Pixels = px(24.0);
    pub const THINK_MIN_H: Pixels = px(24.0);
    pub const THINK_SPINNER: Pixels = px(16.0);
    pub const THINK_MAX_H: Pixels = px(320.0);
    pub const THINK_INDENT: Pixels = px(22.0);
    pub const RULE_TEXT: Pixels = px(12.0);
    pub const RULE_GAP: Pixels = px(12.0);
    pub const RULE_PAD_Y: Pixels = px(8.0);
    pub const CARD_RADIUS: Pixels = px(14.0);
    pub const CARD_PAD: Pixels = px(12.0);
    pub const NEAR_BOTTOM: Pixels = px(48.0);
    pub const EMPTY_RING: Pixels = px(48.0);
    pub const EMPTY_ICON: Pixels = px(24.0);
    pub const EMPTY_TEXT_MAX: Pixels = px(384.0);
    pub const EMPTY_GAP: Pixels = px(12.0);
}

pub struct Composer;

impl Composer {
    pub const DOCK_PAD_TOP: Pixels = px(8.0);
    pub const DOCK_PAD_BOTTOM: Pixels = px(16.0);
    pub const RADIUS: Pixels = px(14.0);
    pub const PAD: Pixels = px(6.0);
    pub const TEXT: Pixels = px(14.0);
    pub const FIELD_PAD_X: Pixels = px(8.0);
    pub const FIELD_PAD_Y: Pixels = px(4.0);
    pub const FIELD_MIN_H: Pixels = px(48.0);
    pub const MAX_LINES: usize = 8;
    pub const GAP: Pixels = px(8.0);
    pub const SEND_OFF: f32 = 0.45;
    pub const ICON: Pixels = px(16.0);
    pub const STOP: Pixels = px(14.0);
    pub const PICK_RADIUS: Pixels = px(10.0);
    pub const PICK_PAD: Pixels = px(4.0);
    pub const PICK_ROW_H: Pixels = px(32.0);
    pub const PICK_ROW_RADIUS: Pixels = px(8.0);
    pub const PICK_ROW_PAD_X: Pixels = px(8.0);
    pub const PICK_FILL_LIGHT: f32 = 0.1;
    pub const PICK_FILL_DARK: f32 = 0.12;
}

pub struct Question;

impl Question {
    pub const RADIUS: Pixels = px(14.0);
    pub const LINE: f32 = 0.28;
    pub const HEAD_MIN_H: Pixels = px(36.0);
    pub const HEAD_FILL: f32 = 0.09;
    pub const HEAD_ICON: Pixels = px(14.0);
    pub const OPTION_RADIUS: Pixels = px(10.0);
    pub const OPTION_PAD_X: Pixels = px(12.0);
    pub const OPTION_PAD_Y: Pixels = px(10.0);
    pub const OPTION_GAP: Pixels = px(10.0);
    pub const OPTION_FILL: f32 = 0.05;
    pub const OPTION_HOVER: f32 = 0.08;
    pub const OPTION_RING: Pixels = px(1.5);
    pub const NUMBER: Pixels = px(22.0);
    pub const NUMBER_RADIUS: Pixels = px(8.0);
    pub const NUMBER_TEXT: Pixels = px(12.0);
    pub const CONFIRM_H: Pixels = px(32.0);
    pub const CONFIRM_MIN_W: Pixels = px(92.0);
    pub const CONFIRM_RADIUS: Pixels = px(10.0);
    pub const CONFIRM_TEXT: Pixels = px(13.0);
    pub const ALLOW_ICON: Pixels = px(14.0);
    pub const ALLOW_BTN_H: Pixels = px(24.0);
    pub const ALLOW_BTN_PAD_X: Pixels = px(10.0);
    pub const ALLOW_BTN_TEXT: Pixels = px(12.0);
}

pub struct SettingsPage;

impl SettingsPage {
    pub const SLIDE: Pixels = px(8.0);
    pub const OPEN: Duration = Duration::from_millis(180);
    pub const NAV_HEAD_H: Pixels = px(48.0);
    pub const NAV_HEAD_PAD_X: Pixels = px(12.0);
    pub const BACK_H: Pixels = px(32.0);
    pub const NAV_MIN_H: Pixels = px(32.0);
    pub const NAV_RADIUS: Pixels = px(8.0);
    pub const NAV_PAD_X: Pixels = px(12.0);
    pub const NAV_PAD_Y: Pixels = px(4.0);
    pub const NAV_TEXT: Pixels = px(13.0);
    pub const NAV_LINE: Pixels = px(20.0);
    pub const NAV_ICON: Pixels = px(16.0);
    pub const NAV_HOVER: f32 = 0.7;
    pub const NAV_GROUP_TEXT: Pixels = px(12.0);
    pub const NAV_GROUP_INK: f32 = 0.65;
    pub const NAV_GROUP_GAP: Pixels = px(20.0);
    pub const SEARCH_H: Pixels = px(32.0);
    pub const SEARCH_ICON: Pixels = px(16.0);
    pub const CRUMB_H: Pixels = px(48.0);
    pub const CRUMB_PAD_X: Pixels = px(16.0);
    pub const CRUMB_TEXT: Pixels = px(13.0);
    pub const TITLE: Pixels = px(24.0);
    pub const COLUMN: Pixels = px(720.0);
    pub const COLUMN_MARGIN: Pixels = px(32.0);
    pub const TAB_H: Pixels = px(36.0);
    pub const TAB_GAP: Pixels = px(20.0);
    pub const PHONE_NAME_MIN: Pixels = px(180.0);
    pub const GROUP_GAP: Pixels = px(40.0);
    pub const GROUP_TITLE: Pixels = px(15.0);
    pub const GROUP_NOTE: Pixels = px(12.0);
    pub const CARD_RADIUS: Pixels = px(14.0);
    pub const CARD_PAD_X: Pixels = px(20.0);
    pub const ROW_MIN_H: Pixels = px(44.0);
    pub const ROW_PAD_Y: Pixels = px(9.0);
    pub const LABEL: Pixels = px(14.0);
    pub const NOTE: Pixels = px(12.0);
    pub const SELECT_H: Pixels = px(28.0);
    pub const SEG_RADIUS: Pixels = px(8.0);
    pub const SEG_PAD: Pixels = px(2.0);
    pub const SEG_TEXT: Pixels = px(12.0);
    pub const SEG_PAD_X: Pixels = px(10.0);
    pub const SEG_PAD_Y: Pixels = px(2.0);
}

pub struct Palette;

impl Palette {
    pub const W: Pixels = px(660.0);
    pub const TOP: f32 = 0.2;
    pub const JUMP_W: Pixels = px(900.0);
    pub const JUMP_MAX_VW: f32 = 0.96;
    pub const JUMP_TOP: f32 = 0.1;
    pub const JUMP_TOP_MAX: Pixels = px(64.0);
    pub const RADIUS: Pixels = px(14.0);
    pub const FIELD_H: Pixels = px(48.0);
    pub const FIELD_ICON: Pixels = px(20.0);
    pub const LIST_MAX: Pixels = px(400.0);
    pub const LIST_MAX_MAIN: Pixels = px(600.0);
    pub const ROW_PAD_X: Pixels = px(8.0);
    pub const ROW_PAD_Y: Pixels = px(12.0);
    pub const ROW_TEXT: Pixels = px(14.0);
    pub const ITEM_RADIUS: Pixels = px(10.0);
    pub const ITEM_PAD_X: Pixels = px(12.0);
    pub const ITEM_PAD_Y: Pixels = px(10.0);
    pub const ITEM_GAP: Pixels = px(12.0);
    pub const RING_LIGHT: f32 = 0.19;
    pub const RING_DARK: f32 = 0.16;
    pub const CHIP_H: Pixels = px(24.0);
    pub const CHIP_TEXT: Pixels = px(11.0);
    pub const CHIP_RADIUS: Pixels = px(6.0);
    pub const CHIP_PAD_X: Pixels = px(6.0);
    pub const FOOT_PAD_Y: Pixels = px(10.0);
    pub const FOOT_TEXT: Pixels = px(10.0);
    pub const FOOT_LINE: f32 = 1.5;
    pub const EMPTY_PAD_Y: Pixels = px(24.0);
    pub const SKELETON: f32 = 0.07;
    pub const SKELETON_PERIOD: Duration = Duration::from_millis(1450);
}

pub struct Button;

impl Button {
    pub const RADIUS: Pixels = px(8.0);
    pub const GAP: Pixels = px(8.0);
    pub const ICON: Pixels = px(16.0);
    pub const TEXT: Pixels = px(14.0);
    pub const TEXT_SM: Pixels = px(12.0);
    pub const LG: Pixels = px(36.0);
    pub const LG_PAD_X: Pixels = px(16.0);
    pub const MD: Pixels = px(32.0);
    pub const MD_PAD_X: Pixels = px(12.0);
    pub const SM: Pixels = px(28.0);
    pub const SM_PAD_X: Pixels = px(10.0);
    pub const XS: Pixels = px(24.0);
    pub const XS_PAD_X: Pixels = px(8.0);
    pub const PRIMARY_HOVER: f32 = 0.9;
    pub const SECONDARY_HOVER: f32 = 0.8;
    pub const DANGER_DARK: f32 = 0.6;
    pub const DISABLED: f32 = 0.5;
    pub const RING: Pixels = px(3.0);
    pub const RING_ALPHA: f32 = 0.5;
    pub const FADE: Duration = Duration::from_millis(150);
}

pub struct Field;

impl Field {
    pub const H: Pixels = px(36.0);
    pub const H_SM: Pixels = px(28.0);
    pub const PAD_X: Pixels = px(12.0);
    pub const TEXT: Pixels = px(14.0);
    pub const TEXT_SM: Pixels = px(12.0);
    pub const RADIUS: Pixels = px(8.0);
    pub const FILL_DARK: f32 = 0.3;
    pub const AREA_MIN_H: Pixels = px(64.0);
    pub const SELECT_LG: Pixels = px(36.0);
    pub const SELECT_MD: Pixels = px(32.0);
    pub const SELECT_SM: Pixels = px(28.0);
    pub const SELECT_ROW_PAD_Y: Pixels = px(6.0);
    pub const SELECT_ROW_TEXT: Pixels = px(14.0);
}

pub struct Toggle;

impl Toggle {
    pub const W: Pixels = px(36.0);
    pub const H: Pixels = px(20.0);
    pub const KNOB: Pixels = px(14.0);
    pub const W_SM: Pixels = px(24.0);
    pub const H_SM: Pixels = px(14.0);
    pub const KNOB_SM: Pixels = px(10.0);
    pub const OFF: f32 = 0.3;
    pub const CHECK: Pixels = px(16.0);
    pub const CHECK_RADIUS: Pixels = px(4.0);
    pub const RADIO: Pixels = px(16.0);
    pub const SLIDER_KNOB: Pixels = px(16.0);
}

pub struct Segmented;

impl Segmented {
    pub const H: Pixels = px(28.0);
    pub const PAD: Pixels = px(2.0);
    pub const CELL: Pixels = px(24.0);
    pub const RADIUS: Pixels = px(10.0);
}

pub struct Badge;

impl Badge {
    pub const PAD_X: Pixels = px(8.0);
    pub const PAD_Y: Pixels = px(2.0);
    pub const TEXT: Pixels = px(12.0);
    pub const TEXT_SM: Pixels = px(11.0);
}

pub struct Keycap;

impl Keycap {
    pub const H: Pixels = px(20.0);
    pub const MIN_W: Pixels = px(24.0);
    pub const PAD_X: Pixels = px(6.0);
    pub const TEXT: Pixels = px(12.0);
    pub const RADIUS: Pixels = px(4.0);
    pub const TEXT_SM: Pixels = px(11.0);
    pub const PAD_X_SM: Pixels = px(4.0);
}

pub struct Menu;

impl Menu {
    pub const PAD: Pixels = px(6.0);
    pub const MIN_W: Pixels = px(176.0);
    pub const GAP: Pixels = px(4.0);
    pub const ROW_H: Pixels = px(26.0);
    pub const ROW_TEXT: Pixels = px(13.0);
    pub const ROW_LINE: Pixels = px(16.0);
    pub const ROW_PAD_X: Pixels = px(10.0);
    pub const ROW_RADIUS: Pixels = px(8.0);
    pub const ICON: Pixels = px(15.0);
    pub const DISABLED: f32 = 0.4;
    pub const LABEL_TEXT: Pixels = px(11.0);
    pub const RULE_INSET: Pixels = px(6.0);
}

pub struct Dialog;

impl Dialog {
    pub const PAD: Pixels = px(20.0);
    pub const GAP: Pixels = px(12.0);
    pub const W_SM: Pixels = px(420.0);
    pub const W_MD: Pixels = px(480.0);
    pub const W_LG: Pixels = px(520.0);
    pub const W_XL: Pixels = px(680.0);
    pub const TITLE: Pixels = px(15.0);
    pub const NOTE: Pixels = px(13.0);
    pub const BTN_H: Pixels = px(32.0);
    pub const CLOSE: Pixels = px(16.0);
    pub const CLOSE_INSET: Pixels = px(16.0);
    pub const OPEN: Duration = Duration::from_millis(200);
    pub const SCALE_FROM: f32 = 0.95;
    pub const ERROR_TEXT: Pixels = px(13.0);
}

pub struct Sheet;

impl Sheet {
    pub const MAX_W: Pixels = px(560.0);
    pub const ENTER: Duration = Duration::from_millis(300);
    pub const EXIT: Duration = Duration::from_millis(200);
}

pub struct Tip;

impl Tip {
    pub const TEXT: Pixels = px(12.0);
    pub const PAD_X: Pixels = px(12.0);
    pub const PAD_Y: Pixels = px(6.0);
    pub const RADIUS: Pixels = px(8.0);
    pub const ARROW: Pixels = px(10.0);
    pub const DELAY: Duration = Duration::from_millis(600);
}

pub struct Toast;

impl Toast {
    pub const W: Pixels = px(416.0);
    pub const GAP: Pixels = px(16.0);
    pub const PAD_Y: Pixels = px(14.0);
    pub const PAD_X: Pixels = px(16.0);
    pub const ICON: Pixels = px(16.0);
    pub const BTN_H: Pixels = px(32.0);
    pub const CLOSE: Pixels = px(24.0);
    pub const PEEK: f32 = 14.0;
    pub const PEEK_SCALE: f32 = 0.05;
}

pub struct Card;

impl Card {
    pub const LINE: f32 = 0.5;
}

pub struct Scrollbar;

impl Scrollbar {
    pub const LANE: Pixels = px(12.0);
    pub const THUMB: Pixels = px(6.0);
    pub const THUMB_MIN: Pixels = px(28.0);
    pub const EDITOR_LANE: Pixels = px(14.0);
}

pub struct SettingRow;

impl SettingRow {
    pub const LABEL: Pixels = px(14.0);
    pub const LABEL_LINE: Pixels = px(20.0);
    pub const HINT: Pixels = px(12.0);
    pub const HINT_LINE: Pixels = px(16.0);
    pub const TEXT_GAP: Pixels = px(4.0);
}

pub struct CodeView;

impl CodeView {
    pub const ROW: Pixels = px(19.0);
    pub const TEXT: Pixels = px(14.0);
}

pub struct CommitFile;

impl CommitFile {
    pub const PAD_Y: Pixels = px(4.0);
    pub const PAD_L: Pixels = px(36.0);
    pub const EDGE: Pixels = px(1.0);
    pub const EDGE_ALPHA: f32 = 0.6;
    pub const TINT_ALPHA: f32 = 0.2;
}

pub struct NoteCard;

impl NoteCard {
    pub const MAX_W: Pixels = px(420.0);
    pub const RING_ALPHA: f32 = 0.38;
    pub const RING_GUTTER_ALPHA: f32 = 0.26;
    pub const BAR: Pixels = px(3.0);
}
