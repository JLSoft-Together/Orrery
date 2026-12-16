use super::controls::kbd;
use super::e2e::{e2e_id, e2e_part};
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use core_vm::shortcuts::{ReservedReason, reserved_reason};
use gpui::{App, FocusHandle, KeyDownEvent, SharedString, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct KeyInput<'a> {
    pub key: &'a str,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub platform: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaptureState {
    Idle,
    Recording,
    Captured(Vec<String>),
    Conflict { keys: Vec<String>, with: String },
    Blocked { keys: Vec<String>, reason: ReservedReason },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureStatus {
    Idle,
    Recording,
    Captured,
    Conflict,
    Blocked(ReservedReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaptureOutcome {
    Ignored,
    Cancelled,
    Captured(Vec<String>),
    Conflict(Vec<String>, String),
    Blocked(Vec<String>, ReservedReason),
}

#[derive(Clone, Debug)]
pub struct CaptureModel {
    pub mac: bool,
    pub state: CaptureState,
}

pub fn token_of(key: &str) -> Option<String> {
    let k = key.to_lowercase();
    let named = match k.as_str() {
        "left" => "←",
        "right" => "→",
        "up" => "↑",
        "down" => "↓",
        "pageup" => "PgUp",
        "pagedown" => "PgDn",
        "enter" => "Enter",
        "tab" => "Tab",
        "space" | " " => "Space",
        "home" => "Home",
        "end" => "End",
        "delete" => "Delete",
        "backspace" => "Backspace",
        "escape" => "Esc",
        _ => "",
    };
    if !named.is_empty() {
        return Some(named.to_owned());
    }
    let mut it = k.chars();
    let c = it.next()?;
    if it.next().is_none() {
        return match c {
            'a'..='z' => Some(c.to_ascii_uppercase().to_string()),
            '0'..='9' | '`' | '-' | '=' | '.' | ',' | '/' | ';' | '\'' | '[' | ']' | '\\' => Some(c.to_string()),
            _ => None,
        };
    }
    let f = k.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()).filter(|n| (1..=12).contains(n))?;
    Some(format!("F{f}"))
}

pub fn keys_of(input: &KeyInput, mac: bool) -> Option<Vec<String>> {
    let key = token_of(input.key)?;
    let mut out = Vec::new();
    let md = if mac { input.platform } else { false };
    if md {
        out.push("Mod".to_owned());
    }
    if input.ctrl {
        out.push("Ctrl".to_owned());
    }
    if input.alt {
        out.push("Alt".to_owned());
    }
    if input.shift {
        out.push("Shift".to_owned());
    }
    out.push(key);
    Some(out)
}

impl CaptureModel {
    pub fn new(mac: bool) -> CaptureModel {
        CaptureModel { mac, state: CaptureState::Idle }
    }

    pub fn start(&mut self) {
        self.state = CaptureState::Recording;
    }

    pub fn cancel(&mut self) {
        self.state = CaptureState::Idle;
    }

    pub fn recording(&self) -> bool {
        self.state == CaptureState::Recording
    }

    pub fn status(&self) -> CaptureStatus {
        match &self.state {
            CaptureState::Idle => CaptureStatus::Idle,
            CaptureState::Recording => CaptureStatus::Recording,
            CaptureState::Captured(_) => CaptureStatus::Captured,
            CaptureState::Conflict { .. } => CaptureStatus::Conflict,
            CaptureState::Blocked { reason, .. } => CaptureStatus::Blocked(*reason),
        }
    }

    pub fn keys(&self) -> &[String] {
        match &self.state {
            CaptureState::Captured(k) | CaptureState::Conflict { keys: k, .. } | CaptureState::Blocked { keys: k, .. } => k,
            _ => &[],
        }
    }

    pub fn feed(&mut self, input: &KeyInput, conflict: &dyn Fn(&[String]) -> Option<String>) -> CaptureOutcome {
        if !self.recording() {
            return CaptureOutcome::Ignored;
        }
        let bare = !input.ctrl && !input.alt && !input.shift && !input.platform;
        if bare && input.key == "escape" {
            self.state = CaptureState::Idle;
            return CaptureOutcome::Cancelled;
        }
        let Some(keys) = keys_of(input, self.mac) else { return CaptureOutcome::Ignored };
        if let Some(reason) = reserved_reason(&keys, self.mac) {
            self.state = CaptureState::Blocked { keys: keys.clone(), reason };
            return CaptureOutcome::Blocked(keys, reason);
        }
        if let Some(with) = conflict(&keys) {
            self.state = CaptureState::Conflict { keys: keys.clone(), with: with.clone() };
            return CaptureOutcome::Conflict(keys, with);
        }
        self.state = CaptureState::Captured(keys.clone());
        CaptureOutcome::Captured(keys)
    }
}

type Input = Rc<dyn Fn(&KeyInput, &mut Window, &mut App)>;
type Act = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct KeyCapture {
    name: SharedString,
    model: CaptureModel,
    idle: SharedString,
    recording: SharedString,
    message: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_input: Option<Input>,
    on_start: Option<Act>,
}

impl KeyCapture {
    pub fn new(name: impl Into<SharedString>, model: CaptureModel, idle: impl Into<SharedString>, recording: impl Into<SharedString>) -> KeyCapture {
        KeyCapture { name: name.into(), model, idle: idle.into(), recording: recording.into(), message: None, focus: None, on_input: None, on_start: None }
    }

    pub fn message(mut self, m: impl Into<SharedString>) -> KeyCapture {
        self.message = Some(m.into());
        self
    }

    pub fn focus(mut self, h: FocusHandle) -> KeyCapture {
        self.focus = Some(h);
        self
    }

    pub fn on_input(mut self, f: impl Fn(&KeyInput, &mut Window, &mut App) + 'static) -> KeyCapture {
        self.on_input = Some(Rc::new(f));
        self
    }

    pub fn on_start(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> KeyCapture {
        self.on_start = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for KeyCapture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let bad = matches!(self.model.state, CaptureState::Conflict { .. } | CaptureState::Blocked { .. });
        let mut field = div()
            .id(e2e_id("keycapture", &self.name))
            .h(Size::CONTROL)
            .min_w(Size::KEYS_W)
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::XL)
            .rounded(shape::radius(Corner::Control, cx))
            .border_1()
            .border_color(if bad { th.error } else if focused || self.model.recording() { th.focus } else { th.line_strong })
            .bg(th.surface)
            .text_size(Type::SM)
            .cursor_pointer();
        if let Some(f) = &self.focus {
            field = field.track_focus(f);
        }
        field = if self.model.recording() {
            field.text_color(th.accent).child(self.recording.clone())
        } else if self.model.keys().is_empty() {
            field.text_color(th.ink_faint).child(self.idle.clone())
        } else {
            self.model.keys().iter().fold(field, |f, k| f.child(kbd(k.clone(), cx)))
        };
        if let Some(h) = self.on_start.clone() {
            field = field.on_click(move |_, window, cx| h(window, cx));
        }
        if let (true, Some(h)) = (self.model.recording(), self.on_input.clone()) {
            field = field.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let (m, k) = (ev.keystroke.modifiers, ev.keystroke.key.as_str());
                cx.stop_propagation();
                h(&KeyInput { key: k, ctrl: m.control, alt: m.alt, shift: m.shift, platform: m.platform }, window, cx);
            });
        }
        let mut root = div().flex().flex_col().gap(Space::XS).child(field);
        if let Some(msg) = self.message {
            root = root.child(div().id(e2e_part("keycapture", &self.name, "status")).text_size(Type::XS).text_color(if bad { th.error } else { th.ink_muted }).child(msg));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &[String]) -> Option<String> {
        None
    }

    fn ctrl(key: &str) -> KeyInput<'_> {
        KeyInput { key, ctrl: true, ..KeyInput::default() }
    }

    #[test]
    fn idle_ignores_keys_and_escape_cancels_recording() {
        let mut m = CaptureModel::new(false);
        assert_eq!(m.feed(&ctrl("k"), &none), CaptureOutcome::Ignored);
        m.start();
        assert_eq!(m.status(), CaptureStatus::Recording);
        assert_eq!(m.feed(&KeyInput { key: "escape", ..KeyInput::default() }, &none), CaptureOutcome::Cancelled);
        assert_eq!(m.status(), CaptureStatus::Idle);
    }

    #[test]
    fn ctrl_chord_is_captured_in_modifier_order() {
        let mut m = CaptureModel::new(false);
        m.start();
        let i = KeyInput { key: "k", ctrl: true, shift: true, alt: true, platform: false };
        assert_eq!(m.feed(&i, &none), CaptureOutcome::Captured(vec!["Ctrl".into(), "Alt".into(), "Shift".into(), "K".into()]));
        assert_eq!(m.keys().len(), 4);
        assert_eq!(m.status(), CaptureStatus::Captured);
    }

    #[test]
    fn mac_platform_key_becomes_mod() {
        let mut m = CaptureModel::new(true);
        m.start();
        let i = KeyInput { key: "p", platform: true, shift: true, ..KeyInput::default() };
        assert_eq!(m.feed(&i, &none), CaptureOutcome::Captured(vec!["Mod".into(), "Shift".into(), "P".into()]));
    }

    #[test]
    fn bare_letters_and_system_chords_are_blocked_with_reason() {
        let mut m = CaptureModel::new(false);
        m.start();
        let r = m.feed(&KeyInput { key: "a", ..KeyInput::default() }, &none);
        assert_eq!(r, CaptureOutcome::Blocked(vec!["A".into()], ReservedReason::NoModifier));
        assert!(m.recording() || matches!(m.state, CaptureState::Blocked { .. }));
        m.start();
        let r = m.feed(&ctrl("c"), &none);
        assert!(matches!(r, CaptureOutcome::Blocked(_, ReservedReason::Terminal)));
        m.start();
        let r = m.feed(&KeyInput { key: "tab", alt: true, ..KeyInput::default() }, &none);
        assert!(matches!(r, CaptureOutcome::Blocked(_, ReservedReason::System)));
    }

    #[test]
    fn conflict_reports_other_binding() {
        let mut m = CaptureModel::new(false);
        m.start();
        let clash = |k: &[String]| (k.last().map(String::as_str) == Some("T")).then(|| "wsNew".to_owned());
        let r = m.feed(&KeyInput { key: "t", ctrl: true, alt: true, ..KeyInput::default() }, &clash);
        assert!(matches!(r, CaptureOutcome::Conflict(_, ref w) if w == "wsNew"));
        assert_eq!(m.status(), CaptureStatus::Conflict);
    }

    #[test]
    fn tokens_cover_named_function_and_punctuation() {
        assert_eq!(token_of("pageup").as_deref(), Some("PgUp"));
        assert_eq!(token_of("f5").as_deref(), Some("F5"));
        assert_eq!(token_of("left").as_deref(), Some("←"));
        assert_eq!(token_of("/").as_deref(), Some("/"));
        assert_eq!(token_of("f13"), None);
        assert_eq!(token_of("shift"), None);
        assert_eq!(token_of("é"), None);
    }
}
