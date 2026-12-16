use alacritty_terminal::vte::ansi::{CursorShape, CursorStyle};
use gpui::{Bounds, Pixels, point, px, size};
use std::time::Duration;

pub const BLINK: Duration = Duration::from_millis(530);
pub const BLINK_IDLE: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorKind {
    Block,
    Bar,
    Underline,
    Hollow,
}

pub fn cursor_kind(style: CursorStyle) -> Option<CursorKind> {
    match style.shape {
        CursorShape::Hidden => None,
        CursorShape::Block => Some(CursorKind::Block),
        CursorShape::Beam => Some(CursorKind::Bar),
        CursorShape::Underline => Some(CursorKind::Underline),
        CursorShape::HollowBlock => Some(CursorKind::Hollow),
    }
}

pub fn blink_on(focused: bool, since_input: Duration) -> bool {
    if !focused || since_input >= BLINK_IDLE {
        return true;
    }
    (since_input.as_millis() / BLINK.as_millis()).is_multiple_of(2)
}

pub fn blink_idle(since_input: Duration) -> bool {
    since_input >= BLINK_IDLE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorPaint {
    pub row: u16,
    pub col: u16,
    pub wide: bool,
    pub kind: CursorKind,
    pub blinking: bool,
}

pub fn cursor_visible(focused: bool, blinking: bool, blink_on: bool) -> bool {
    !focused || !blinking || blink_on
}

pub struct CursorQuads {
    pub rects: Vec<Bounds<Pixels>>,
    pub inverted_text: bool,
}

fn outline(cell: Bounds<Pixels>, t: Pixels) -> Vec<Bounds<Pixels>> {
    let (o, s) = (cell.origin, cell.size);
    vec![
        Bounds::new(o, size(s.width, t)),
        Bounds::new(point(o.x, o.y + s.height - t), size(s.width, t)),
        Bounds::new(point(o.x, o.y + t), size(t, (s.height - t * 2.0).max(px(0.0)))),
        Bounds::new(point(o.x + s.width - t, o.y + t), size(t, (s.height - t * 2.0).max(px(0.0)))),
    ]
}

pub fn cursor_quads(kind: CursorKind, focused: bool, cell: Bounds<Pixels>) -> CursorQuads {
    let t = px(1.0);
    let thick = px(2.0).min(cell.size.height).min(cell.size.width);
    if !focused || kind == CursorKind::Hollow {
        return CursorQuads { rects: outline(cell, t), inverted_text: false };
    }
    let (o, s) = (cell.origin, cell.size);
    let rects = match kind {
        CursorKind::Block => vec![cell],
        CursorKind::Bar => vec![Bounds::new(o, size(thick, s.height))],
        CursorKind::Underline => vec![Bounds::new(point(o.x, o.y + s.height - thick), size(s.width, thick))],
        CursorKind::Hollow => outline(cell, t),
    };
    CursorQuads { rects, inverted_text: kind == CursorKind::Block }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(shape: CursorShape, blinking: bool) -> CursorStyle {
        CursorStyle { shape, blinking }
    }

    #[test]
    fn decscusr_maps_and_steady_block_stays_block() {
        assert_eq!(cursor_kind(style(CursorShape::Block, false)), Some(CursorKind::Block));
        assert_eq!(cursor_kind(style(CursorShape::Block, true)), Some(CursorKind::Block));
        assert_eq!(cursor_kind(style(CursorShape::Underline, false)), Some(CursorKind::Underline));
        assert_eq!(cursor_kind(style(CursorShape::Beam, true)), Some(CursorKind::Bar));
        assert_eq!(cursor_kind(style(CursorShape::HollowBlock, false)), Some(CursorKind::Hollow));
        assert_eq!(cursor_kind(style(CursorShape::Hidden, false)), None);
    }

    #[test]
    fn steady_cursor_never_blinks_off() {
        assert!(cursor_visible(true, false, false));
        assert!(!cursor_visible(true, true, false));
        assert!(cursor_visible(false, true, false));
        assert!(cursor_visible(true, true, true));
    }

    #[test]
    fn blink_only_when_focused_and_stops_when_idle() {
        assert!(blink_on(false, Duration::from_millis(600)));
        assert!(blink_on(true, Duration::ZERO));
        assert!(!blink_on(true, Duration::from_millis(600)));
        assert!(blink_on(true, Duration::from_millis(1100)));
        assert!(blink_on(true, BLINK_IDLE + Duration::from_millis(600)));
        assert!(blink_idle(BLINK_IDLE) && !blink_idle(Duration::from_secs(1)));
    }

    fn cell() -> Bounds<Pixels> {
        Bounds::new(point(px(10.0), px(20.0)), size(px(8.0), px(16.0)))
    }

    #[test]
    fn shapes_produce_expected_quads() {
        let b = cursor_quads(CursorKind::Block, true, cell());
        assert_eq!(b.rects, vec![cell()]);
        assert!(b.inverted_text);
        let bar = cursor_quads(CursorKind::Bar, true, cell());
        assert_eq!(bar.rects[0].size, size(px(2.0), px(16.0)));
        assert!(!bar.inverted_text);
        let u = cursor_quads(CursorKind::Underline, true, cell());
        assert_eq!(u.rects[0].origin.y, px(34.0));
        assert_eq!(u.rects[0].size.width, px(8.0));
    }

    #[test]
    fn unfocused_is_hollow_outline_for_every_shape() {
        for k in [CursorKind::Block, CursorKind::Bar, CursorKind::Underline, CursorKind::Hollow] {
            let q = cursor_quads(k, false, cell());
            assert_eq!(q.rects.len(), 4, "{k:?}");
            assert!(!q.inverted_text);
            let w: f32 = q.rects.iter().map(|r| f32::from(r.size.width) * f32::from(r.size.height)).sum();
            assert!(w < 8.0 * 16.0 / 2.0, "{k:?} outline not filled");
        }
        assert_eq!(cursor_quads(CursorKind::Hollow, true, cell()).rects.len(), 4);
    }

    #[test]
    fn tiny_cell_does_not_go_negative() {
        let tiny = Bounds::new(point(px(0.0), px(0.0)), size(px(1.0), px(1.0)));
        for k in [CursorKind::Block, CursorKind::Bar, CursorKind::Underline, CursorKind::Hollow] {
            for f in [true, false] {
                assert!(cursor_quads(k, f, tiny).rects.iter().all(|r| r.size.width >= px(0.0) && r.size.height >= px(0.0)));
            }
        }
    }
}
