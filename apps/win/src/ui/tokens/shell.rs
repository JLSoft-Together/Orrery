use gpui::{Pixels, px};
use std::time::Duration;

pub struct Frame;

impl Frame {
    pub const PAD_RIGHT: Pixels = px(6.0);
    pub const CARD_RADIUS: Pixels = px(8.0);
    pub const CARD_LINE: Pixels = px(1.0);
    pub const TITLEBAR_H: Pixels = px(36.0);
    pub const WIN_BTN_W: Pixels = px(46.0);
    pub const WIN_BTN_H: Pixels = px(36.0);
    pub const CAPTIONS_W: Pixels = px(138.0);
    pub const WIN_BTN_FADE: Duration = Duration::from_millis(100);
    pub const FOLD_PAD_Y: Pixels = px(4.0);
    pub const FOLD_PAD_X: Pixels = px(8.0);
    pub const FOLD_RADIUS: Pixels = px(4.0);
    pub const FOLD_DISABLED: f32 = 0.45;
    pub const NAME_SIZE: Pixels = px(12.0);
    pub const NAME_H: Pixels = px(24.0);
}

pub struct AppRail;

impl AppRail {
    pub const W: Pixels = px(40.0);
    pub const BTN: Pixels = px(28.0);
    pub const BTN_RADIUS: Pixels = px(8.0);
    pub const ICON: Pixels = px(15.0);
    pub const GAP: Pixels = px(14.0);
    pub const PAD_TOP: Pixels = px(8.0);
    pub const PAD_BOTTOM: Pixels = px(4.0);
    pub const IDLE: f32 = 0.8;
    pub const HOVER: f32 = 0.06;
    pub const ACTIVE: f32 = 0.1;
    pub const LINE_INSET: Pixels = px(10.0);
    pub const TIP_GAP: Pixels = px(6.0);
    pub const PEEK_W: Pixels = px(48.0);
    pub const PEEK_RADIUS: Pixels = px(14.0);
}

pub struct SideTree;

impl SideTree {
    pub const W: Pixels = px(280.0);
    pub const MIN: Pixels = px(220.0);
    pub const MAX: Pixels = px(500.0);
    pub const NAV_PAD_X: Pixels = px(8.0);
    pub const NAV_PAD_Y: Pixels = px(6.0);
    pub const NAV_GAP: Pixels = px(8.0);
    pub const NAV_ICON: Pixels = px(16.0);
    pub const NAV_IDLE: f32 = 0.6;
    pub const NAV_HOVER: f32 = 0.08;
    pub const GROUP_H: Pixels = px(32.0);
    pub const GROUP_PAD_X: Pixels = px(8.0);
    pub const GROUP_TEXT: f32 = 0.8;
    pub const PROJECT_H: Pixels = px(28.0);
    pub const PROJECT_GAP: Pixels = px(6.0);
    pub const PROJECT_ICON: Pixels = px(16.0);
    pub const PROJECT_ICON_RADIUS: Pixels = px(4.0);
    pub const HOST_H: Pixels = px(32.0);
    pub const HOST_RADIUS: Pixels = px(8.0);
    pub const BASE_PAD: Pixels = px(10.0);
    pub const GROUP_INDENT: Pixels = px(10.0);
    pub const CARD_MARGIN: Pixels = px(4.0);
    pub const CARD_RADIUS: Pixels = px(10.0);
    pub const CARD_PAD_RIGHT: Pixels = px(6.0);
    pub const CARD_PAD_Y: Pixels = px(6.0);
    pub const CARD_PAD_Y_SOLO: Pixels = px(8.0);
    pub const STATUS_SLOT: Pixels = px(20.0);
    pub const STATUS_ICON: Pixels = px(13.0);
    pub const AGENT_H: Pixels = px(24.0);
    pub const AGENT_PAD_X: Pixels = px(4.0);
    pub const AGENT_RADIUS: Pixels = px(6.0);
    pub const AGENT_GAP: Pixels = px(4.0);
    pub const FADE: Duration = Duration::from_millis(200);
    pub const UNFOLD: Duration = Duration::from_millis(180);
    pub const FOOT_PAD_X: Pixels = px(8.0);
    pub const FOOT_PAD_Y: Pixels = px(6.0);
    pub const SCROLL_LANE: Pixels = px(8.0);
}

