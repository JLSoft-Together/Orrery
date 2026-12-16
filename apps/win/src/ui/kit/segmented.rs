use super::e2e::{e2e_id, e2e_part, mark};
use crate::ui::motion;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use core_vm::focus::{NavKey, Orientation, ScopeKind, roving_next};
use core_vm::motion::{Ease, Token};
use gpui::{AnimationExt, App, FocusHandle, IntoElement, KeyDownEvent, RenderOnce, SharedString, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegRole {
    Tablist,
    Radiogroup,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegItem {
    pub value: SharedString,
    pub label: SharedString,
    pub disabled: bool,
}

impl SegItem {
    pub fn new(value: &str, label: impl Into<SharedString>) -> SegItem {
        SegItem { value: SharedString::from(value.to_owned()), label: label.into(), disabled: false }
    }

    pub fn disabled(mut self) -> SegItem {
        self.disabled = true;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentedModel {
    pub items: Vec<SegItem>,
    pub selected: usize,
    pub role: SegRole,
}

impl SegmentedModel {
    pub fn new(items: Vec<SegItem>, selected: usize, role: SegRole) -> SegmentedModel {
        SegmentedModel { items, selected, role }
    }

    pub fn value(&self) -> Option<&SharedString> {
        self.items.get(self.selected).map(|i| &i.value)
    }

    pub fn select(&mut self, at: usize) -> bool {
        match self.items.get(at) {
            Some(i) if !i.disabled && at != self.selected => {
                self.selected = at;
                true
            }
            _ => false,
        }
    }

    pub fn key(&mut self, key: NavKey) -> bool {
        match key {
            NavKey::Left | NavKey::Right => self.walk(key, self.selected),
            NavKey::Home => match self.items.iter().position(|i| !i.disabled) {
                Some(i) => self.select(i),
                None => false,
            },
            NavKey::End => match self.items.iter().rposition(|i| !i.disabled) {
                Some(i) => self.select(i),
                None => false,
            },
            _ => false,
        }
    }

    fn walk(&mut self, key: NavKey, from: usize) -> bool {
        let kind = ScopeKind::Roving { orientation: Orientation::Horizontal, wrap: true };
        let mut at = from as i64;
        for _ in 0..self.items.len() {
            let Some(next) = roving_next(kind, at, key, self.items.len() as i64) else { return false };
            if !self.items[next].disabled {
                return self.select(next);
            }
            at = next as i64;
        }
        false
    }
}

pub fn nav_of(key: &str) -> Option<NavKey> {
    match key {
        "left" => Some(NavKey::Left),
        "right" => Some(NavKey::Right),
        "home" => Some(NavKey::Home),
        "end" => Some(NavKey::End),
        _ => None,
    }
}

type Handler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Segmented {
    name: SharedString,
    model: SegmentedModel,
    focus: Option<FocusHandle>,
    on_select: Option<Handler>,
}

impl Segmented {
    pub fn new(name: impl Into<SharedString>, model: SegmentedModel) -> Segmented {
        Segmented { name: name.into(), model, focus: None, on_select: None }
    }

    pub fn focus(mut self, handle: FocusHandle) -> Segmented {
        self.focus = Some(handle);
        self
    }

    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Segmented {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let prefs = motion::prefs(cx);
        let mut root = div()
            .id(e2e_id("segmented", &self.name))
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XXS)
            .p(Space::XXS)
            .rounded(shape::radius(Corner::Control, cx))
            .border_1()
            .border_color(if focused { th.focus } else { th.line_strong })
            .bg(th.control);
        if let Some(f) = &self.focus {
            root = root.track_focus(f);
        }
        if let Some(h) = self.on_select.clone() {
            let model = self.model.clone();
            root = root.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let Some(nav) = nav_of(&ev.keystroke.key) else { return };
                let mut m = model.clone();
                if m.key(nav) {
                    cx.stop_propagation();
                    h(m.selected, window, cx);
                }
            });
        }
        for (i, item) in self.model.items.iter().enumerate() {
            let on = i == self.model.selected;
            let mut seg = div().id(e2e_part("segmented", &self.name, &item.value)).px(Space::MD).h(Size::SEG).flex().items_center().rounded(shape::radius(Corner::Tag, cx)).text_size(Type::SM).child(item.label.clone()).children(mark(e2e_part("segmented", &self.name, &item.value), "tab").label(item.label.clone()).value(if on { "selected" } else { "" }).enabled(!item.disabled));
            seg = if item.disabled {
                seg.text_color(th.ink_faint).opacity(0.5).cursor_not_allowed()
            } else if on {
                seg.bg(th.fill_strong).text_color(th.ink).cursor_pointer()
            } else {
                let hover = th.hover;
                seg.text_color(th.ink_muted).cursor_pointer().hover(move |s| s.bg(hover))
            };
            if let (false, Some(h)) = (item.disabled, self.on_select.clone()) {
                seg = seg.on_click(move |_, window, cx| h(i, window, cx));
            }
            let thumb = (on && !item.disabled).then(|| motion::animation_for(&prefs, Token::Fast, Ease::Standard)).flatten();
            root = root.child(match thumb {
                Some(a) => {
                    let tint = th.fill_strong;
                    seg.with_animation(e2e_part("segmented", &self.name, &format!("{}.thumb", item.value)), a, move |d, t| d.bg(tint.opacity(t))).into_any_element()
                }
                None => seg.into_any_element(),
            });
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(sel: usize) -> SegmentedModel {
        SegmentedModel::new(vec![SegItem::new("a", "A"), SegItem::new("b", "B").disabled(), SegItem::new("c", "C"), SegItem::new("d", "D")], sel, SegRole::Radiogroup)
    }

    #[test]
    fn arrows_skip_disabled_and_wrap() {
        let mut m = model(0);
        assert!(m.key(NavKey::Right));
        assert_eq!(m.selected, 2);
        assert!(m.key(NavKey::Right));
        assert!(m.key(NavKey::Right));
        assert_eq!(m.selected, 0);
        assert!(m.key(NavKey::Left));
        assert_eq!(m.selected, 3);
    }

    #[test]
    fn home_end_land_on_enabled_items() {
        let mut m = model(2);
        assert!(m.key(NavKey::Home));
        assert_eq!(m.selected, 0);
        assert!(m.key(NavKey::End));
        assert_eq!(m.selected, 3);
    }

    #[test]
    fn select_ignores_disabled_and_same() {
        let mut m = model(0);
        assert!(!m.select(1));
        assert!(!m.select(0));
        assert!(m.select(3));
        assert_eq!(m.value().map(|v| v.as_ref()), Some("d"));
        assert!(!m.key(NavKey::Up));
    }

    #[test]
    fn nav_keys_map() {
        assert_eq!(nav_of("left"), Some(NavKey::Left));
        assert_eq!(nav_of("x"), None);
    }
}
