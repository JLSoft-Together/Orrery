use super::parse::{TermMenu, TermMenuItem};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenBox {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseGate {
    pub button: i32,
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
}

pub fn row_at(b: ScreenBox, rows: i64, x: f64, y: f64) -> Option<i64> {
    if rows <= 0 || b.width <= 0.0 || b.height <= 0.0 {
        return None;
    }
    if x < b.left || x >= b.left + b.width || y < b.top || y >= b.top + b.height {
        return None;
    }
    Some((rows - 1).min((((y - b.top) / b.height) * rows as f64).floor() as i64))
}

pub fn item_at_row(menu: Option<&TermMenu>, row: Option<i64>) -> Option<&TermMenuItem> {
    let (menu, row) = (menu?, row?);
    menu.items.iter().find(|i| i.row as i64 == row)
}

pub fn row_box(b: ScreenBox, rows: i64, row: i64) -> ScreenBox {
    let h = b.height / rows as f64;
    ScreenBox {
        left: b.left,
        top: b.top + row as f64 * h,
        width: b.width,
        height: h,
    }
}

pub fn is_plain_click(e: MouseGate) -> bool {
    e.button == 0 && !e.shift && !e.alt && !e.ctrl && !e.meta
}