pub struct AgentMark;

impl AgentMark {
    pub const BOX: Pixels = px(10.0);
    pub const BOX_LG: Pixels = px(12.0);
    pub const STROKE: Pixels = px(1.5);
    pub const STROKE_LG: Pixels = px(1.75);
    pub const TRACK: f32 = 0.25;
    pub const STEPS: usize = 12;
    pub const DONE: f32 = 0.75;
    pub const IDLE: f32 = 0.6;
    pub const IDLE_STROKE: Pixels = px(1.0);
    pub const ERROR_DOT: Pixels = px(6.0);
    pub const ERROR_DOT_LG: Pixels = px(8.0);
}

pub struct Tabs;

impl Tabs {
    pub const STRIP_H: Pixels = px(36.0);
    pub const STRIP_PAD: Pixels = px(6.0);
    pub const STRIP_GAP: Pixels = px(6.0);
    pub const H: Pixels = px(26.0);
    pub const RADIUS: Pixels = px(8.0);
    pub const PAD_X: Pixels = px(8.0);
    pub const TEXT: Pixels = px(12.0);
    pub const LINE: Pixels = px(16.0);
    pub const MIN: Pixels = px(88.0);
    pub const MAX: Pixels = px(220.0);
    pub const UNFOCUSED_TEXT: f32 = 0.82;
    pub const DROP_W: Pixels = px(2.0);
    pub const CLOSE: Pixels = px(16.0);
    pub const CLOSE_RADIUS: Pixels = px(6.0);
    pub const CLOSE_ICON: Pixels = px(12.0);
    pub const ADD: Pixels = px(26.0);
    pub const ADD_ICON: Pixels = px(14.0);
    pub const DIVIDER_INSET: Pixels = px(6.0);
    pub const FADE_EDGE: Pixels = px(24.0);
    pub const SCROLL_H: Pixels = px(3.0);
    pub const SCROLL_H_HOVER: Pixels = px(4.0);
    pub const SCROLL_FADE: Duration = Duration::from_millis(150);
}

pub struct Panes;

impl Panes {
    pub const SPLIT_W: Pixels = px(1.0);
    pub const SPLIT_HIT: Pixels = px(7.0);
    pub const SPLIT_HOVER_W: Pixels = px(10.0);
    pub const SPLIT_HOVER_RADIUS: Pixels = px(4.0);
    pub const SPLIT_HOVER_FILL: f32 = 0.06;
    pub const SPLIT_DRAG_FILL: f32 = 0.14;
    pub const SPLIT_LINE: Pixels = px(2.0);
    pub const SPLIT_FADE: Duration = Duration::from_millis(120);
    pub const SPLIT_DELAY: Duration = Duration::from_millis(200);
    pub const TERM_SPLIT_W: Pixels = px(3.0);
    pub const TERM_SPLIT_FADE: Duration = Duration::from_millis(100);
    pub const UNFOCUSED: f32 = 0.9;
    pub const UNFOCUSED_FADE: Duration = Duration::from_millis(140);
}

pub struct PaneHead;

impl PaneHead {
    pub const H: Pixels = px(24.0);
    pub const PAD_LEFT: Pixels = px(4.0);
    pub const PAD_RIGHT: Pixels = px(8.0);
    pub const TEXT: Pixels = px(11.0);
    pub const BADGE_H: Pixels = px(16.0);
    pub const BADGE_PAD_X: Pixels = px(6.0);
    pub const BADGE_TEXT: Pixels = px(10.0);
    pub const RENAME_FILL: f32 = 0.04;
    pub const TERM_PAD: Pixels = px(4.0);
    pub const CRUMB_MIN: Pixels = px(96.0);
}

