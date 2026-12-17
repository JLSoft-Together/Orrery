use super::button::Button;
use super::controls::ButtonKind;
use super::e2e::{e2e_id, e2e_part};
use super::spinner::arc;
use super::surface::{empty_frame, empty_note, empty_ring, shimmer};
use super::text::heading;
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use crate::ui::tokens::parts::Chat;
use gpui::{App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyKind {
    Empty,
    Loading,
    Error,
}

impl EmptyKind {
    pub fn name(self) -> &'static str {
        match self {
            EmptyKind::Empty => "empty",
            EmptyKind::Loading => "loading",
            EmptyKind::Error => "error",
        }
    }

    pub fn glyph(self) -> Icon {
        match self {
            EmptyKind::Empty => Icon::Inbox,
            EmptyKind::Loading => Icon::Refresh,
            EmptyKind::Error => Icon::Error,
        }
    }

    pub fn shows_shimmer(self, motion_full: bool) -> bool {
        self == EmptyKind::Loading && motion_full
    }

    pub fn shows_retry(self, has_handler: bool) -> bool {
        self == EmptyKind::Error && has_handler
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Empty {
    name: SharedString,
    kind: EmptyKind,
    title: SharedString,
    body: Option<SharedString>,
    motion_full: bool,
    retry: Option<(SharedString, Handler)>,
}

impl Empty {
    pub fn new(name: impl Into<SharedString>, kind: EmptyKind, title: impl Into<SharedString>) -> Empty {
        Empty { name: name.into(), kind, title: title.into(), body: None, motion_full: false, retry: None }
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Empty {
        self.body = Some(body.into());
        self
    }

    pub fn motion_full(mut self, on: bool) -> Empty {
        self.motion_full = on;
        self
    }

    pub fn retry(mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Empty {
        self.retry = Some((label.into(), Rc::new(f)));
        self
    }
}

impl RenderOnce for Empty {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut d = empty_frame().id(e2e_id("empty", &self.name));
        if self.kind.shows_shimmer(self.motion_full) {
            d = d.child(div().w_full().max_w(Size::EMPTY_MAX).child(shimmer(4, cx)));
        } else if self.kind == EmptyKind::Loading {
            d = d.child(arc(&self.name, theme(cx).ink_muted, Chat::THINK_SPINNER, cx));
        } else {
            let ring = e2e_part("empty", &self.name, "ring");
            d = d.child(empty_ring(self.kind.glyph(), self.kind == EmptyKind::Error, cx).debug_selector(|| ring.to_string()));
        }
        d = d.child(heading(self.title, cx).text_center()).children(self.body.map(|b| empty_note(b, cx)));
        if let (true, Some((label, h))) = (self.kind.shows_retry(self.retry.is_some()), self.retry) {
            d = d.child(Button::new(format!("empty.{}.retry", self.name), label).kind(ButtonKind::Secondary).on_click(move |window, cx| h(window, cx)));
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shimmer_only_when_loading_and_motion_full() {
        assert!(EmptyKind::Loading.shows_shimmer(true));
        assert!(!EmptyKind::Loading.shows_shimmer(false));
        assert!(!EmptyKind::Empty.shows_shimmer(true));
        assert!(!EmptyKind::Error.shows_shimmer(true));
    }

    #[test]
    fn retry_only_for_error_with_handler() {
        assert!(EmptyKind::Error.shows_retry(true));
        assert!(!EmptyKind::Error.shows_retry(false));
        assert!(!EmptyKind::Empty.shows_retry(true));
    }

    #[test]
    fn kinds_have_names_and_icons() {
        let n = [EmptyKind::Empty, EmptyKind::Loading, EmptyKind::Error];
        assert_eq!(n.map(|k| k.name()), ["empty", "loading", "error"]);
        assert!(n[0].glyph() != n[2].glyph());
    }
}
