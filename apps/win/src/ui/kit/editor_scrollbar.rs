use crate::ui::tokens::parts::Editor;
use gpui::{AnyElement, App, Bounds, DispatchPhase, ListState, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, UniformListScrollHandle, Window, canvas, div, point, prelude::*, px, rgba};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Y,
    X,
}

impl Axis {
    fn at(self, p: Point<Pixels>) -> f32 {
        f32::from(match self {
            Axis::Y => p.y,
            Axis::X => p.x,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thumb {
    pub top: f32,
    pub len: f32,
}

pub fn thumb(view: f32, content: f32, offset: f32, track: f32, min_len: f32) -> Option<Thumb> {
    if view <= 0.0 || track <= 0.0 || content <= view + 0.5 {
        return None;
    }
    let len = (track * view / content).max(min_len).min(track);
    let room = (content - view).max(1.0);
    let top = ((-offset).clamp(0.0, room) / room) * (track - len);
    Some(Thumb { top, len })
}

pub fn offset_after_drag(start_offset: f32, dy: f32, view: f32, content: f32, track: f32, len: f32) -> f32 {
    let room = (content - view).max(0.0);
    let span = (track - len).max(1.0);
    (start_offset - dy * room / span).clamp(-room, 0.0)
}

pub fn offset_after_page(offset: f32, down: bool, view: f32, content: f32) -> f32 {
    let room = (content - view).max(0.0);
    (offset + if down { -view } else { view }).clamp(-room, 0.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    pub view: f32,
    pub content: f32,
    pub off: f32,
}

#[derive(Clone)]
pub enum ScrollSrc {
    Uniform { handle: UniformListScrollHandle, row: f32, count: usize },
    List(ListState),
}

impl ScrollSrc {
    pub fn geom(&self, axis: Axis, fallback: f32) -> Geom {
        match (self, axis) {
            (ScrollSrc::Uniform { handle, row, count }, Axis::Y) => {
                let st = handle.0.borrow();
                let view = f32::from(st.base_handle.bounds().size.height);
                Geom { view: if view > 0.0 { view } else { fallback }, content: *count as f32 * row, off: f32::from(st.base_handle.offset().y) }
            }
            (ScrollSrc::Uniform { handle, .. }, Axis::X) => {
                let st = handle.0.borrow();
                let view = f32::from(st.base_handle.bounds().size.width);
                let view = if view > 0.0 { view } else { fallback };
                Geom { view, content: st.last_item_size.map_or(view, |s| f32::from(s.contents.width)), off: f32::from(st.base_handle.offset().x) }
            }
            (ScrollSrc::List(list), Axis::Y) => {
                let view = f32::from(list.viewport_bounds().size.height);
                Geom { view, content: view + f32::from(list.max_offset_for_scrollbar().y), off: f32::from(list.scroll_px_offset_for_scrollbar().y) }
            }
            (ScrollSrc::List(_), Axis::X) => Geom { view: 0.0, content: 0.0, off: 0.0 },
        }
    }

    pub fn set(&self, axis: Axis, off: f32) {
        match (self, axis) {
            (ScrollSrc::Uniform { handle, .. }, _) => {
                let st = handle.0.borrow();
                let cur = st.base_handle.offset();
                st.base_handle.set_offset(if axis == Axis::Y { point(cur.x, px(off)) } else { point(px(off), cur.y) });
            }
            (ScrollSrc::List(list), Axis::Y) => list.set_offset_from_scrollbar(point(px(0.0), px(off))),
            (ScrollSrc::List(_), Axis::X) => {}
        }
    }
}

#[derive(Default)]
struct SbInner {
    drag: Cell<Option<(Axis, f32, f32)>>,
    y: Cell<Bounds<Pixels>>,
    x: Cell<Bounds<Pixels>>,
    shown: Cell<(bool, bool)>,
}

#[derive(Clone, Default)]
pub struct SbState(Rc<SbInner>);

impl SbState {
    pub fn dragging(&self) -> bool {
        self.0.drag.get().is_some()
    }

    pub fn release(&self) {
        self.0.drag.set(None);
    }
}

struct Layout {
    y: Option<Thumb>,
    x: Option<Thumb>,
    gy: Geom,
    gx: Geom,
    track_y: f32,
    track_x: f32,
}

fn layout(src: &ScrollSrc, fallback: (f32, f32)) -> Layout {
    let (gy, gx) = (src.geom(Axis::Y, fallback.0), src.geom(Axis::X, fallback.1));
    let min = f32::from(Editor::SB_MIN);
    let bar = f32::from(Editor::SCROLLBAR);
    let has_y = thumb(gy.view, gy.content, gy.off, gy.view, min).is_some();
    let has_x = thumb(gx.view, gx.content, gx.off, gx.view, min).is_some();
    let track_y = gy.view - if has_x { bar } else { 0.0 };
    let track_x = gx.view - if has_y { bar } else { 0.0 };
    Layout { y: thumb(gy.view, gy.content, gy.off, track_y, min), x: thumb(gx.view, gx.content, gx.off, track_x, min), gy, gx, track_y, track_x }
}

impl Layout {
    fn of(&self, axis: Axis) -> (Option<Thumb>, Geom, f32) {
        match axis {
            Axis::Y => (self.y, self.gy, self.track_y),
            Axis::X => (self.x, self.gx, self.track_x),
        }
    }
}

#[derive(Clone, Copy)]
struct Bar<'a> {
    src: &'a ScrollSrc,
    state: &'a SbState,
    top: Pixels,
    fallback: (f32, f32),
    dark: bool,
}

fn track_el(axis: Axis, t: Thumb, bar: &Bar, shorten: bool) -> AnyElement {
    let Bar { src, state, top, fallback, dark } = *bar;
    let grey: u32 = if dark { 0x797979 } else { 0x646464 };
    let (rest, hover) = (rgba((grey << 8) | 0x66), rgba((grey << 8) | 0xb3));
    let (id, thumb_id) = if axis == Axis::Y { ("ce-sb", "ce-sb-thumb") } else { ("ce-sbh", "ce-sbh-thumb") };
    let (s_thumb, st_thumb) = (src.clone(), state.clone());
    let handle = div()
        .id(thumb_id)
        .debug_selector(move || thumb_id.into())
        .absolute()
        .bg(rest)
        .hover(move |s| s.bg(hover))
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, _: &mut Window, cx: &mut App| {
            let g = s_thumb.geom(axis, if axis == Axis::Y { fallback.0 } else { fallback.1 });
            st_thumb.0.drag.set(Some((axis, axis.at(ev.position), g.off)));
            cx.stop_propagation();
        });
    let handle = if axis == Axis::Y { handle.left_0().right_0().top(px(t.top)).h(px(t.len)) } else { handle.top_0().bottom_0().left(px(t.top)).w(px(t.len)) };
    let (s_track, st_track) = (src.clone(), state.clone());
    let bounds_slot = state.clone();
    let measure = canvas(move |b, _, _| if axis == Axis::Y { bounds_slot.0.y.set(b) } else { bounds_slot.0.x.set(b) }, |_, _, _, _| {}).absolute().size_full();
    let base = div()
        .id(id)
        .debug_selector(move || id.into())
        .absolute()
        .cursor_default()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window: &mut Window, cx: &mut App| {
            let lay = layout(&s_track, fallback);
            let (at, g, _) = lay.of(axis);
            let origin = if axis == Axis::Y { st_track.0.y.get().origin } else { st_track.0.x.get().origin };
            let click = axis.at(ev.position) - axis.at(origin);
            if let Some(t) = at.filter(|t| click < t.top || click > t.top + t.len) {
                s_track.set(axis, offset_after_page(g.off, click > t.top, g.view, g.content));
                window.refresh();
            }
            cx.stop_propagation();
        });
    let base = if axis == Axis::Y {
        base.top(top).right_0().w(Editor::SCROLLBAR).bottom(if shorten { Editor::SCROLLBAR } else { px(0.0) })
    } else {
        base.left_0().bottom_0().h(Editor::SCROLLBAR).right(if shorten { Editor::SCROLLBAR } else { px(0.0) })
    };
    base.child(measure).child(handle).into_any_element()
}

pub fn bars(src: &ScrollSrc, state: &SbState, top: Pixels, fallback: (f32, f32), dark: bool) -> Vec<AnyElement> {
    let lay = layout(src, fallback);
    state.0.shown.set((lay.y.is_some(), lay.x.is_some()));
    let bar = Bar { src, state, top, fallback, dark };
    let mut out = Vec::new();
    if let Some(t) = lay.y {
        out.push(track_el(Axis::Y, t, &bar, lay.x.is_some()));
    }
    if let Some(t) = lay.x {
        out.push(track_el(Axis::X, t, &bar, lay.y.is_some()));
    }
    let (s, st) = (src.clone(), state.clone());
    out.push(
        canvas(
            {
                let (s, st) = (s.clone(), st.clone());
                move |_, window, _| {
                    let l = layout(&s, fallback);
                    if (l.y.is_some(), l.x.is_some()) != st.0.shown.get() {
                        window.refresh();
                    }
                }
            },
            move |_, _, window, _| {
                let (s_move, st_move) = (s.clone(), st.clone());
                window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, _| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    let Some((axis, start, off0)) = st_move.0.drag.get() else { return };
                    if ev.pressed_button != Some(MouseButton::Left) {
                        st_move.0.drag.set(None);
                        return;
                    }
                    let lay = layout(&s_move, fallback);
                    let (at, g, track) = lay.of(axis);
                    let len = at.map_or(0.0, |t| t.len);
                    s_move.set(axis, offset_after_drag(off0, axis.at(ev.position) - start, g.view, g.content, track, len));
                    window.refresh();
                });
                let st_up = st.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, _| st_up.0.drag.set(None));
            },
        )
        .absolute()
        .size_full()
        .into_any_element(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_thumb_while_the_content_fits() {
        assert_eq!(thumb(400.0, 380.0, 0.0, 400.0, 20.0), None);
        assert_eq!(thumb(400.0, 400.0, 0.0, 400.0, 20.0), None);
        assert!(thumb(400.0, 1200.0, 0.0, 400.0, 20.0).is_some());
    }

    #[test]
    fn the_thumb_is_proportional_has_a_floor_and_reaches_the_end() {
        let t = thumb(400.0, 1600.0, 0.0, 400.0, 20.0).unwrap();
        assert_eq!((t.top, t.len), (0.0, 100.0));
        let end = thumb(400.0, 1600.0, -1200.0, 400.0, 20.0).unwrap();
        assert!((end.top + end.len - 400.0).abs() < 0.01);
        assert_eq!(thumb(400.0, 400_000.0, 0.0, 400.0, 20.0).unwrap().len, 20.0);
    }

    #[test]
    fn dragging_the_thumb_maps_back_to_the_offset_and_clamps() {
        assert_eq!(offset_after_drag(0.0, 150.0, 400.0, 1600.0, 400.0, 100.0), -600.0);
        assert_eq!(offset_after_drag(0.0, 5000.0, 400.0, 1600.0, 400.0, 100.0), -1200.0);
        assert_eq!(offset_after_drag(-300.0, -5000.0, 400.0, 1600.0, 400.0, 100.0), 0.0);
    }

    #[test]
    fn a_track_click_pages_by_one_view() {
        assert_eq!(offset_after_page(0.0, true, 400.0, 1600.0), -400.0);
        assert_eq!(offset_after_page(-400.0, false, 400.0, 1600.0), 0.0);
        assert_eq!(offset_after_page(-1100.0, true, 400.0, 1600.0), -1200.0);
    }
}
