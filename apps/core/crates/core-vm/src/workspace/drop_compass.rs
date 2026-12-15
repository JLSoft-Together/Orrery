use serde::{Deserialize, Serialize};

use super::layout::{edge_at, Edge, Rect, MIN_PANE};

pub const COMPASS_TILE: f64 = 44.0;
pub const COMPASS_GAP: f64 = 4.0;
pub const DROP_GAP: f64 = 8.0;
pub const DOCK_PERCENT: f64 = 50.0;

pub fn drop_min() -> f64 {
    MIN_PANE.w
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompassZone {
    Top,
    Left,
    Center,
    Right,
    Bottom,
}

impl From<Edge> for CompassZone {
    fn from(e: Edge) -> CompassZone {
        match e {
            Edge::Left => CompassZone::Left,
            Edge::Right => CompassZone::Right,
            Edge::Top => CompassZone::Top,
            Edge::Bottom => CompassZone::Bottom,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TileBox {
    pub zone: CompassZone,
    pub left: f64,
    pub top: f64,
    pub size: f64,
}

const SLOTS: [(CompassZone, f64, f64); 5] = [(CompassZone::Top, 0.0, -1.0), (CompassZone::Left, -1.0, 0.0), (CompassZone::Center, 0.0, 0.0), (CompassZone::Right, 1.0, 0.0), (CompassZone::Bottom, 0.0, 1.0)];

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub fn compass_center(r: &Rect) -> Point {
    Point { x: (r.left + r.right) / 2.0, y: (r.top + r.bottom) / 2.0 }
}

pub fn compass_tiles(r: &Rect, tile: f64, gap: f64) -> Vec<TileBox> {
    let c = compass_center(r);
    let step = tile + gap;
    SLOTS.iter().map(|(zone, dx, dy)| TileBox { zone: *zone, left: c.x + dx * step - tile / 2.0, top: c.y + dy * step - tile / 2.0, size: tile }).collect()
}

pub fn tile_at(r: &Rect, x: f64, y: f64, tile: f64, gap: f64) -> Option<CompassZone> {
    compass_tiles(r, tile, gap).into_iter().find(|b| x >= b.left && x <= b.left + b.size && y >= b.top && y <= b.top + b.size).map(|b| b.zone)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoneHit {
    pub zone: CompassZone,
    pub on_tile: bool,
}

pub fn compass_zone_at(r: &Rect, x: f64, y: f64, tile: f64, gap: f64) -> ZoneHit {
    match tile_at(r, x, y, tile, gap) {
        Some(zone) => ZoneHit { zone, on_tile: true },
        None => ZoneHit { zone: edge_at(r, x, y).into(), on_tile: false },
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct DropSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct DropFit {
    pub ok: bool,
    pub left: f64,
    pub min: f64,
}

pub fn drop_fit(size: DropSize, zone: CompassZone, min: f64, gap: f64) -> DropFit {
    if zone == CompassZone::Center {
        return DropFit { ok: true, left: size.width.min(size.height).floor(), min };
    }
    let span = if matches!(zone, CompassZone::Left | CompassZone::Right) { size.width } else { size.height };
    let left = ((span - gap) / 2.0).floor().max(0.0);
    DropFit { ok: left >= min, left, min }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Box4 {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

pub fn zone_rect(r: Box4, zone: CompassZone) -> Box4 {
    match zone {
        CompassZone::Center => r,
        CompassZone::Left => Box4 { width: r.width / 2.0, ..r },
        CompassZone::Right => Box4 { left: r.left + r.width / 2.0, width: r.width / 2.0, ..r },
        CompassZone::Top => Box4 { height: r.height / 2.0, ..r },
        CompassZone::Bottom => Box4 { top: r.top + r.height / 2.0, height: r.height / 2.0, ..r },
    }
}
