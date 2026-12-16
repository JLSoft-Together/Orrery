use std::cell::Cell;
use std::rc::Rc;

pub const DEFAULT_SIZE: (f32, f32) = (1360.0, 860.0);
pub const MAIN_MIN: (f32, f32) = (420.0, 480.0);
pub const MIN_SAVED: (u32, u32) = (420, 480);
pub const COMPACT_SIZE: (f32, f32) = (440.0, 720.0);
pub const COMPACT_MIN: (f32, f32) = (320.0, 360.0);
pub const TOP_SLACK: i32 = 8;
pub const SAVE_DEBOUNCE_MS: u64 = 500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhysRect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub rect: PhysRect,
    pub scale: f32,
    pub primary: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Logical {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub rect: PhysRect,
    pub maximized: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub bounds: Option<Logical>,
    pub maximized: bool,
    pub restored: bool,
}

fn right(r: &PhysRect) -> i64 {
    i64::from(r.x) + i64::from(r.w)
}

fn bottom(r: &PhysRect) -> i64 {
    i64::from(r.y) + i64::from(r.h)
}

fn on_monitor(s: &PhysRect, m: &Monitor) -> bool {
    let p = &m.rect;
    i64::from(s.x) < right(p) && right(s) > i64::from(p.x) && i64::from(s.y) >= i64::from(p.y) - i64::from(TOP_SLACK) && i64::from(s.y) < bottom(p)
}

pub fn on_screen(saved: &PhysRect, monitors: &[Monitor]) -> bool {
    monitors.iter().any(|m| on_monitor(saved, m))
}

fn contains_point(m: &Monitor, x: i32, y: i32) -> bool {
    let p = &m.rect;
    x >= p.x && i64::from(x) < right(p) && y >= p.y && i64::from(y) < bottom(p)
}

pub fn monitor_for<'a>(rect: &PhysRect, monitors: &'a [Monitor]) -> Option<&'a Monitor> {
    monitors.iter().find(|m| contains_point(m, rect.x, rect.y)).or_else(|| monitors.iter().find(|m| on_monitor(rect, m)))
}

pub fn primary(monitors: &[Monitor]) -> Option<&Monitor> {
    monitors.iter().find(|m| m.primary).or_else(|| monitors.first())
}

fn safe_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 { scale } else { 1.0 }
}

pub fn to_logical(rect: &PhysRect, scale: f32) -> Logical {
    let s = safe_scale(scale);
    Logical { x: rect.x as f32 / s, y: rect.y as f32 / s, w: rect.w as f32 / s, h: rect.h as f32 / s }
}

pub fn to_physical(l: &Logical, scale: f32) -> PhysRect {
    let s = safe_scale(scale);
    PhysRect { x: (l.x * s).round() as i32, y: (l.y * s).round() as i32, w: (l.w * s).round().max(0.0) as u32, h: (l.h * s).round().max(0.0) as u32 }
}

pub fn centered(size: (f32, f32), monitor: &Monitor) -> Logical {
    let s = safe_scale(monitor.scale);
    let origin = to_logical(&monitor.rect, s);
    let (w, h) = (size.0.min(origin.w), size.1.min(origin.h));
    Logical { x: origin.x + (origin.w - w) / 2.0, y: origin.y + (origin.h - h) / 2.0, w, h }
}

pub fn place(saved: Option<&Saved>, monitors: &[Monitor], default_size: (f32, f32)) -> Placement {
    if let Some(s) = saved.filter(|s| s.rect.w >= MIN_SAVED.0 && s.rect.h >= MIN_SAVED.1)
        && let Some(m) = monitor_for(&s.rect, monitors)
    {
        return Placement { bounds: Some(to_logical(&s.rect, m.scale)), maximized: s.maximized, restored: true };
    }
    let bounds = primary(monitors).map(|m| centered(default_size, m));
    Placement { bounds, maximized: false, restored: false }
}

pub fn merge_save(prev: Option<&Saved>, current: Option<PhysRect>, maximized: bool) -> Saved {
    let base = prev.copied();
    match (base, current) {
        (Some(p), _) if maximized && p.rect.w >= MIN_SAVED.0 && p.rect.h >= MIN_SAVED.1 => Saved { rect: p.rect, maximized },
        (_, Some(rect)) => Saved { rect, maximized },
        (Some(p), None) => Saved { rect: p.rect, maximized },
        (None, None) => Saved { rect: PhysRect::default(), maximized },
    }
}

#[derive(Clone, Default)]
pub struct Debounce(Rc<Cell<u64>>);

impl Debounce {
    pub fn bump(&self) -> u64 {
        let g = self.0.get() + 1;
        self.0.set(g);
        g
    }

    pub fn is_latest(&self, g: u64) -> bool {
        self.0.get() == g
    }
}
