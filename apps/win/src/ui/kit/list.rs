use super::e2e::{e2e_id, e2e_part, mark};
use super::feedback::Feedback;
use super::list_row::list_row;
use crate::ui::theme::theme;
use gpui::{AnyElement, App, FocusHandle, KeyDownEvent, Modifiers, ScrollStrategy, SharedString, UniformListScrollHandle, Window, div, prelude::*, px, uniform_list};
use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKey {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

pub fn list_key_of(key: &str) -> Option<ListKey> {
    Some(match key {
        "up" => ListKey::Up,
        "down" => ListKey::Down,
        "pageup" => ListKey::PageUp,
        "pagedown" => ListKey::PageDown,
        "home" => ListKey::Home,
        "end" => ListKey::End,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Pick {
    pub shift: bool,
    pub toggle: bool,
}

impl From<Modifiers> for Pick {
    fn from(m: Modifiers) -> Pick {
        Pick { shift: m.shift, toggle: m.control || m.platform }
    }
}

pub const TYPEAHEAD_RESET_MS: u64 = 700;

#[derive(Clone, Debug)]
pub struct ListModel {
    pub count: usize,
    pub row_h: f32,
    pub viewport_h: f32,
    pub scroll: f32,
    pub active: Option<usize>,
    pub anchor: Option<usize>,
    pub selected: BTreeSet<usize>,
    pub multi: bool,
    typed: String,
    typed_at: u64,
}

impl ListModel {
    pub fn new(count: usize, row_h: f32, viewport_h: f32) -> ListModel {
        ListModel { count, row_h, viewport_h, scroll: 0.0, active: None, anchor: None, selected: BTreeSet::new(), multi: false, typed: String::new(), typed_at: 0 }
    }

    pub fn multi(mut self, on: bool) -> ListModel {
        self.multi = on;
        self
    }

    pub fn total_height(&self) -> f32 {
        self.count as f32 * self.row_h
    }

    pub fn max_scroll(&self) -> f32 {
        (self.total_height() - self.viewport_h).max(0.0)
    }

    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        self.scroll = self.scroll.min(self.max_scroll());
        self.selected.retain(|i| *i < count);
        self.active = self.active.filter(|i| *i < count);
        self.anchor = self.anchor.filter(|i| *i < count);
    }

    pub fn scroll_by(&mut self, dy: f32) {
        self.scroll = (self.scroll + dy).clamp(0.0, self.max_scroll());
    }

    pub fn visible_range(&self, overscan: usize) -> Range<usize> {
        if self.count == 0 || self.row_h <= 0.0 {
            return 0..0;
        }
        let first = (self.scroll / self.row_h).floor() as usize;
        let last = ((self.scroll + self.viewport_h) / self.row_h).ceil() as usize;
        first.saturating_sub(overscan)..(last + overscan).min(self.count)
    }

    pub fn reveal(&mut self, ix: usize) {
        if ix >= self.count {
            return;
        }
        let (top, bottom) = (ix as f32 * self.row_h, (ix + 1) as f32 * self.row_h);
        if top < self.scroll {
            self.scroll = top;
        } else if bottom > self.scroll + self.viewport_h {
            self.scroll = (bottom - self.viewport_h).max(0.0);
        }
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
    }

    pub fn page_rows(&self) -> usize {
        ((self.viewport_h / self.row_h.max(1.0)) as usize).saturating_sub(1).max(1)
    }

    pub fn set_active(&mut self, ix: usize) -> bool {
        if ix >= self.count || self.active == Some(ix) {
            return false;
        }
        self.active = Some(ix);
        self.reveal(ix);
        true
    }

    pub fn key(&mut self, key: ListKey) -> bool {
        if self.count == 0 {
            return false;
        }
        let last = self.count - 1;
        let at = self.active;
        let next = match key {
            ListKey::Down => at.map_or(0, |i| (i + 1).min(last)),
            ListKey::Up => at.map_or(last, |i| i.saturating_sub(1)),
            ListKey::PageDown => at.map_or(0, |i| (i + self.page_rows()).min(last)),
            ListKey::PageUp => at.map_or(0, |i| i.saturating_sub(self.page_rows())),
            ListKey::Home => 0,
            ListKey::End => last,
        };
        self.set_active(next)
    }

    pub fn click(&mut self, ix: usize, pick: Pick) -> bool {
        if ix >= self.count {
            return false;
        }
        if self.multi && pick.shift {
            let from = self.anchor.or(self.active).unwrap_or(ix);
            let (lo, hi) = (from.min(ix), from.max(ix));
            if !pick.toggle {
                self.selected.clear();
            }
            self.selected.extend(lo..=hi);
        } else if self.multi && pick.toggle {
            if !self.selected.remove(&ix) {
                self.selected.insert(ix);
            }
            self.anchor = Some(ix);
        } else {
            self.selected.clear();
            self.selected.insert(ix);
            self.anchor = Some(ix);
        }
        self.active = Some(ix);
        self.reveal(ix);
        true
    }

    pub fn select_active(&mut self) -> Option<usize> {
        let ix = self.active?;
        self.click(ix, Pick::default());
        Some(ix)
    }

    pub fn select_all(&mut self) {
        if self.multi {
            self.selected = (0..self.count).collect();
        }
    }

    pub fn type_char(&mut self, c: char, now_ms: u64, label: &dyn Fn(usize) -> SharedString) -> bool {
        if now_ms.saturating_sub(self.typed_at) > TYPEAHEAD_RESET_MS {
            self.typed.clear();
        }
        self.typed_at = now_ms;
        self.typed.extend(c.to_lowercase());
        let start = self.active.map_or(0, |i| if self.typed.chars().count() == 1 { i + 1 } else { i });
        let hit = (0..self.count).map(|k| (start + k) % self.count).find(|ix| label(*ix).to_lowercase().starts_with(&self.typed));
        match hit {
            Some(ix) => self.set_active(ix) || self.active == Some(ix),
            None => false,
        }
    }
}

type KeyCb = Rc<dyn Fn(ListKey, &mut Window, &mut App)>;
type PickCb = Rc<dyn Fn(usize, Pick, &mut Window, &mut App)>;
pub type RowFn = Rc<dyn Fn(usize, bool, bool, &mut Window, &mut App) -> AnyElement>;

#[derive(IntoElement)]
pub struct VirtualList {
    name: SharedString,
    count: usize,
    row_h: gpui::Pixels,
    scroll: UniformListScrollHandle,
    active: Option<usize>,
    selected: Rc<BTreeSet<usize>>,
    focus: Option<FocusHandle>,
    row: RowFn,
    feedback: Feedback,
    on_key: Option<KeyCb>,
    on_pick: Option<PickCb>,
}

impl VirtualList {
    pub fn new(name: impl Into<SharedString>, count: usize, row_h: gpui::Pixels, scroll: UniformListScrollHandle, row: RowFn) -> VirtualList {
        VirtualList { name: name.into(), count, row_h, scroll, active: None, selected: Rc::new(BTreeSet::new()), focus: None, row, feedback: Feedback::IDLE, on_key: None, on_pick: None }
    }

    pub fn state(mut self, active: Option<usize>, selected: Rc<BTreeSet<usize>>) -> VirtualList {
        self.active = active;
        self.selected = selected;
        self
    }

    pub fn feedback(mut self, fb: Feedback) -> VirtualList {
        self.feedback = fb;
        self
    }

    pub fn focus(mut self, handle: FocusHandle) -> VirtualList {
        self.focus = Some(handle);
        self
    }

    pub fn on_key(mut self, f: impl Fn(ListKey, &mut Window, &mut App) + 'static) -> VirtualList {
        self.on_key = Some(Rc::new(f));
        self
    }

    pub fn on_pick(mut self, f: impl Fn(usize, Pick, &mut Window, &mut App) + 'static) -> VirtualList {
        self.on_pick = Some(Rc::new(f));
        self
    }
}

pub fn reveal(handle: &UniformListScrollHandle, ix: usize) {
    handle.scroll_to_item(ix, ScrollStrategy::Nearest);
}

impl RenderOnce for VirtualList {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let fb = self.feedback;
        let (on_pick, on_key) = if fb.blocks_input() { (None, None) } else { (self.on_pick, self.on_key) };
        let (name, row, active, selected, row_h) = (self.name.clone(), self.row, self.active, self.selected, self.row_h);
        let items = uniform_list(e2e_part("list", &self.name, "rows"), self.count, move |range: Range<usize>, window, cx| {
            range
                .map(|ix| {
                    let on = selected.contains(&ix);
                    let cur = active == Some(ix);
                    let mut frame = list_row(e2e_part("list", &name, &ix.to_string()), on, cx).h(row_h).child(row(ix, on, cur, window, cx)).children(mark(e2e_part("list", &name, &ix.to_string()), "row").value(if on { "selected" } else { "" }));
                    if cur && !on {
                        frame = frame.bg(th.hover);
                    }
                    match &on_pick {
                        Some(h) => {
                            let h = h.clone();
                            frame.on_click(move |ev, window, cx| h(ix, Pick::from(ev.modifiers()), window, cx)).into_any_element()
                        }
                        None => frame.into_any_element(),
                    }
                })
                .collect::<Vec<_>>()
        })
        .track_scroll(&self.scroll)
        .size_full();
        let mut root = div().id(e2e_id("list", &self.name)).relative().size_full().min_h(px(0.0)).when(fb.blocks_input(), |d| d.opacity(0.7)).child(items).when(fb.spinner(), |d| d.child(div().absolute().top_2().right_2().child(super::spinner::glyph(&self.name, th.ink_muted, cx))));
        if let Some(f) = &self.focus {
            root = root.track_focus(f);
        }
        if let Some(h) = on_key {
            root = root.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if let Some(k) = list_key_of(&ev.keystroke.key) {
                    cx.stop_propagation();
                    h(k, window, cx);
                }
            });
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn model(n: usize) -> ListModel {
        ListModel::new(n, 32.0, 320.0)
    }

    #[test]
    fn visible_range_follows_scroll_with_overscan() {
        let mut m = model(1000);
        assert_eq!(m.visible_range(0), 0..10);
        m.scroll_by(3200.0);
        assert_eq!(m.visible_range(0), 100..110);
        assert_eq!(m.visible_range(2), 98..112);
        m.scroll_by(1e9);
        assert_eq!(m.visible_range(0).end, 1000);
        assert_eq!(model(0).visible_range(3), 0..0);
    }

    #[test]
    fn keys_move_active_and_keep_it_visible() {
        let mut m = model(100);
        assert!(m.key(ListKey::Down));
        assert_eq!(m.active, Some(0));
        for _ in 0..15 {
            m.key(ListKey::Down);
        }
        assert_eq!(m.active, Some(15));
        assert!(m.visible_range(0).contains(&15));
        assert!(m.key(ListKey::PageDown));
        assert_eq!(m.active, Some(24));
        assert!(m.key(ListKey::End));
        assert!(!m.key(ListKey::Down));
        assert_eq!(m.active, Some(99));
        assert!(m.key(ListKey::Home));
        assert_eq!(m.scroll, 0.0);
        assert!(!model(0).key(ListKey::Down));
    }

    #[test]
    fn up_from_nothing_lands_on_last() {
        let mut m = model(5);
        assert!(m.key(ListKey::Up));
        assert_eq!(m.active, Some(4));
    }

    #[test]
    fn single_select_replaces_and_multi_extends() {
        let mut m = model(20).multi(true);
        m.click(2, Pick::default());
        m.click(5, Pick { shift: true, toggle: false });
        assert_eq!(m.selected.iter().copied().collect::<Vec<_>>(), vec![2, 3, 4, 5]);
        m.click(9, Pick { shift: false, toggle: true });
        assert!(m.selected.contains(&9) && m.selected.len() == 5);
        m.click(9, Pick { shift: false, toggle: true });
        assert!(!m.selected.contains(&9));
        let mut s = model(20);
        s.click(1, Pick::default());
        s.click(4, Pick { shift: true, toggle: true });
        assert_eq!(s.selected.len(), 1);
        assert!(s.selected.contains(&4));
    }

    #[test]
    fn typeahead_cycles_and_resets() {
        let names: Vec<SharedString> = ["alpha", "beta", "bravo", "charlie"].iter().map(|s| SharedString::from(*s)).collect();
        let label = |i: usize| names[i].clone();
        let mut m = model(4);
        assert!(m.type_char('b', 0, &label));
        assert_eq!(m.active, Some(1));
        assert!(m.type_char('b', 5000, &label));
        assert_eq!(m.active, Some(2));
        assert!(m.type_char('r', 5100, &label));
        assert_eq!(m.active, Some(2));
        assert!(!m.type_char('z', 5200, &label));
    }

    #[test]
    fn set_count_clamps_state() {
        let mut m = model(100).multi(true);
        m.click(80, Pick::default());
        m.scroll_by(2400.0);
        m.set_count(10);
        assert!(m.selected.is_empty() && m.active.is_none());
        assert_eq!(m.scroll, 0.0);
    }

    #[test]
    fn hundred_thousand_rows_layout_stays_far_under_a_frame() {
        let mut m = ListModel::new(100_000, 32.0, 720.0).multi(true);
        let t = Instant::now();
        let mut rows = 0usize;
        for step in 0..2000 {
            m.scroll_by(((step * 7919) % 4000) as f32 * 0.5 - 500.0);
            let r = m.visible_range(4);
            rows += r.len();
            m.key(if step % 2 == 0 { ListKey::Down } else { ListKey::PageDown });
        }
        let per_step_us = t.elapsed().as_micros() as f64 / 2000.0;
        println!("list 100k rows: {per_step_us:.2} us per scroll+key step, {} rows laid out per step", rows / 2000);
        assert!(per_step_us < 1000.0, "{per_step_us}");
        assert!(rows / 2000 <= 40);
    }
}
