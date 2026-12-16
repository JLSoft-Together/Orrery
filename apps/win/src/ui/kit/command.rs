use super::e2e::{e2e_id, e2e_part};
use super::input::TextInput;
use super::list::{ListKey, ListModel, RowFn, VirtualList, list_key_of};
use super::surface::{Elevation, panel, scrim};
use super::text::{Tone, caption, icon, truncate};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use core_vm::search::fuzzy::fuzzy_score;
use core_vm::search::palette::{PaletteMode, parse_prefix, prefix_of};
use gpui::{AnyElement, App, Entity, FocusHandle, KeyDownEvent, MouseButton, SharedString, UniformListScrollHandle, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandItem {
    pub id: SharedString,
    pub label: SharedString,
    pub group: SharedString,
    pub scope: PaletteMode,
    pub hint: Option<SharedString>,
}

impl CommandItem {
    pub fn new(id: &str, label: &str, group: &str, scope: PaletteMode) -> CommandItem {
        CommandItem { id: id.to_owned().into(), label: label.to_owned().into(), group: group.to_owned().into(), scope, hint: None }
    }

    pub fn hint(mut self, h: &str) -> CommandItem {
        self.hint = Some(h.to_owned().into());
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandRow {
    Header(SharedString),
    Item(usize),
}

pub const SCOPES: [Option<PaletteMode>; 5] = [None, Some(PaletteMode::Actions), Some(PaletteMode::Sessions), Some(PaletteMode::Files), Some(PaletteMode::Settings)];

#[derive(Clone, Debug)]
pub struct CommandModel {
    items: Vec<CommandItem>,
    query: String,
    scope: Option<PaletteMode>,
    rows: Vec<CommandRow>,
    pub list: ListModel,
}

impl CommandModel {
    pub fn new(items: Vec<CommandItem>, row_h: f32, viewport_h: f32) -> CommandModel {
        let mut m = CommandModel { items, query: String::new(), scope: None, rows: Vec::new(), list: ListModel::new(0, row_h, viewport_h) };
        m.refresh();
        m
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn scope(&self) -> Option<PaletteMode> {
        self.scope
    }

    pub fn rows(&self) -> &[CommandRow] {
        &self.rows
    }

    pub fn item_at(&self, row: usize) -> Option<&CommandItem> {
        match self.rows.get(row)? {
            CommandRow::Item(i) => self.items.get(*i),
            CommandRow::Header(_) => None,
        }
    }

    pub fn no_results(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn set_query(&mut self, q: &str) {
        self.query = q.to_owned();
        self.refresh();
    }

    fn refresh(&mut self) {
        let p = parse_prefix(&self.query);
        self.scope = p.mode;
        let mut hits: Vec<(usize, f64)> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| p.mode.is_none_or(|m| m == it.scope))
            .filter_map(|(i, it)| fuzzy_score(&p.text, &it.label).map(|s| (i, s.score)))
            .collect();
        if !p.text.is_empty() {
            hits.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        let mut groups: Vec<(SharedString, Vec<usize>)> = Vec::new();
        for (i, _) in hits {
            let g = &self.items[i].group;
            match groups.iter_mut().find(|(n, _)| n == g) {
                Some((_, v)) => v.push(i),
                None => groups.push((g.clone(), vec![i])),
            }
        }
        self.rows.clear();
        for (name, ids) in groups {
            if !name.is_empty() {
                self.rows.push(CommandRow::Header(name));
            }
            self.rows.extend(ids.into_iter().map(CommandRow::Item));
        }
        self.list.set_count(self.rows.len());
        self.list.scroll = 0.0;
        self.list.active = self.rows.iter().position(|r| matches!(r, CommandRow::Item(_)));
        self.list.selected.clear();
    }

    pub fn cycle_scope(&mut self, back: bool) -> String {
        let at = SCOPES.iter().position(|s| *s == self.scope).unwrap_or(0);
        let next = SCOPES[(at + if back { SCOPES.len() - 1 } else { 1 }) % SCOPES.len()];
        let text = parse_prefix(&self.query).text;
        let q = match next {
            Some(m) => format!("{}{}", prefix_of(m), text),
            None => text,
        };
        self.set_query(&q);
        q
    }

    pub fn key(&mut self, key: ListKey) -> bool {
        let before = self.list.active;
        let forward = matches!(key, ListKey::Down | ListKey::PageDown | ListKey::End);
        let is_item = |m: &CommandModel, i: usize| matches!(m.rows.get(i), Some(CommandRow::Item(_)));
        match key {
            ListKey::Home => {
                if let Some(i) = self.rows.iter().position(|r| matches!(r, CommandRow::Item(_))) {
                    self.list.set_active(i);
                    self.list.scroll = 0.0;
                }
            }
            ListKey::End => {
                if let Some(i) = self.rows.iter().rposition(|r| matches!(r, CommandRow::Item(_))) {
                    self.list.set_active(i);
                }
            }
            _ => {
                self.list.key(key);
                while let Some(i) = self.list.active.filter(|i| !is_item(self, *i)) {
                    let step = if forward { ListKey::Down } else { ListKey::Up };
                    if !self.list.key(step) {
                        self.list.active = before;
                        break;
                    }
                    if self.list.active == Some(i) {
                        break;
                    }
                }
            }
        }
        self.list.active != before
    }

    pub fn activate(&self) -> Option<&CommandItem> {
        self.item_at(self.list.active?)
    }
}

type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type Act = Rc<dyn Fn(&mut Window, &mut App)>;
type KeyCb = Rc<dyn Fn(ListKey, &mut Window, &mut App)>;
type TabCb = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Command {
    name: SharedString,
    model: Rc<CommandModel>,
    input: Entity<TextInput>,
    scroll: UniformListScrollHandle,
    focus: Option<FocusHandle>,
    empty: SharedString,
    on_key: Option<KeyCb>,
    on_tab: Option<TabCb>,
    on_pick: Option<Pick>,
    on_run: Option<Act>,
    on_close: Option<Act>,
}

impl Command {
    pub fn new(name: impl Into<SharedString>, model: Rc<CommandModel>, input: Entity<TextInput>, scroll: UniformListScrollHandle, empty: impl Into<SharedString>) -> Command {
        Command { name: name.into(), model, input, scroll, focus: None, empty: empty.into(), on_key: None, on_tab: None, on_pick: None, on_run: None, on_close: None }
    }

    pub fn focus(mut self, h: FocusHandle) -> Command {
        self.focus = Some(h);
        self
    }

    pub fn on_key(mut self, f: impl Fn(ListKey, &mut Window, &mut App) + 'static) -> Command {
        self.on_key = Some(Rc::new(f));
        self
    }

    pub fn on_tab(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Command {
        self.on_tab = Some(Rc::new(f));
        self
    }

    pub fn on_pick(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Command {
        self.on_pick = Some(Rc::new(f));
        self
    }

    pub fn on_run(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Command {
        self.on_run = Some(Rc::new(f));
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Command {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Command {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let model = self.model.clone();
        let name = self.name.clone();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| -> AnyElement {
            let th = theme(cx).clone();
            match model.rows().get(ix) {
                Some(CommandRow::Header(g)) => div().w_full().text_size(Type::XS).text_color(th.ink_faint).child(g.clone()).into_any_element(),
                Some(CommandRow::Item(_)) => {
                    let it = model.item_at(ix).map(|x| (x.label.clone(), x.hint.clone())).unwrap_or_default();
                    let mut r = div().id(e2e_part("command", &name, &ix.to_string())).flex().items_center().gap(Space::MD).w_full().child(div().flex_1().min_w_0().child(truncate(it.0)));
                    if let Some(h) = it.1 {
                        r = r.child(caption(h, cx));
                    }
                    r.into_any_element()
                }
                None => div().into_any_element(),
            }
        });
        let mut list = VirtualList::new(format!("command.{}", self.name), self.model.rows().len(), Size::ROW, self.scroll.clone(), row).state(self.model.list.active, Rc::new(self.model.list.selected.clone()));
        if let Some(h) = self.on_pick.clone() {
            list = list.on_pick(move |ix, _, window, cx| h(ix, window, cx));
        }
        let body: AnyElement = if self.model.no_results() {
            div().h(Size::PALETTE_LIST / 3.0).flex().items_center().justify_center().child(caption(self.empty.clone(), cx)).into_any_element()
        } else {
            div().h(Size::PALETTE_LIST).child(list).into_any_element()
        };
        let head = div().flex().items_center().gap(Space::MD).px(Space::XL).py(Space::MD).border_b_1().border_color(th.line).child(icon(Icon::Search, Tone::Tertiary, cx)).child(div().flex_1().child(self.input.clone()));
        let (on_key, on_tab, on_run, on_close) = (self.on_key.clone(), self.on_tab.clone(), self.on_run.clone(), self.on_close.clone());
        let mut frame = panel(Elevation::Floating, cx)
            .id(e2e_id("command", &self.name))
            .w(Size::PALETTE_W)
            .max_h(gpui::relative(0.8))
            .bg(th.raised)
            .rounded(shape::radius(Corner::Dialog, cx))
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(body);
        if let Some(f) = &self.focus {
            frame = frame.track_focus(f);
        }
        let frame = frame.on_key_down(move |ev: &KeyDownEvent, window, cx| {
            let key = ev.keystroke.key.as_str();
            match key {
                "escape" => {
                    cx.stop_propagation();
                    if let Some(c) = &on_close {
                        c(window, cx);
                    }
                }
                "enter" => {
                    cx.stop_propagation();
                    if let Some(c) = &on_run {
                        c(window, cx);
                    }
                }
                "tab" => {
                    cx.stop_propagation();
                    if let Some(c) = &on_tab {
                        c(ev.keystroke.modifiers.shift, window, cx);
                    }
                }
                _ => {
                    if let (Some(k), Some(c)) = (list_key_of(key), &on_key) {
                        cx.stop_propagation();
                        c(k, window, cx);
                    }
                }
            }
        });
        let mut shade = scrim(cx).id(e2e_id("command.scrim", &self.name));
        if let Some(c) = self.on_close {
            shade = shade.on_click(move |_, window, cx| c(window, cx));
        }
        div().absolute().inset_0().flex().justify_center().pt(Size::OPTION * 3.0).child(shade).child(div().relative().child(frame))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> CommandModel {
        let it = vec![
            CommandItem::new("new", "New session", "Actions", PaletteMode::Actions).hint("Ctrl+N"),
            CommandItem::new("split", "Split pane", "Actions", PaletteMode::Actions),
            CommandItem::new("theme", "Change theme", "Settings", PaletteMode::Settings),
            CommandItem::new("s1", "orrery main", "Sessions", PaletteMode::Sessions),
            CommandItem::new("f1", "src/main.rs", "Files", PaletteMode::Files),
        ];
        CommandModel::new(it, 32.0, 360.0)
    }

    #[test]
    fn empty_query_lists_groups_in_order_and_activates_first_item() {
        let m = model();
        assert_eq!(m.rows().len(), 5 + 4);
        assert!(matches!(m.rows()[0], CommandRow::Header(_)));
        assert_eq!(m.list.active, Some(1));
        assert_eq!(m.activate().map(|i| i.id.as_ref()), Some("new"));
    }

    #[test]
    fn prefix_limits_scope_and_fuzzy_ranks() {
        let mut m = model();
        m.set_query(">spl");
        assert_eq!(m.scope(), Some(PaletteMode::Actions));
        assert_eq!(m.activate().map(|i| i.id.as_ref()), Some("split"));
        m.set_query("@orr");
        assert_eq!(m.rows().len(), 2);
        m.set_query(":zzzz");
        assert!(m.no_results());
        assert!(m.activate().is_none());
    }

    #[test]
    fn arrows_skip_group_headers_and_stay_in_bounds() {
        let mut m = model();
        assert!(m.key(ListKey::Down));
        assert_eq!(m.activate().map(|i| i.id.as_ref()), Some("split"));
        assert!(m.key(ListKey::Down));
        assert_eq!(m.activate().map(|i| i.id.as_ref()), Some("theme"));
        assert!(m.key(ListKey::Up));
        assert_eq!(m.activate().map(|i| i.id.as_ref()), Some("split"));
        assert!(m.key(ListKey::End));
        assert_eq!(m.activate().map(|i| i.id.as_ref()), Some("f1"));
        assert!(!m.key(ListKey::Down));
        assert!(m.key(ListKey::Home));
        assert_eq!(m.list.active, Some(1));
    }

    #[test]
    fn tab_cycles_scope_and_rewrites_prefix() {
        let mut m = model();
        m.set_query("main");
        assert_eq!(m.cycle_scope(false), ">main");
        assert_eq!(m.cycle_scope(false), "@main");
        assert_eq!(m.cycle_scope(true), ">main");
        assert_eq!(m.cycle_scope(true), "main");
        assert_eq!(m.cycle_scope(true), ":main");
    }

    #[test]
    fn thousands_of_commands_filter_quickly() {
        let it: Vec<CommandItem> = (0..20_000).map(|i| CommandItem::new(&format!("c{i}"), &format!("command number {i} open file"), "Actions", PaletteMode::Actions)).collect();
        let mut m = CommandModel::new(it, 32.0, 360.0);
        let t = std::time::Instant::now();
        m.set_query("cmd 77");
        println!("command 20k items fuzzy filter: {:?}, {} rows", t.elapsed(), m.rows().len());
        assert!(t.elapsed().as_millis() < 500);
    }
}
