use super::e2e::{e2e_id, e2e_part};
use super::text::{Tone, icon, truncate};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::status::Status;
use gpui::{App, SharedString, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Done,
    Current,
    Todo,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepItem {
    pub id: SharedString,
    pub label: SharedString,
}

impl StepItem {
    pub fn new(id: &str, label: &str) -> StepItem {
        StepItem { id: id.to_owned().into(), label: label.to_owned().into() }
    }
}

#[derive(Clone, Debug)]
pub struct StepperModel {
    pub steps: Vec<StepItem>,
    pub current: usize,
    pub reached: usize,
    failed: Option<usize>,
}

impl StepperModel {
    pub fn new(steps: Vec<StepItem>) -> StepperModel {
        StepperModel { steps, current: 0, reached: 0, failed: None }
    }

    pub fn state(&self, i: usize) -> StepState {
        if self.failed == Some(i) {
            StepState::Error
        } else if i == self.current {
            StepState::Current
        } else if i < self.reached.max(self.current) {
            StepState::Done
        } else {
            StepState::Todo
        }
    }

    pub fn can_go(&self, i: usize) -> bool {
        i < self.steps.len() && i <= self.reached
    }

    pub fn go(&mut self, i: usize) -> bool {
        if !self.can_go(i) || i == self.current {
            return false;
        }
        self.current = i;
        self.failed = None;
        true
    }

    pub fn advance(&mut self) -> bool {
        if self.current + 1 >= self.steps.len() {
            return false;
        }
        self.failed = None;
        self.current += 1;
        self.reached = self.reached.max(self.current);
        true
    }

    pub fn back(&mut self) -> bool {
        match self.current.checked_sub(1) {
            Some(p) => {
                self.current = p;
                self.failed = None;
                true
            }
            None => false,
        }
    }

    pub fn fail(&mut self) {
        self.failed = Some(self.current);
    }

    pub fn is_last(&self) -> bool {
        self.current + 1 == self.steps.len()
    }

    pub fn position(&self) -> (usize, usize) {
        (self.current + 1, self.steps.len())
    }
}

type Go = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Stepper {
    name: SharedString,
    model: StepperModel,
    on_go: Option<Go>,
}

impl Stepper {
    pub fn new(name: impl Into<SharedString>, model: StepperModel) -> Stepper {
        Stepper { name: name.into(), model, on_go: None }
    }

    pub fn on_go(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stepper {
        self.on_go = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Stepper {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let mut root = div().id(e2e_id("stepper", &self.name)).flex().items_center().gap(Space::MD).w_full().min_w_0();
        for (i, s) in self.model.steps.iter().enumerate() {
            let st = self.model.state(i);
            let (glyph, tone, ink) = match st {
                StepState::Done => (Some(Icon::Check), Tone::Status(Status::Done), th.ink_muted),
                StepState::Current => (None, Tone::Accent, th.ink),
                StepState::Todo => (None, Tone::Tertiary, th.ink_faint),
                StepState::Error => (Some(Icon::Error), Tone::Status(Status::Error), th.ink),
            };
            let badge = div().size(Size::STEP / 1.5).flex_none().flex().items_center().justify_center().rounded_full().border_1().border_color(if st == StepState::Current { th.accent } else { th.line_strong });
            let badge = match glyph {
                Some(g) => badge.child(icon(g, tone, cx)),
                None => badge.text_size(Type::XS).text_color(ink).child(SharedString::from((i + 1).to_string())),
            };
            let mut item = div().id(e2e_part("stepper", &self.name, &s.id)).flex().items_center().gap(Space::SM).min_w_0().text_size(Type::SM).text_color(ink).child(badge).child(truncate(s.label.clone()));
            if let (true, Some(h)) = (self.model.can_go(i), self.on_go.clone()) {
                item = item.cursor_pointer().on_click(move |_, window, cx| h(i, window, cx));
            }
            root = root.child(item);
            if i + 1 < self.model.steps.len() {
                root = root.child(div().h(Size::HAIRLINE).flex_1().min_w(Space::XL).bg(th.line));
            }
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> StepperModel {
        StepperModel::new(vec![StepItem::new("a", "A"), StepItem::new("b", "B"), StepItem::new("c", "C")])
    }

    #[test]
    fn forward_only_through_reached_steps() {
        let mut m = model();
        assert!(!m.can_go(1));
        assert!(m.advance());
        assert!(m.advance());
        assert!(!m.advance());
        assert!(m.is_last());
        assert_eq!(m.position(), (3, 3));
        assert!(m.go(0));
        assert!(m.can_go(2));
        assert_eq!(m.state(1), StepState::Done);
        assert_eq!(m.state(0), StepState::Current);
        assert_eq!(m.state(2), StepState::Todo);
    }

    #[test]
    fn fail_marks_current_until_moving() {
        let mut m = model();
        m.advance();
        m.fail();
        assert_eq!(m.state(1), StepState::Error);
        assert!(m.back());
        assert_eq!(m.state(1), StepState::Todo);
        assert!(m.can_go(1));
        assert!(!model().back());
        assert_eq!(model().state(2), StepState::Todo);
    }

    #[test]
    fn go_rejects_unreached_and_same() {
        let mut m = model();
        assert!(!m.go(2));
        assert!(!m.go(0));
        assert!(!m.go(9));
    }
}
