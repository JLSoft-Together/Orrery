use super::button::Button;
use super::controls::ButtonKind;
use super::e2e::{e2e_id, e2e_part, mark};
use super::surface::{Elevation, native_look, panel};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::chrome::layer_shadow;
use crate::ui::shape::{self, Corner};
use crate::ui::theme::{mix, theme};
use crate::ui::tokens::parts::Toast as Spec;
use crate::ui::tokens::{Space, Type};
use crate::ui::motion;
use core_vm::motion::{Ease, Token};
use gpui::{AnimationExt, App, Div, ElementId, IntoElement, RenderOnce, SharedString, Stateful, Window, div, prelude::*};
use std::rc::Rc;
use ui_base::theme::extra::Layer;

pub const MAX_VISIBLE: usize = 3;
pub const ENTER_MS: u64 = 160;
pub const EXIT_MS: u64 = 140;
pub const DEFAULT_TTL_MS: u64 = 5000;
const EXIT_OPACITY: f32 = 0.4;
const CLOSE_HOVER: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

impl ToastKind {
    pub fn glyph(self) -> Icon {
        match self {
            ToastKind::Info => Icon::Info,
            ToastKind::Success => Icon::Done,
            ToastKind::Warning => Icon::Waiting,
            ToastKind::Error => Icon::Error,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastPhase {
    Entering,
    Shown,
    Exiting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastSpec {
    pub id: String,
    pub kind: ToastKind,
    pub title: SharedString,
    pub body: Option<SharedString>,
    pub action: Option<(String, SharedString)>,
    pub ttl_ms: u64,
}

impl ToastSpec {
    pub fn new(id: &str, kind: ToastKind, title: impl Into<SharedString>) -> ToastSpec {
        ToastSpec { id: id.to_owned(), kind, title: title.into(), body: None, action: None, ttl_ms: DEFAULT_TTL_MS }
    }

    pub fn action(mut self, id: &str, label: impl Into<SharedString>) -> ToastSpec {
        self.action = Some((id.to_owned(), label.into()));
        self
    }
}

#[derive(Clone, Debug)]
pub struct ToastItem {
    pub spec: ToastSpec,
    pub phase: ToastPhase,
    pub since: u64,
    pub held: bool,
    announced: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ToastQueue {
    items: Vec<ToastItem>,
}

impl ToastQueue {
    pub fn push(&mut self, spec: ToastSpec, now: u64) {
        self.items.retain(|i| i.spec.id != spec.id);
        let live: Vec<usize> = self.items.iter().enumerate().filter(|(_, i)| i.phase != ToastPhase::Exiting).map(|(k, _)| k).collect();
        if live.len() >= MAX_VISIBLE {
            for &k in &live[..=live.len() - MAX_VISIBLE] {
                self.items[k].phase = ToastPhase::Exiting;
                self.items[k].since = now;
            }
        }
        self.items.push(ToastItem { spec, phase: ToastPhase::Entering, since: now, held: false, announced: false });
    }

    pub fn tick(&mut self, now: u64) {
        for i in &mut self.items {
            let age = now.saturating_sub(i.since);
            match i.phase {
                ToastPhase::Entering if age >= ENTER_MS => {
                    i.phase = ToastPhase::Shown;
                    i.since = now;
                }
                ToastPhase::Shown if !i.held && i.spec.ttl_ms > 0 && age >= i.spec.ttl_ms => {
                    i.phase = ToastPhase::Exiting;
                    i.since = now;
                }
                _ => {}
            }
        }
        self.items.retain(|i| !(i.phase == ToastPhase::Exiting && now.saturating_sub(i.since) >= EXIT_MS));
    }

    pub fn hold(&mut self, id: &str, on: bool, now: u64) {
        if let Some(i) = self.items.iter_mut().find(|i| i.spec.id == id) {
            if i.held && !on && i.phase == ToastPhase::Shown {
                i.since = now;
            }
            i.held = on;
        }
    }

    pub fn dismiss(&mut self, id: &str, now: u64) -> bool {
        match self.items.iter_mut().find(|i| i.spec.id == id && i.phase != ToastPhase::Exiting) {
            Some(i) => {
                i.phase = ToastPhase::Exiting;
                i.since = now;
                true
            }
            None => false,
        }
    }

    pub fn act(&mut self, id: &str, now: u64) -> Option<String> {
        let action = self.items.iter().find(|i| i.spec.id == id && i.phase != ToastPhase::Exiting)?.spec.action.as_ref()?.0.clone();
        self.dismiss(id, now);
        Some(action)
    }

    pub fn announce(&mut self) -> Option<String> {
        let i = self.items.iter_mut().rev().find(|i| !i.announced)?;
        i.announced = true;
        Some(match &i.spec.body {
            Some(b) => format!("{}. {b}", i.spec.title),
            None => i.spec.title.to_string(),
        })
    }

    pub fn items(&self) -> &[ToastItem] {
        &self.items
    }

    pub fn visible(&self) -> usize {
        self.items.iter().filter(|i| i.phase != ToastPhase::Exiting).count()
    }
}

type Handler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ToastHost {
    items: Vec<ToastItem>,
    on_action: Option<Handler>,
    on_dismiss: Option<Handler>,
}

impl ToastHost {
    pub fn new(queue: &ToastQueue) -> ToastHost {
        ToastHost { items: queue.items.clone(), on_action: None, on_dismiss: None }
    }

    pub fn on_action(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> ToastHost {
        self.on_action = Some(Rc::new(f));
        self
    }

    pub fn on_dismiss(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> ToastHost {
        self.on_dismiss = Some(Rc::new(f));
        self
    }
}

pub fn toast_frame(cx: &App) -> Div {
    let th = theme(cx);
    let base = if native_look(th) { div().border_1().border_color(th.extra.notice_line).shadow(layer_shadow(th, Layer::Toast)) } else { panel(Elevation::Floating, cx) };
    base.relative()
        .w_full()
        .bg(th.extra.notice_bg)
        .rounded(shape::radius(Corner::Toast, cx))
        .flex()
        .items_start()
        .gap(Space::LG)
        .px(Spec::PAD_X)
        .py(Spec::PAD_Y)
        .text_size(Type::BASE)
        .line_height(Type::BASE_LINE)
        .text_color(th.ink)
}

pub fn toast_close(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = mix(th.extra.notice_bg, th.ink, CLOSE_HOVER);
    div()
        .id(id)
        .absolute()
        .top(-Space::LG)
        .left(-Space::LG)
        .size(Spec::CLOSE)
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(if native_look(th) { th.extra.notice_line } else { th.line_strong })
        .bg(th.extra.notice_bg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(icon(Icon::Close, Tone::Secondary, cx).size(Space::XL))
}

impl RenderOnce for ToastHost {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let prefs = motion::prefs(cx);
        let mut host = div().id("kit.toast.host").absolute().bottom_0().right_0().p(Spec::GAP).flex().flex_col().gap(Spec::GAP).w(Spec::W + Spec::GAP * 2.0).max_w_full();
        for it in self.items {
            let ToastItem { spec, phase, .. } = it;
            let tone = match spec.kind {
                ToastKind::Info => Tone::Secondary,
                ToastKind::Success => Tone::Status(crate::vm::status::Status::Done),
                ToastKind::Warning => Tone::Status(crate::vm::status::Status::Waiting),
                ToastKind::Error => Tone::Status(crate::vm::status::Status::Error),
            };
            let id = e2e_id("toast", &spec.id);
            let mut card = toast_frame(cx)
                .id(id.clone())
                .debug_selector(|| id.to_string())
                .children(mark(id, "text").label(spec.id.clone()))
                .when(phase == ToastPhase::Exiting, |d| d.opacity(EXIT_OPACITY))
                .child(icon(spec.kind.glyph(), tone, cx).size(Spec::ICON).mt(Space::XXS));
            let mut text = div().flex_1().min_w_0().flex().flex_col().gap(Space::SM).child(div().font_weight(gpui::FontWeight::MEDIUM).child(spec.title.clone()));
            if let Some(b) = &spec.body {
                text = text.child(div().text_color(th.ink_muted).child(b.clone()));
            }
            if let (Some((_, label)), Some(h)) = (&spec.action, self.on_action.clone()) {
                let tid = spec.id.clone();
                let act = Button::new(format!("toast.{}.action", spec.id), label.clone()).kind(ButtonKind::Primary).on_click(move |window, cx| h(&tid, window, cx));
                text = text.child(div().flex().pt(Space::XS).child(act));
            }
            card = card.child(text);
            if let Some(h) = self.on_dismiss.clone() {
                let tid = spec.id.clone();
                let id = e2e_part("toast", &spec.id, "close");
                card = card.child(toast_close(id.clone(), cx).debug_selector(|| id.to_string()).on_click(move |_, window, cx| h(&tid, window, cx)));
            }
            let fade = match phase {
                ToastPhase::Entering => motion::animation_for(&prefs, Token::Fast, Ease::Enter).map(|a| (a, 0.0, 1.0)),
                ToastPhase::Exiting => motion::animation_for(&prefs, Token::Fast, Ease::Exit).map(|a| (a, 1.0, EXIT_OPACITY)),
                ToastPhase::Shown => None,
            };
            host = host.child(match fade {
                Some((a, from, to)) => card.with_animation(e2e_part("toast", &spec.id, if phase == ToastPhase::Entering { "enter" } else { "exit" }), a, move |d, t| d.opacity(from + (to - from) * t)).into_any_element(),
                None => card.into_any_element(),
            });
        }
        host
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(id: &str) -> ToastSpec {
        ToastSpec::new(id, ToastKind::Info, id)
    }

    #[test]
    fn max_three_visible_oldest_leaves_first() {
        let mut q = ToastQueue::default();
        for (n, id) in ["a", "b", "c", "d"].iter().enumerate() {
            q.push(spec(id), n as u64);
        }
        assert_eq!(q.visible(), 3);
        assert_eq!(q.items()[0].phase, ToastPhase::Exiting);
        q.tick(1000);
        assert!(q.items().iter().all(|i| i.spec.id != "a"));
    }

    #[test]
    fn lifecycle_enter_shown_exit_removed() {
        let mut q = ToastQueue::default();
        let mut s = spec("a");
        s.ttl_ms = 1000;
        q.push(s, 0);
        q.tick(ENTER_MS);
        assert_eq!(q.items()[0].phase, ToastPhase::Shown);
        q.tick(ENTER_MS + 999);
        assert_eq!(q.items()[0].phase, ToastPhase::Shown);
        q.tick(ENTER_MS + 1000);
        assert_eq!(q.items()[0].phase, ToastPhase::Exiting);
        q.tick(ENTER_MS + 1000 + EXIT_MS);
        assert!(q.items().is_empty());
    }

    #[test]
    fn hold_pauses_expiry_and_release_restarts() {
        let mut q = ToastQueue::default();
        let mut s = spec("a");
        s.ttl_ms = 1000;
        q.push(s, 0);
        q.tick(ENTER_MS);
        q.hold("a", true, ENTER_MS);
        q.tick(9000);
        assert_eq!(q.items()[0].phase, ToastPhase::Shown);
        q.hold("a", false, 9000);
        q.tick(9500);
        assert_eq!(q.items()[0].phase, ToastPhase::Shown);
        q.tick(10_000);
        assert_eq!(q.items()[0].phase, ToastPhase::Exiting);
    }

    #[test]
    fn act_returns_action_and_dismisses() {
        let mut q = ToastQueue::default();
        q.push(spec("a").action("undo", "Hoàn tác"), 0);
        q.push(spec("b"), 0);
        assert_eq!(q.act("b", 1), None);
        assert_eq!(q.act("a", 1), Some("undo".into()));
        assert_eq!(q.act("a", 2), None);
        assert!(!q.dismiss("a", 3));
    }

    #[test]
    fn announce_is_polite_once_per_toast() {
        let mut q = ToastQueue::default();
        let mut s = spec("a");
        s.body = Some("xong".into());
        q.push(s, 0);
        assert_eq!(q.announce().as_deref(), Some("a. xong"));
        assert_eq!(q.announce(), None);
        q.push(spec("b"), 1);
        assert_eq!(q.announce().as_deref(), Some("b"));
    }

    #[test]
    fn same_id_replaces() {
        let mut q = ToastQueue::default();
        q.push(spec("a"), 0);
        q.push(spec("a"), 5);
        assert_eq!(q.items().len(), 1);
        assert_eq!(q.items()[0].since, 5);
    }
}
