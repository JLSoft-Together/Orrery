use super::drag::drag_ghost_at;
use super::e2e::{e2e_id, e2e_part, mark};
use super::tab::{divider_between, tab, tab_strip};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::shell::Tabs;
use gpui::{App, ElementId, FocusHandle, KeyDownEvent, SharedString, Window, div, prelude::*};
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItem {
    pub id: SharedString,
    pub label: SharedString,
    pub attention: bool,
}

impl TabItem {
    pub fn new(id: &str, label: &str) -> TabItem {
        TabItem { id: id.to_owned().into(), label: label.to_owned().into(), attention: false }
    }

    pub fn attention(mut self, on: bool) -> TabItem {
        self.attention = on;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabEvent {
    Select(usize),
    Move { from: usize, to: usize },
    Close(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraggedTab {
    pub strip: SharedString,
    pub from: usize,
    pub label: SharedString,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overflow {
    pub shown: usize,
    pub start: usize,
    pub end: usize,
}

impl Overflow {
    pub fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    pub fn hidden_before(&self) -> usize {
        self.start
    }

    pub fn hidden_after(&self, total: usize) -> usize {
        total - self.end
    }
}

#[derive(Clone, Debug)]
pub struct TabStripModel {
    pub tabs: Vec<TabItem>,
    pub active: usize,
    drag: Option<(usize, usize)>,
}

impl TabStripModel {
    pub fn new(tabs: Vec<TabItem>, active: usize) -> TabStripModel {
        let active = active.min(tabs.len().saturating_sub(1));
        TabStripModel { tabs, active, drag: None }
    }

    pub fn select(&mut self, i: usize) -> Option<TabEvent> {
        if i >= self.tabs.len() || i == self.active {
            return None;
        }
        self.active = i;
        Some(TabEvent::Select(i))
    }

    pub fn select_digit(&mut self, digit: u8) -> Option<TabEvent> {
        let n = self.tabs.len();
        match digit {
            1..=8 => self.select(usize::from(digit) - 1),
            9 if n > 0 => self.select(n - 1),
            _ => None,
        }
    }

    pub fn step(&mut self, forward: bool) -> Option<TabEvent> {
        let n = self.tabs.len();
        if n < 2 {
            return None;
        }
        let to = if forward { (self.active + 1) % n } else { (self.active + n - 1) % n };
        self.select(to)
    }

    pub fn move_tab(&mut self, from: usize, to: usize) -> Option<TabEvent> {
        let n = self.tabs.len();
        if from >= n || to >= n || from == to {
            return None;
        }
        let item = self.tabs.remove(from);
        self.tabs.insert(to, item);
        self.active = match self.active {
            a if a == from => to,
            a if from < a && a <= to => a - 1,
            a if to <= a && a < from => a + 1,
            a => a,
        };
        Some(TabEvent::Move { from, to })
    }

    pub fn move_active(&mut self, forward: bool) -> Option<TabEvent> {
        let to = if forward { self.active + 1 } else { self.active.checked_sub(1)? };
        self.move_tab(self.active, to)
    }

    pub fn close(&mut self, i: usize) -> Option<TabEvent> {
        if i >= self.tabs.len() {
            return None;
        }
        self.tabs.remove(i);
        if i < self.active || (i == self.active && self.active >= self.tabs.len()) {
            self.active = self.active.saturating_sub(1);
        }
        Some(TabEvent::Close(i))
    }

    pub fn begin_drag(&mut self, from: usize) {
        if from < self.tabs.len() {
            self.drag = Some((from, from));
        }
    }

    pub fn drag_over(&mut self, over: usize) {
        if let Some((_, o)) = &mut self.drag {
            *o = over.min(self.tabs.len().saturating_sub(1));
        }
    }

    pub fn drag_target(&self) -> Option<usize> {
        self.drag.filter(|(f, o)| f != o).map(|(_, o)| o)
    }

    pub fn drop_drag(&mut self) -> Option<TabEvent> {
        let (from, over) = self.drag.take()?;
        self.move_tab(from, over)
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub fn any_attention(&self) -> bool {
        self.tabs.iter().enumerate().any(|(i, t)| t.attention && i != self.active)
    }

    pub fn overflow(&self, avail: f32, tab_w: f32) -> Overflow {
        let n = self.tabs.len();
        let fit = if tab_w <= 0.0 { n } else { ((avail / tab_w) as usize).clamp(1, n.max(1)) };
        if n <= fit {
            return Overflow { shown: n, start: 0, end: n };
        }
        let start = (self.active + 1).saturating_sub(fit).min(n - fit);
        let start = if self.active < start { self.active } else { start };
        Overflow { shown: fit, start, end: start + fit }
    }
}

pub fn digit_of(key: &str) -> Option<u8> {
    key.parse::<u8>().ok().filter(|d| (1..=9).contains(d))
}

type EventCb = Rc<dyn Fn(TabEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TabStrip {
    name: SharedString,
    model: TabStripModel,
    avail: Option<f32>,
    focus: Option<FocusHandle>,
    on_event: Option<EventCb>,
}

impl TabStrip {
    pub fn new(name: impl Into<SharedString>, model: TabStripModel) -> TabStrip {
        TabStrip { name: name.into(), model, avail: None, focus: None, on_event: None }
    }

    pub fn available(mut self, width: f32) -> TabStrip {
        self.avail = Some(width);
        self
    }

    pub fn focus(mut self, h: FocusHandle) -> TabStrip {
        self.focus = Some(h);
        self
    }

    pub fn on_event(mut self, f: impl Fn(TabEvent, &mut Window, &mut App) + 'static) -> TabStrip {
        self.on_event = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TabStrip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let range = self.avail.map_or(0..self.model.tabs.len(), |w| self.model.overflow(w, f32::from(Tabs::MAX + Tabs::STRIP_GAP)).range());
        let mut strip = tab_strip(cx).id(e2e_id("tabstrip", &self.name)).overflow_hidden();
        if let Some(f) = &self.focus {
            strip = strip.track_focus(f);
        }
        if let Some(h) = self.on_event.clone() {
            let model = self.model.clone();
            strip = strip.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let (key, m) = (ev.keystroke.key.as_str(), ev.keystroke.modifiers);
                let mut model = model.clone();
                let mod_key = m.control || m.platform;
                let event = match key {
                    "left" if !mod_key => model.step(false),
                    "right" if !mod_key => model.step(true),
                    "home" => model.select(0),
                    "end" => model.select(model.tabs.len().saturating_sub(1)),
                    "pageup" if mod_key && m.shift => model.move_active(false),
                    "pagedown" if mod_key && m.shift => model.move_active(true),
                    k if mod_key && !m.shift => digit_of(k).and_then(|d| model.select_digit(d)),
                    _ => None,
                };
                if let Some(e) = event {
                    cx.stop_propagation();
                    h(e, window, cx);
                }
            });
        }
        let target = self.model.drag_target();
        let len = self.model.tabs.len();
        let tab_hover = th.extra.tab_hover;
        for i in range {
            let item = &self.model.tabs[i];
            let tab_id: ElementId = e2e_part("tabstrip", &self.name, &item.id).into();
            let mut close = div()
                .id(e2e_part("tabstrip", &self.name, &format!("{}.close", item.id)))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(tab_hover))
                .child(icon(Icon::Close, Tone::Tertiary, cx).size(Tabs::CLOSE_ICON));
            if let Some(h) = self.on_event.clone() {
                close = close.on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    h(TabEvent::Close(i), window, cx);
                });
            }
            let lead = if item.attention { icon(Icon::Waiting, Tone::Status(crate::vm::status::Status::Waiting), cx) } else { icon(Icon::Terminal, Tone::Tertiary, cx) };
            let look = (i == self.model.active, true, divider_between(self.model.active, len, i));
            let mut t = tab(tab_id, lead, item.label.clone(), look, close, cx)
                .children(mark(e2e_part("tabstrip", &self.name, &item.id), "tab").label(item.label.clone()).value(if i == self.model.active { "selected" } else { "" }));
            if let Some(h) = self.on_event.clone() {
                let h2 = h.clone();
                let payload = DraggedTab { strip: self.name.clone(), from: i, label: item.label.clone() };
                let (name, over_edge) = (self.name.clone(), th.focus);
                t = t
                    .on_click(move |_, window, cx| h(TabEvent::Select(i), window, cx))
                    .on_drag(payload, drag_ghost_at(item.label.clone(), Icon::Terminal))
                    .drag_over::<DraggedTab>(move |s, d, _, _| if d.strip == name { s.border_l_2().border_color(over_edge) } else { s })
                    .on_drop::<DraggedTab>({
                        let name = self.name.clone();
                        move |d, window, cx| {
                            if d.strip == name {
                                h2(TabEvent::Move { from: d.from, to: i }, window, cx);
                            }
                        }
                    });
            }
            if target == Some(i) {
                t = t.border_l_2().border_color(th.focus);
            }
            strip = strip.child(t);
        }
        strip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(n: usize, active: usize) -> TabStripModel {
        TabStripModel::new((0..n).map(|i| TabItem::new(&format!("t{i}"), &format!("Tab {i}"))).collect(), active)
    }

    fn ids(m: &TabStripModel) -> Vec<String> {
        m.tabs.iter().map(|t| t.id.to_string()).collect()
    }

    #[test]
    fn digits_select_and_9_is_last() {
        let mut m = model(12, 0);
        assert_eq!(m.select_digit(3), Some(TabEvent::Select(2)));
        assert_eq!(m.select_digit(9), Some(TabEvent::Select(11)));
        assert_eq!(m.select_digit(9), None);
        let mut s = model(2, 0);
        assert_eq!(s.select_digit(5), None);
        assert_eq!(digit_of("4"), Some(4));
        assert_eq!(digit_of("0"), None);
    }

    #[test]
    fn move_keeps_the_active_tab_tracking_its_item() {
        let mut m = model(5, 2);
        assert_eq!(m.move_active(true), Some(TabEvent::Move { from: 2, to: 3 }));
        assert_eq!((m.active, ids(&m)[3].as_str()), (3, "t2"));
        m.move_tab(0, 4);
        assert_eq!(m.active, 2);
        assert_eq!(ids(&m), vec!["t1", "t3", "t2", "t4", "t0"]);
        m.move_tab(4, 0);
        assert_eq!(m.active, 3);
        assert_eq!(m.move_tab(1, 1), None);
        let mut edge = model(3, 0);
        assert_eq!(edge.move_active(false), None);
        edge.active = 2;
        assert_eq!(edge.move_active(true), None);
    }

    #[test]
    fn drag_drop_reorders_once() {
        let mut m = model(4, 0);
        m.begin_drag(0);
        m.drag_over(2);
        assert_eq!(m.drag_target(), Some(2));
        assert_eq!(m.drop_drag(), Some(TabEvent::Move { from: 0, to: 2 }));
        assert_eq!(m.drop_drag(), None);
        assert_eq!(m.active, 2);
        m.begin_drag(1);
        m.drag_over(1);
        assert_eq!(m.drag_target(), None);
        m.cancel_drag();
        assert_eq!(m.drop_drag(), None);
    }

    #[test]
    fn step_wraps_and_close_picks_neighbor() {
        let mut m = model(3, 2);
        assert_eq!(m.step(true), Some(TabEvent::Select(0)));
        assert_eq!(m.step(false), Some(TabEvent::Select(2)));
        m.close(2);
        assert_eq!(m.active, 1);
        m.close(0);
        assert_eq!(m.active, 0);
        assert_eq!(model(1, 0).step(true), None);
    }

    #[test]
    fn overflow_window_always_contains_active() {
        let m = model(20, 0);
        assert_eq!(m.overflow(2100.0, 210.0), Overflow { shown: 10, start: 0, end: 10 });
        for a in 0..20 {
            let mut x = model(20, a);
            x.active = a;
            let o = x.overflow(630.0, 210.0);
            assert!(o.range().contains(&a), "{a} {o:?}");
            assert_eq!(o.range().len(), 3);
        }
        let few = model(2, 1).overflow(100.0, 210.0);
        assert_eq!(few.range(), 1..2);
        assert_eq!(model(3, 0).overflow(5000.0, 210.0).range(), 0..3);
    }

    #[test]
    fn attention_ignores_the_active_tab() {
        let mut m = TabStripModel::new(vec![TabItem::new("a", "A").attention(true), TabItem::new("b", "B")], 0);
        assert!(!m.any_attention());
        m.active = 1;
        assert!(m.any_attention());
    }
}
