use super::drop_compass::CompassZone;
use super::drop_compass::Box4;
use super::layout::{Edge, Rect};
use super::tab_strip::StripItem;

pub const DRAG_THRESHOLD: f64 = 5.0;
pub const TAB_GAP: f64 = 4.0;
pub const STRIP_SLACK: f64 = 4.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DragSource {
    Pane { key: String, rail: bool },
    Tab { key: String },
    Project { key: String, dir: Option<String>, name: String },
    Group { key: String, tab: String, name: String },
}

impl DragSource {
    pub fn key(&self) -> &str {
        match self {
            DragSource::Pane { key, .. } | DragSource::Tab { key } | DragSource::Project { key, .. } | DragSource::Group { key, .. } => key,
        }
    }

    pub fn is_pane_or_group(&self) -> bool {
        matches!(self, DragSource::Pane { .. } | DragSource::Group { .. })
    }

    pub fn rail_pane(&self) -> bool {
        matches!(self, DragSource::Pane { rail: true, .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropAction {
    Dock { key: String, edge: Edge },
    Swap { key: String },
    NewTab,
    Reorder { slot: usize },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BadFit {
    pub left: f64,
    pub min: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DropPreview {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub edge: Option<Edge>,
    pub zone: Option<CompassZone>,
    pub target: Option<Box4>,
    pub from: Option<Box4>,
    pub bad: Option<BadFit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DragSpring {
    pub key: String,
    pub ms: u32,
    pub n: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabListBox {
    pub left: f64,
    pub scroll_left: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DragGeom {
    pub canvas: Option<Rect>,
    pub strip: Option<Rect>,
    pub panes: Vec<(String, Rect)>,
    pub tabs: Vec<StripItem>,
    pub tab_list: Option<TabListBox>,
}

pub trait DragRules {
    fn can_dock(&self, _src: &DragSource) -> bool {
        true
    }

    fn can_dock_on(&self, _src: &DragSource, _key: &str, _swap: bool) -> bool {
        true
    }

    fn can_spring(&self, _src: &DragSource, _tab: &str) -> bool {
        false
    }
}

pub struct AllowAll;

impl DragRules for AllowAll {}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DragConfig {
    pub compass: bool,
    pub min_pane: Option<f64>,
    pub spring_ms: Option<u32>,
}

