
use super::drop_compass::{compass_zone_at, drop_fit, drop_min, Box4, CompassZone, DropSize, COMPASS_GAP, COMPASS_TILE, DROP_GAP};
use super::layout::{drop_target_at, edge_at, Edge, Rect};
use super::tab_strip::{caret_at, slot_moves, strip_slot};

pub use super::drag_types::{AllowAll, BadFit, DragConfig, DragGeom, DragRules, DragSource, DragSpring, DropAction, DropPreview, TabListBox, DRAG_THRESHOLD, STRIP_SLACK, TAB_GAP};

#[derive(Debug, Clone, PartialEq)]
struct Pending {
    x: f64,
    y: f64,
    id: u32,
    src: DragSource,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerMove<'a> {
    pub x: f64,
    pub y: f64,
    pub id: u32,
    pub swap_key: bool,
    pub tab_under: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropDone {
    pub source: DragSource,
    pub action: DropAction,
}

#[derive(Debug, Default)]
pub struct PaneDrag {
    start: Option<Pending>,
    source: Option<DragSource>,
    action: Option<DropAction>,
    preview: Option<DropPreview>,
    to_strip: bool,
    caret: Option<f64>,
    swapping: bool,
    pointer: (f64, f64),
    spring: Option<DragSpring>,
    spring_seq: u64,
}

fn size_box(r: &Rect, canvas: &Rect) -> Box4 {
    Box4 { left: r.left - canvas.left, top: r.top - canvas.top, width: r.right - r.left, height: r.bottom - r.top }
}

fn zone_edge(z: CompassZone) -> Option<Edge> {
    match z {
        CompassZone::Left => Some(Edge::Left),
        CompassZone::Right => Some(Edge::Right),
        CompassZone::Top => Some(Edge::Top),
        CompassZone::Bottom => Some(Edge::Bottom),
        CompassZone::Center => None,
    }
}

fn halve(b: Box4, zone: CompassZone) -> Box4 {
    let mut o = b;
    match zone {
        CompassZone::Left | CompassZone::Right => o.width /= 2.0,
        _ => o.height /= 2.0,
    }
    if zone == CompassZone::Right {
        o.left += o.width;
    }
    if zone == CompassZone::Bottom {
        o.top += o.height;
    }
    o
}

impl PaneDrag {
    pub fn new() -> PaneDrag {
        PaneDrag::default()
    }

    pub fn source(&self) -> Option<&DragSource> {
        self.source.as_ref()
    }

    pub fn preview(&self) -> Option<&DropPreview> {
        self.preview.as_ref()
    }

    pub fn action(&self) -> Option<&DropAction> {
        self.action.as_ref()
    }

    pub fn to_strip(&self) -> bool {
        self.to_strip
    }

    pub fn caret(&self) -> Option<f64> {
        self.caret
    }

    pub fn swapping(&self) -> bool {
        self.swapping
    }

    pub fn pointer(&self) -> (f64, f64) {
        self.pointer
    }

    pub fn spring(&self) -> Option<&DragSpring> {
        self.spring.as_ref()
    }

    pub fn tracking(&self) -> bool {
        self.start.is_some()
    }

    pub fn down(&mut self, x: f64, y: f64, pointer_id: u32, button: u8, src: DragSource) -> bool {
        if button != 0 || self.start.is_some() {
            return false;
        }
        self.start = Some(Pending { x, y, id: pointer_id, src });
        true
    }

    pub fn moved(&mut self, p: PointerMove<'_>, geom: &DragGeom, rules: &dyn DragRules, cfg: &DragConfig) -> Option<DragSpring> {
        let PointerMove { x, y, id: pointer_id, swap_key, tab_under } = p;
        let start = self.start.as_ref().filter(|s| s.id == pointer_id)?;
        if self.source.is_none() {
            if (x - start.x).hypot(y - start.y) < DRAG_THRESHOLD {
                return None;
            }
            let needs_canvas = matches!(start.src, DragSource::Project { .. }) || start.src.rail_pane();
            if needs_canvas && !geom.canvas.is_some_and(|c| x >= c.left && x <= c.right && y >= c.top && y <= c.bottom) {
                return None;
            }
            self.source = Some(start.src.clone());
        }
        self.swapping = swap_key;
        self.pointer = (x, y);
        self.hit_test(x, y, geom, rules, cfg);
        let is_pane = matches!(self.source, Some(DragSource::Pane { .. }));
        if cfg.spring_ms.is_some() && is_pane && cfg.compass {
            return self.track_spring(tab_under, rules, cfg);
        }
        None
    }

    fn stop_spring(&mut self) {
        self.spring = None;
    }

    fn track_spring(&mut self, tab: Option<&str>, rules: &dyn DragRules, cfg: &DragConfig) -> Option<DragSpring> {
        let (ms, src) = (cfg.spring_ms?, self.source.as_ref()?);
        let Some(key) = tab.filter(|k| rules.can_spring(src, k)) else {
            self.stop_spring();
            return None;
        };
        if self.spring.as_ref().is_some_and(|s| s.key == key) {
            return None;
        }
        self.spring_seq += 1;
        let s = DragSpring { key: key.to_string(), ms, n: self.spring_seq };
        self.spring = Some(s.clone());
        Some(s)
    }

    pub fn fire_spring(&mut self, n: u64) -> Option<String> {
        self.source.as_ref()?;
        if self.spring.as_ref().map(|s| s.n) != Some(n) {
            return None;
        }
        self.spring.take().map(|s| s.key)
    }

    pub fn rehit(&mut self, geom: &DragGeom, rules: &dyn DragRules, cfg: &DragConfig) {
        if self.source.is_some() {
            let (x, y) = self.pointer;
            self.hit_test(x, y, geom, rules, cfg);
        }
    }

