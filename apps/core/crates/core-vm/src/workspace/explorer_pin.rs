use crate::js::js_number;

pub const EXPLORER_DRAWER_W: f64 = 288.0;
pub const PIN_MIN_CANVAS: f64 = 560.0;
pub const EXPLORER_MIN_W: f64 = 220.0;
pub const EXPLORER_MAX_W: f64 = 640.0;
pub const EXPLORER_PIN_GAP: f64 = 8.0;
pub const PUSH_MIN_CANVAS: f64 = 640.0;

pub fn clamp_explorer_width(width: f64, room: Option<f64>) -> f64 {
    let ceiling = room.map_or(EXPLORER_MAX_W, |r| EXPLORER_MAX_W.min(r).max(EXPLORER_MIN_W));
    if !width.is_finite() {
        return EXPLORER_DRAWER_W;
    }
    ceiling.min(width.max(EXPLORER_MIN_W)).round()
}

pub fn parse_explorer_width(raw: Option<&str>) -> f64 {
    match raw {
        None => EXPLORER_DRAWER_W,
        Some(r) if crate::js::js_trim(r).is_empty() => EXPLORER_DRAWER_W,
        Some(r) => clamp_explorer_width(js_number(r), None),
    }
}

pub fn pinned_room(canvas_free: f64) -> f64 {
    canvas_free - PIN_MIN_CANVAS - EXPLORER_PIN_GAP
}

pub fn drag_width(start_width: f64, start_x: f64, x: f64, room: Option<f64>) -> f64 {
    clamp_explorer_width(start_width + (start_x - x), room)
}

pub fn fit_pinned_width(canvas_total: f64, desired: f64) -> Option<f64> {
    let room = pinned_room(canvas_total);
    (room >= EXPLORER_MIN_W).then(|| clamp_explorer_width(desired, Some(room)))
}

pub fn fits_push(canvas_total: f64, width: f64) -> bool {
    canvas_total.is_finite() && canvas_total > 0.0 && canvas_total - width - EXPLORER_PIN_GAP >= PUSH_MIN_CANVAS
}
