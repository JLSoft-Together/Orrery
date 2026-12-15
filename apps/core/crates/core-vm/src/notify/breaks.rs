use crate::entities::parse_ms;

pub const BREAK_MINUTES: f64 = 45.0;
const BREAK_MS: f64 = BREAK_MINUTES * 60_000.0;
const DAY_MS: f64 = 86_400_000.0;

pub fn break_anchor(day_started_at: Option<&str>, now_ms: f64, offset_min: i32) -> Option<f64> {
    let start = day_started_at.map(parse_ms).filter(|v| v.is_finite())?;
    if start > now_ms {
        return None;
    }
    let shift = f64::from(offset_min) * 60_000.0;
    let midnight = ((now_ms + shift) / DAY_MS).floor() * DAY_MS - shift;
    Some(start.max(midnight))
}

pub fn break_slot(anchor: f64, now_ms: f64) -> f64 {
    ((now_ms - anchor) / BREAK_MS).floor()
}

pub fn next_break_at(anchor: f64, now_ms: f64) -> f64 {
    anchor + (break_slot(anchor, now_ms) + 1.0) * BREAK_MS
}