pub struct StatusBar;

impl StatusBar {
    pub const H: Pixels = px(24.0);
    pub const PAD_X: Pixels = px(14.0);
    pub const GAP: Pixels = px(16.0);
    pub const TEXT: Pixels = px(12.0);
    pub const QUOTA_TEXT: Pixels = px(11.0);
    pub const QUOTA_GAP: Pixels = px(12.0);
    pub const QUOTA_W: Pixels = px(48.0);
    pub const QUOTA_H: Pixels = px(6.0);
    pub const BTN: Pixels = px(20.0);
    pub const BTN_RADIUS: Pixels = px(4.0);
    pub const DETAIL_W: Pixels = px(440.0);
}

pub struct SideRight;

impl SideRight {
    pub const W: Pixels = px(350.0);
    pub const MIN: Pixels = px(220.0);
    pub const STRIP_W: Pixels = px(40.0);
    pub const HEAD_H: Pixels = px(36.0);
    pub const HEAD_TEXT: Pixels = px(11.0);
    pub const TAB: Pixels = px(28.0);
    pub const TAB_RADIUS: Pixels = px(8.0);
    pub const TAB_ICON: Pixels = px(14.0);
    pub const TAB_TEXT: Pixels = px(12.0);
    pub const TAB_PAD_X: Pixels = px(8.0);
    pub const TAB_GAP: Pixels = px(6.0);
    pub const DOT: Pixels = px(7.0);
    pub const DOT_LINE: Pixels = px(1.0);
    pub const MAX: Pixels = px(2000.0);
    pub const MAIN_MIN: Pixels = px(320.0);
    pub const LABELS_MIN: Pixels = px(300.0);
    pub const STRIP_PAD_X: Pixels = px(8.0);
    pub const CACHE: usize = 6;
    pub const CARD_STRIP_H: Pixels = px(40.0);
    pub const TITLE_PAD_R: Pixels = px(4.0);
}

pub struct Changes;

impl Changes {
    pub const BAR_PAD_X: Pixels = px(12.0);
    pub const BAR_PAD_TOP: Pixels = px(6.0);
    pub const BAR_PAD_BOTTOM: Pixels = px(4.0);
    pub const BAR_BTN: Pixels = px(28.0);
    pub const BAR_ICON: Pixels = px(14.0);
    pub const SCOPE_H: Pixels = px(34.0);
    pub const SCOPE_PAD_X: Pixels = px(12.0);
    pub const SCOPE_TEXT: Pixels = px(12.0);
    pub const GROUP_PAD_TOP: Pixels = px(12.0);
    pub const GROUP_H: Pixels = px(24.0);
    pub const GROUP_TEXT: Pixels = px(12.0);
    pub const GROUP_INK: f32 = 0.7;
    pub const COUNT_TEXT: Pixels = px(11.0);
    pub const GROUP_ICON: Pixels = px(14.0);
    pub const ROW_H: Pixels = px(24.0);
    pub const ROW_PAD_Y: Pixels = px(4.0);
    pub const ROW_PAD_RIGHT: Pixels = px(12.0);
    pub const ROW_GAP: Pixels = px(4.0);
    pub const ROW_TEXT: Pixels = px(12.0);
    pub const ROW_ICON: Pixels = px(14.0);
    pub const DIR_TEXT: Pixels = px(11.0);
    pub const MARK_W: Pixels = px(16.0);
    pub const MARK_TEXT: Pixels = px(10.0);
    pub const INDENT: Pixels = px(12.0);
    pub const FILE_INDENT: Pixels = px(20.0);
    pub const DIR_INDENT: Pixels = px(8.0);
    pub const HOVER: f32 = 0.4;
    pub const SELECTED: f32 = 0.6;
    pub const COMMIT_MIN_H: Pixels = px(56.0);
    pub const COMMIT_RADIUS: Pixels = px(8.0);
    pub const COMMIT_PAD_X: Pixels = px(8.0);
    pub const COMMIT_PAD_Y: Pixels = px(6.0);
    pub const COMMIT_TEXT: Pixels = px(12.0);
    pub const COMMIT_MARGIN_X: Pixels = px(12.0);
    pub const COMMIT_MARGIN_BOTTOM: Pixels = px(8.0);
    pub const EMPTY_PAD_X: Pixels = px(16.0);
    pub const EMPTY_PAD_Y: Pixels = px(24.0);
}

