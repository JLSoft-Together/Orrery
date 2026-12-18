use super::code_editor::CodeEditor;
use crate::ui::theme::theme;
use crate::ui::tokens::parts::Editor;
use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Window, div, point, prelude::*, px, rgba};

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

impl CodeEditor {
    fn sb_metrics(&self) -> (f32, f32, f32) {
        let st = self.scroll.0.borrow();
        let view = f32::from(st.base_handle.bounds().size.height);
        let view = if view > 0.0 { view } else { (f32::from(self.area.get().size.height) - f32::from(Editor::PAD_TOP)).max(0.0) };
        (view, self.line_count() as f32 * f32::from(Editor::ROW), f32::from(st.base_handle.offset().y))
    }

    pub(super) fn scrollbar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (view, content, off) = self.sb_metrics();
        let t = thumb(view, content, off, view, f32::from(Editor::SB_MIN))?;
        let grey: u32 = if theme(cx).is_dark() { 0x797979 } else { 0x646464 };
        let rest = rgba((grey << 8) | 0x66);
        let hover = rgba((grey << 8) | 0xb3);
        let handle = div()
            .id("ce-sb-thumb")
            .debug_selector(|| "ce-sb-thumb".into())
            .absolute()
            .left_0()
            .right_0()
            .top(px(t.top))
            .h(px(t.len))
            .bg(rest)
            .hover(move |s| s.bg(hover))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                    let (_, _, off) = this.sb_metrics();
                    this.sb_drag = Some((f32::from(ev.position.y), off));
                    cx.stop_propagation();
                }),
            );
        Some(
            div()
                .id("ce-sb")
                .debug_selector(|| "ce-sb".into())
                .absolute()
                .top(Editor::PAD_TOP)
                .bottom_0()
                .right_0()
                .w(Editor::SCROLLBAR)
                .cursor_default()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                        let (view, content, off) = this.sb_metrics();
                        let top = f32::from(this.area.get().origin.y) + f32::from(Editor::PAD_TOP);
                        let click = f32::from(ev.position.y) - top;
                        let at = thumb(view, content, off, view, f32::from(Editor::SB_MIN));
                        if let Some(t) = at.filter(|t| click < t.top || click > t.top + t.len) {
                            let next = offset_after_page(off, click > t.top, view, content);
                            let x = this.scroll.0.borrow().base_handle.offset().x;
                            this.scroll.0.borrow().base_handle.set_offset(point(x, px(next)));
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(handle)
                .into_any_element(),
        )
    }

    pub(super) fn drag_scrollbar(&mut self, ev: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((y0, off0)) = self.sb_drag else { return false };
        if ev.pressed_button != Some(MouseButton::Left) {
            self.sb_drag = None;
            return false;
        }
        let (view, content, _) = self.sb_metrics();
        let len = thumb(view, content, off0, view, f32::from(Editor::SB_MIN)).map_or(0.0, |t| t.len);
        let next = offset_after_drag(off0, f32::from(ev.position.y) - y0, view, content, view, len);
        let x: Pixels = self.scroll.0.borrow().base_handle.offset().x;
        self.scroll.0.borrow().base_handle.set_offset(point(x, px(next)));
        cx.notify();
        true
    }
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