    pub fn swap_changed(&mut self, swap_key: bool, geom: &DragGeom, rules: &dyn DragRules, cfg: &DragConfig) {
        if self.source.is_none() || swap_key == self.swapping {
            return;
        }
        self.swapping = swap_key;
        self.rehit(geom, rules, cfg);
    }

    pub fn escape(&mut self) -> bool {
        if self.source.is_none() {
            return false;
        }
        self.finish(false);
        true
    }

    pub fn up(&mut self, pointer_id: u32) -> Option<DropDone> {
        if self.start.as_ref().is_none_or(|s| s.id != pointer_id) {
            return None;
        }
        self.finish(true)
    }

    pub fn cancel_pointer(&mut self, pointer_id: u32) {
        if self.start.as_ref().is_some_and(|s| s.id == pointer_id) {
            self.finish(false);
        }
    }

    pub fn cancel(&mut self) {
        self.finish(false);
    }

    fn finish(&mut self, commit: bool) -> Option<DropDone> {
        let src = self.source.take();
        let act = self.action.take();
        self.start = None;
        self.preview = None;
        self.to_strip = false;
        self.caret = None;
        self.swapping = false;
        self.stop_spring();
        match (commit, src, act) {
            (true, Some(source), Some(action)) => Some(DropDone { source, action }),
            _ => None,
        }
    }

    fn reorder_at(&mut self, key: &str, x: f64, geom: &DragGeom) {
        let Some(list) = geom.tab_list else { return };
        let slot = strip_slot(&geom.tabs, x - list.left + list.scroll_left);
        let order: Vec<String> = geom.tabs.iter().map(|t| t.key.clone()).collect();
        if !slot_moves(&order, key, slot as i64) {
            return;
        }
        self.action = Some(DropAction::Reorder { slot });
        self.caret = caret_at(&geom.tabs, slot as i64, TAB_GAP);
    }

    fn hit_test(&mut self, x: f64, y: f64, geom: &DragGeom, rules: &dyn DragRules, cfg: &DragConfig) {
        self.action = None;
        self.preview = None;
        self.to_strip = false;
        self.caret = None;
        let (Some(src), Some(canvas)) = (self.source.clone(), geom.canvas) else { return };
        if let Some(strip) = geom.strip {
            let in_x = x >= strip.left && x <= strip.right;
            if src.is_pane_or_group() && in_x && y >= strip.top && y <= strip.bottom {
                self.action = Some(DropAction::NewTab);
                self.to_strip = true;
                return;
            }
            if matches!(src, DragSource::Tab { .. }) && in_x && y <= strip.bottom + STRIP_SLACK {
                self.reorder_at(src.key(), x, geom);
                return;
            }
        }
        if !rules.can_dock(&src) {
            return;
        }
        let exclude = src.is_pane_or_group().then(|| src.key());
        let Some(hit) = drop_target_at(&geom.panes, x, y, exclude) else { return };
        let Some((_, r)) = geom.panes.iter().find(|(k, _)| *k == hit.key) else { return };
        if cfg.compass {
            return self.compass_hit(&src, &hit.key, r, &canvas, (x, y), rules, cfg, geom);
        }
        let swap = matches!(src, DragSource::Pane { .. }) && self.swapping;
        if !rules.can_dock_on(&src, &hit.key, swap) {
            return;
        }
        self.action = Some(if swap { DropAction::Swap { key: hit.key.clone() } } else { DropAction::Dock { key: hit.key.clone(), edge: hit.edge } });
        let b = size_box(r, &canvas);
        let zone = CompassZone::from(hit.edge);
        let shown = if swap { b } else { halve(b, zone) };
        self.preview = Some(DropPreview { left: shown.left, top: shown.top, width: shown.width, height: shown.height, edge: if swap { None } else { Some(hit.edge) }, ..DropPreview::default() });
    }

    #[allow(clippy::too_many_arguments)]
    fn compass_hit(&mut self, src: &DragSource, key: &str, r: &Rect, canvas: &Rect, at: (f64, f64), rules: &dyn DragRules, cfg: &DragConfig, geom: &DragGeom) {
        let found = compass_zone_at(r, at.0, at.1, COMPASS_TILE, COMPASS_GAP);
        let own_pane = matches!(src, DragSource::Pane { rail: false, .. });
        let zone = if found.zone == CompassZone::Center && !own_pane {
            edge_at(r, at.0, at.1).into()
        } else if self.swapping && own_pane {
            CompassZone::Center
        } else {
            found.zone
        };
        let swap = zone == CompassZone::Center;
        if !rules.can_dock_on(src, key, swap) {
            return;
        }
        let target = size_box(r, canvas);
        let fit = drop_fit(DropSize { width: target.width, height: target.height }, zone, cfg.min_pane.unwrap_or_else(drop_min), DROP_GAP);
        let own = match src {
            DragSource::Pane { key, .. } => geom.panes.iter().find(|(k, _)| k == key).map(|(_, r)| size_box(r, canvas)),
            _ => None,
        };
        let from = if swap { own } else { None };
        let shown = if swap { target } else { halve(target, zone) };
        self.preview = Some(DropPreview {
            left: shown.left,
            top: shown.top,
            width: shown.width,
            height: shown.height,
            edge: if swap { None } else { zone_edge(zone) },
            zone: Some(zone),
            target: Some(target),
            from,
            bad: (!fit.ok).then_some(BadFit { left: fit.left, min: fit.min }),
        });
        if !fit.ok {
            return;
        }
        self.action = Some(match zone_edge(zone) {
            None => DropAction::Swap { key: key.to_string() },
            Some(edge) => DropAction::Dock { key: key.to_string(), edge },
        });
    }
}