pub struct DiffNote;

impl DiffNote {
    pub const SELECT: f32 = 0.38;
    pub const SELECT_GUTTER: f32 = 0.26;
    pub const BAR: Pixels = px(3.0);
    pub const CARD_MAX: Pixels = px(420.0);
    pub const CARD_PAD_TOP: Pixels = px(4.0);
    pub const CARD_PAD_RIGHT: Pixels = px(24.0);
    pub const CARD_PAD_BOTTOM: Pixels = px(6.0);
}

pub struct GitLog;

impl GitLog {
    pub const ROW_H: Pixels = px(24.0);
    pub const LANE: Pixels = px(11.0);
    pub const CURVE: Pixels = px(5.0);
    pub const STROKE: Pixels = px(1.5);
    pub const NODE_R: Pixels = px(3.5);
    pub const HEAD_R: Pixels = px(6.5);
    pub const HEAD_DOT_R: Pixels = px(1.5);
    pub const MERGE_R: Pixels = px(4.5);
    pub const MERGE_HOLE_R: Pixels = px(2.0);
    pub const FILE_PAD_Y: Pixels = px(4.0);
    pub const FILE_PAD_LEFT: Pixels = px(36.0);
    pub const FILE_PAD_RIGHT: Pixels = px(12.0);
    pub const FILE_TEXT: Pixels = px(12.0);
    pub const FILE_ICON: Pixels = px(14.0);
    pub const STAT_TEXT: Pixels = px(11.0);
    pub const FILE_FILL: f32 = 0.2;
    pub const MENU_W: Pixels = px(224.0);
}

pub struct Files;

impl Files {
    pub const BAR_H: Pixels = px(28.0);
    pub const BAR_PAD_X: Pixels = px(8.0);
    pub const BAR_GAP: Pixels = px(6.0);
    pub const BAR_TEXT: Pixels = px(12.0);
    pub const BAR_ICON: Pixels = px(12.0);
    pub const ROW_H: Pixels = px(26.0);
    pub const ROW_RADIUS: Pixels = px(6.0);
    pub const ROW_PAD_X: Pixels = px(8.0);
    pub const ROW_GAP: Pixels = px(4.0);
    pub const ROW_TEXT: Pixels = px(12.0);
    pub const ROW_ICON: Pixels = px(12.0);
    pub const MARK_TEXT: Pixels = px(10.0);
    pub const FIND_FILE_H: Pixels = px(24.0);
    pub const FIND_HIT_H: Pixels = px(28.0);
    pub const FIND_LINE_H: Pixels = px(20.0);
    pub const LOADING: Pixels = px(16.0);
    pub const NOTE_TEXT: Pixels = px(11.0);
    pub const HEAD_MIN_H: Pixels = px(32.0);
    pub const HEAD_PAD_Y: Pixels = px(3.0);
    pub const HEAD_PAD_X: Pixels = px(14.0);
    pub const PATH_TEXT: Pixels = px(12.0);
    pub const OUTLINE_W: Pixels = px(220.0);
    pub const HTTP_W: Pixels = px(340.0);
    pub const HTTP_METHOD_W: Pixels = px(56.0);
}
