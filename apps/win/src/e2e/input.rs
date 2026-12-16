use super::keys::{char_stroke, parse_combo};
use e2e_proto::ErrorBody;
use gpui::{App, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, ScrollDelta, ScrollEvent, TouchPhase, Window, point, px};

pub fn mods_of(names: &[String]) -> Result<Modifiers, ErrorBody> {
    let mut m = Modifiers::default();
    for n in names {
        match n.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => m.control = true,
            "alt" | "option" => m.alt = true,
            "shift" => m.shift = true,
            "cmd" | "meta" | "win" | "super" => m.platform = true,
            other => return Err(ErrorBody::bad_args(format!("bad modifier {other}"))),
        }
    }
    Ok(m)
}

pub fn button_of(name: Option<&str>) -> Result<MouseButton, ErrorBody> {
    match name.unwrap_or("left") {
        "left" => Ok(MouseButton::Left),
        "right" => Ok(MouseButton::Right),
        "middle" => Ok(MouseButton::Middle),
        other => Err(ErrorBody::bad_args(format!("bad button {other}"))),
    }
}

pub fn click(window: &mut Window, cx: &mut App, at: (f64, f64), button: MouseButton, count: u32, modifiers: Modifiers) {
    let position = point(px(at.0 as f32), px(at.1 as f32));
    let _ = window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers }), cx);
    for n in 1..=count.max(1) as usize {
        let _ = window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position, modifiers, click_count: n, first_mouse: false }), cx);
        let _ = window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers, click_count: n }), cx);
    }
}

pub fn type_text(window: &mut Window, cx: &mut App, text: &str) {
    for c in text.chars() {
        window.dispatch_keystroke(char_stroke(c), cx);
    }
}

pub fn key(window: &mut Window, cx: &mut App, combo: &str) -> Result<(), ErrorBody> {
    let ks = parse_combo(combo)?;
    window.dispatch_keystroke(ks, cx);
    Ok(())
}

pub fn scroll(window: &mut Window, cx: &mut App, at: (f64, f64), dx: f64, dy: f64) {
    let position = point(px(at.0 as f32), px(at.1 as f32));
    let _ = window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers: Modifiers::default() }), cx);
    let delta = ScrollDelta::Pixels(point(px(-dx as f32), px(-dy as f32)));
    let ev = ScrollEvent { position, delta, modifiers: Modifiers::default(), touch_phase: TouchPhase::Moved, source: Default::default() };
    let _ = window.dispatch_event(PlatformInput::Scroll(ev), cx);
}

pub const EDGE_PIXELS: f64 = 200_000.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_and_buttons_parse() {
        let m = mods_of(&["Ctrl".into(), "shift".into()]).unwrap();
        assert!(m.control && m.shift && !m.alt);
        assert!(mods_of(&["hyper".into()]).is_err());
        assert_eq!(button_of(None).unwrap(), MouseButton::Left);
        assert_eq!(button_of(Some("right")).unwrap(), MouseButton::Right);
        assert!(button_of(Some("x")).is_err());
    }
}
