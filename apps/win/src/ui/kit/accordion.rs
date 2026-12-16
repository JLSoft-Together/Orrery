use super::e2e::{e2e_id, e2e_part};
use super::text::{Tone, icon, truncate};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{AnyElement, App, FocusHandle, KeyDownEvent, SharedString, Window, div, prelude::*};
use std::collections::BTreeSet;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionModel {
    pub count: usize,
    pub open: BTreeSet<usize>,
    pub single: bool,
    pub focus: usize,
}

impl AccordionModel {
    pub fn new(count: usize, single: bool) -> AccordionModel {
        AccordionModel { count, open: BTreeSet::new(), single, focus: 0 }
    }

    pub fn is_open(&self, i: usize) -> bool {
        self.open.contains(&i)
    }

    pub fn toggle(&mut self, i: usize) -> bool {
        if i >= self.count {
            return false;
        }
        self.focus = i;
        if self.open.remove(&i) {
            return true;
        }
        if self.single {
            self.open.clear();
        }
        self.open.insert(i);
        true
    }

    pub fn key(&mut self, key: &str) -> bool {
        if self.count == 0 {
            return false;
        }
        let last = self.count - 1;
        let next = match key {
            "down" => (self.focus + 1).min(last),
            "up" => self.focus.saturating_sub(1),
            "home" => 0,
            "end" => last,
            "enter" | "space" => return self.toggle(self.focus),
            _ => return false,
        };
        let moved = next != self.focus;
        self.focus = next;
        moved
    }
}

pub struct AccordionSection {
    pub title: SharedString,
    pub body: AnyElement,
}

type Toggle = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Accordion {
    name: SharedString,
    model: AccordionModel,
    sections: Vec<AccordionSection>,
    focus: Option<FocusHandle>,
    on_toggle: Option<Toggle>,
    on_move: Option<Toggle>,
}

impl Accordion {
    pub fn new(name: impl Into<SharedString>, model: AccordionModel, sections: Vec<AccordionSection>) -> Accordion {
        Accordion { name: name.into(), model, sections, focus: None, on_toggle: None, on_move: None }
    }

    pub fn focus(mut self, h: FocusHandle) -> Accordion {
        self.focus = Some(h);
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Accordion {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    pub fn on_move(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Accordion {
        self.on_move = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let mut root = div().id(e2e_id("accordion", &self.name)).flex().flex_col().w_full().rounded(shape::radius(Corner::Card, cx)).border_1().border_color(th.line).overflow_hidden();
        if let Some(f) = &self.focus {
            root = root.track_focus(f);
        }
        let model = self.model.clone();
        let (on_toggle, on_move) = (self.on_toggle.clone(), self.on_move.clone());
        if on_toggle.is_some() || on_move.is_some() {
            root = root.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let mut m = model.clone();
                let key = ev.keystroke.key.as_str();
                let toggling = matches!(key, "enter" | "space");
                if m.key(key) {
                    cx.stop_propagation();
                    match (toggling, &on_toggle, &on_move) {
                        (true, Some(h), _) => h(m.focus, window, cx),
                        (false, _, Some(h)) => h(m.focus, window, cx),
                        _ => {}
                    }
                }
            });
        }
        let count = self.sections.len();
        for (i, s) in self.sections.into_iter().enumerate() {
            let open = self.model.is_open(i);
            let mut head = div()
                .id(e2e_part("accordion", &self.name, &format!("{i}.head")))
                .h(Size::ROW)
                .flex()
                .items_center()
                .gap(Space::MD)
                .px(Space::XL)
                .text_size(Type::BASE)
                .text_color(th.ink)
                .cursor_pointer()
                .child(icon(if open { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx))
                .child(truncate(s.title));
            if focused && self.model.focus == i {
                head = head.bg(th.hover);
            }
            if let Some(h) = self.on_toggle.clone() {
                head = head.on_click(move |_, window, cx| h(i, window, cx));
            }
            let mut section = div().flex().flex_col().child(head);
            if open {
                section = section.child(div().id(e2e_part("accordion", &self.name, &format!("{i}.body"))).px(Space::X3L).pb(Space::XL).child(s.body));
            }
            if i + 1 < count {
                section = section.border_b_1().border_color(th.line);
            }
            root = root.child(section);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_mode_keeps_one_open() {
        let mut m = AccordionModel::new(3, true);
        m.toggle(0);
        m.toggle(2);
        assert_eq!(m.open.iter().copied().collect::<Vec<_>>(), vec![2]);
        assert!(m.toggle(2));
        assert!(m.open.is_empty());
    }

    #[test]
    fn multi_mode_keeps_all_toggled() {
        let mut m = AccordionModel::new(3, false);
        m.toggle(0);
        m.toggle(1);
        assert_eq!(m.open.len(), 2);
        assert!(!m.toggle(7));
    }

    #[test]
    fn keys_move_focus_and_toggle_it() {
        let mut m = AccordionModel::new(3, false);
        assert!(m.key("down"));
        assert!(m.key("end"));
        assert!(!m.key("down"));
        assert!(m.key("enter"));
        assert!(m.is_open(2));
        assert!(m.key("home"));
        assert!(!m.key("up"));
        assert!(!m.key("x"));
        assert!(!AccordionModel::new(0, false).key("down"));
    }
}
