use std::sync::Mutex;

use core_vm::workspace::drag::{AllowAll, DragConfig, DragGeom, DragSource, DropAction, DropPreview, PaneDrag, PointerMove};
use core_vm::workspace::drop_compass::{compass_tiles, drop_fit, CompassZone, DropSize, COMPASS_GAP, COMPASS_TILE, DROP_GAP};
use core_vm::workspace::layout::{Edge, Rect};

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct WsRectDto {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsKeyRectDto {
    pub key: String,
    pub rect: WsRectDto,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsPreviewDto {
    pub rect: WsRectDto,
    pub edge: Option<String>,
    pub zone: Option<String>,
    pub target: Option<WsRectDto>,
    pub from: Option<WsRectDto>,
    pub bad: bool,
    pub bad_left: f64,
    pub bad_min: f64,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsDropDto {
    pub source_kind: String,
    pub source_key: String,
    pub kind: String,
    pub key: Option<String>,
    pub edge: Option<String>,
    pub slot: u32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsDragStateDto {
    pub dragging: bool,
    pub swapping: bool,
    pub preview: Option<WsPreviewDto>,
    pub action: Option<WsDropDto>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsTileDto {
    pub zone: String,
    pub left: f64,
    pub top: f64,
    pub size: f64,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WsFitDto {
    pub ok: bool,
    pub left: f64,
    pub min: f64,
}

struct Inner {
    drag: PaneDrag,
    geom: DragGeom,
    cfg: DragConfig,
}

#[derive(uniffi::Object)]
pub struct WsDragFfi {
    inner: Mutex<Inner>,
}

fn rect_of(r: &WsRectDto) -> Rect {
    Rect { left: r.left, top: r.top, right: r.left + r.width, bottom: r.top + r.height }
}

fn rect_dto(b: core_vm::workspace::drop_compass::Box4) -> WsRectDto {
    WsRectDto { left: b.left, top: b.top, width: b.width, height: b.height }
}

fn edge_name(e: Edge) -> String {
    match e {
        Edge::Left => "left",
        Edge::Right => "right",
        Edge::Top => "top",
        Edge::Bottom => "bottom",
    }
    .to_string()
}

fn zone_name(z: CompassZone) -> String {
    match z {
        CompassZone::Top => "top",
        CompassZone::Left => "left",
        CompassZone::Center => "center",
        CompassZone::Right => "right",
        CompassZone::Bottom => "bottom",
    }
    .to_string()
}

fn zone_of(s: &str) -> Option<CompassZone> {
    Some(match s {
        "top" => CompassZone::Top,
        "left" => CompassZone::Left,
        "center" => CompassZone::Center,
        "right" => CompassZone::Right,
        "bottom" => CompassZone::Bottom,
        _ => return None,
    })
}

fn preview_dto(p: &DropPreview) -> WsPreviewDto {
    WsPreviewDto {
        rect: WsRectDto { left: p.left, top: p.top, width: p.width, height: p.height },
        edge: p.edge.map(edge_name),
        zone: p.zone.map(zone_name),
        target: p.target.map(rect_dto),
        from: p.from.map(rect_dto),
        bad: p.bad.is_some(),
        bad_left: p.bad.map(|b| b.left).unwrap_or(0.0),
        bad_min: p.bad.map(|b| b.min).unwrap_or(0.0),
    }
}

fn source_parts(s: &DragSource) -> (&'static str, String) {
    match s {
        DragSource::Pane { key, .. } => ("pane", key.clone()),
        DragSource::Tab { key } => ("tab", key.clone()),
        DragSource::Project { key, .. } => ("project", key.clone()),
        DragSource::Group { key, .. } => ("group", key.clone()),
    }
}

fn drop_dto(source: &DragSource, action: &DropAction) -> WsDropDto {
    let (source_kind, source_key) = source_parts(source);
    let (kind, key, edge, slot) = match action {
        DropAction::Dock { key, edge } => ("dock", Some(key.clone()), Some(edge_name(*edge)), 0),
        DropAction::Swap { key } => ("swap", Some(key.clone()), None, 0),
        DropAction::NewTab => ("newtab", None, None, 0),
        DropAction::Reorder { slot } => ("reorder", None, None, *slot as u32),
    };
    WsDropDto { source_kind: source_kind.to_string(), source_key, kind: kind.to_string(), key, edge, slot }
}

impl Inner {
    fn state(&self) -> WsDragStateDto {
        WsDragStateDto {
            dragging: self.drag.source().is_some(),
            swapping: self.drag.swapping(),
            preview: self.drag.preview().map(preview_dto),
            action: match (self.drag.source(), self.drag.action()) {
                (Some(s), Some(a)) => Some(drop_dto(s, a)),
                _ => None,
            },
        }
    }
}

#[uniffi::export]
impl WsDragFfi {
    #[uniffi::constructor]
    pub fn new(min_pane: Option<f64>) -> WsDragFfi {
        WsDragFfi { inner: Mutex::new(Inner { drag: PaneDrag::new(), geom: DragGeom::default(), cfg: DragConfig { compass: true, min_pane, spring_ms: None } }) }
    }

    pub fn set_geom(&self, canvas: WsRectDto, panes: Vec<WsKeyRectDto>) {
        let mut i = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        i.geom.canvas = Some(rect_of(&canvas));
        i.geom.panes = panes.iter().filter(|p| p.rect.width > 0.0 && p.rect.height > 0.0).map(|p| (p.key.clone(), rect_of(&p.rect))).collect();
    }

    pub fn down(&self, x: f64, y: f64, pointer: u32, kind: String, key: String) -> bool {
        let src = match kind.as_str() {
            "tab" => DragSource::Tab { key },
            "group" => DragSource::Group { tab: String::new(), name: String::new(), key },
            _ => DragSource::Pane { key, rail: false },
        };
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).drag.down(x, y, pointer, 0, src)
    }

    pub fn moved(&self, x: f64, y: f64, pointer: u32, swap_key: bool) -> WsDragStateDto {
        let mut i = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let inner = &mut *i;
        inner.drag.moved(PointerMove { x, y, id: pointer, swap_key, tab_under: None }, &inner.geom, &AllowAll, &inner.cfg);
        inner.state()
    }

    pub fn swap_changed(&self, swap_key: bool) -> WsDragStateDto {
        let mut i = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let inner = &mut *i;
        inner.drag.swap_changed(swap_key, &inner.geom, &AllowAll, &inner.cfg);
        inner.state()
    }

    pub fn up(&self, pointer: u32) -> Option<WsDropDto> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).drag.up(pointer).map(|d| drop_dto(&d.source, &d.action))
    }

    pub fn escape(&self) -> bool {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).drag.escape()
    }

    pub fn cancel(&self) {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).drag.cancel();
    }

    pub fn tracking(&self) -> bool {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).drag.tracking()
    }

    pub fn state(&self) -> WsDragStateDto {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).state()
    }
}

#[uniffi::export]
pub fn ws_compass_tiles(left: f64, top: f64, width: f64, height: f64) -> Vec<WsTileDto> {
    let r = Rect { left, top, right: left + width, bottom: top + height };
    compass_tiles(&r, COMPASS_TILE, COMPASS_GAP).into_iter().map(|t| WsTileDto { zone: zone_name(t.zone), left: t.left, top: t.top, size: t.size }).collect()
}

#[uniffi::export]
pub fn ws_drop_fit(width: f64, height: f64, zone: String, min: f64) -> WsFitDto {
    let f = drop_fit(DropSize { width, height }, zone_of(&zone).unwrap_or(CompassZone::Center), min, DROP_GAP);
    WsFitDto { ok: f.ok, left: f.left, min: f.min }
}
