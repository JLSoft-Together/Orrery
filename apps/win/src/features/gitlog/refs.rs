use super::ops::Popup;
use super::refs_model::{RefPick, TreeAct, activate, hash_of, tree_key};
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, InputEvent, ItemKind, MenuEntry, MenuEvent, TextInput, Timer};
use crate::ui::tokens::Size;
use crate::vm::git_log::now_ms;
use crate::vm::prefs_store;
use core_vm::git_refs::{REVEAL_MAX_PAGES, RefRow, RefTreeOpts, RefsView, expandable_ids, read_favorites, read_refs_view, ref_tree, write_favorites, write_refs_view};
use gpui::{App, AppContext, Context, Entity, FocusHandle, Focusable, KeyDownEvent, ScrollStrategy, Subscription, UniformListScrollHandle, Window};
use std::collections::BTreeSet;
use std::time::Duration;

const WIDTH_SAVE: Duration = Duration::from_millis(300);
pub const BAR_STOPS: usize = 6;

pub struct RefsPanel {
    pub rows: Vec<RefRow>,
    pub focused: Option<String>,
    pub input: Entity<TextInput>,
    pub focus: FocusHandle,
    pub bar: Vec<FocusHandle>,
    pub scroll: UniformListScrollHandle,
    pub menu: Option<(Entity<kit::Menu>, Subscription)>,
    pub width: Option<f32>,
    collapsed: BTreeSet<String>,
    filter: String,
    save: Timer,
    _sub: Subscription,
}

impl RefsPanel {
    pub fn new(cx: &mut Context<LogView>) -> RefsPanel {
        let input = cx.new(|cx| TextInput::search(t(cx, "log.refs.search"), "log-refs", cx));
        let sub = cx.subscribe(&input, |this: &mut LogView, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => {
                this.ops.refs.filter = q.clone();
                this.rebuild_refs(cx);
            }
        });
        RefsPanel {
            rows: Vec::new(),
            focused: None,
            input,
            focus: cx.focus_handle(),
            bar: (0..BAR_STOPS).map(|_| cx.focus_handle()).collect(),
            scroll: UniformListScrollHandle::new(),
            menu: None,
            width: None,
            collapsed: BTreeSet::new(),
            filter: String::new(),
            save: Timer::default(),
            _sub: sub,
        }
    }

    pub fn filtered_out(&self) -> bool {
        !self.filter.trim().is_empty() && self.rows.len() <= 1
    }
}

pub fn refs_view(cx: &App) -> RefsView {
    read_refs_view(prefs_store::try_get(cx).and_then(|p| p.log_refs_view.as_deref()))
}

impl LogView {
    pub fn refs_rows(&self) -> &[RefRow] {
        &self.ops.refs.rows
    }

    pub fn refs_open(&self, cx: &App) -> bool {
        prefs_store::try_get(cx).is_none_or(|p| !p.log_refs.collapsed)
    }

    pub fn favorites(&self, cx: &App) -> BTreeSet<String> {
        let (Some(root), Some(refs)) = (&self.state.root, &self.state.refs) else { return BTreeSet::new() };
        read_favorites(prefs_store::try_get(cx).and_then(|p| p.log_favorites.as_deref()), root, &refs.local, false)
    }

    fn tree_opts(&self, cx: &App) -> RefTreeOpts {
        let view = refs_view(cx);
        RefTreeOpts { favorites: self.favorites(cx), group: view.group, tags: view.tags }
    }

    pub(super) fn rebuild_refs(&mut self, cx: &mut Context<Self>) {
        let opts = self.tree_opts(cx);
        let panel = &self.ops.refs;
        let rows = self.state.refs.as_ref().map(|r| ref_tree(r, &panel.filter, &panel.collapsed, &opts)).unwrap_or_default();
        self.ops.refs.rows = rows;
        cx.notify();
    }

    pub fn picked(&self) -> Option<RefPick> {
        let id = self.ops.refs.focused.as_deref()?;
        self.ops.refs.rows.iter().find(|r| r.id() == id).and_then(RefPick::of)
    }

    pub fn focus_ref(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(id) = self.ops.refs.rows.get(ix).map(|r| r.id().to_owned()) else { return };
        self.ops.refs.focused = Some(id);
        self.ops.refs.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn act_on_tree(&mut self, act: TreeAct, cx: &mut Context<Self>) -> bool {
        match act {
            TreeAct::None => return false,
            TreeAct::Focus(ix) => self.focus_ref(ix, cx),
            TreeAct::Toggle(id) => {
                if !self.ops.refs.collapsed.remove(&id) {
                    self.ops.refs.collapsed.insert(id);
                }
                self.rebuild_refs(cx);
            }
            TreeAct::Pick(branch) => self.set_branch(branch, cx),
        }
        true
    }

    pub fn click_ref(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.focus_ref(ix, cx);
        let branch = self.state.filters.branch.clone();
        let Some(act) = self.ops.refs.rows.get(ix).map(|r| activate(r, branch.as_deref())) else { return };
        self.act_on_tree(act, cx);
    }

    pub(super) fn on_tree_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.shift {
            return;
        }
        let page = (f32::from(Size::PALETTE_LIST) / f32::from(Size::LOG_ROW)) as usize;
        let act = tree_key(&self.ops.refs.rows, self.ops.refs.focused.as_deref(), &ev.keystroke.key, page, self.state.filters.branch.as_deref());
        if self.act_on_tree(act, cx) {
            cx.stop_propagation();
        }
    }

    pub fn toggle_refs(&mut self, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.log_refs.collapsed = !p.log_refs.collapsed);
        self.ops.refs.focused = None;
        self.ops.refs.menu = None;
        cx.notify();
    }

    pub fn search_refs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.refs_open(cx) {
            self.toggle_refs(cx);
        }
        let h = self.ops.refs.input.read(cx).focus_handle(cx);
        window.focus(&h, cx);
    }

    pub fn set_refs_width(&mut self, w: Option<f32>, cx: &mut Context<Self>) {
        self.ops.refs.width = w;
        self.ops.refs.save.set(cx, WIDTH_SAVE, move |v: &mut LogView, cx| {
            prefs_store::update(cx, |p| p.log_refs.width = w);
            v.ops.refs.width = None;
        });
        cx.notify();
    }

    pub fn toggle_favorite(&mut self, cx: &mut Context<Self>) {
        let (Some(root), Some(pick)) = (self.state.root.clone(), self.picked().filter(RefPick::is_branch)) else { return };
        let mut list: Vec<String> = self.favorites(cx).into_iter().filter(|f| *f != pick.reference).collect();
        if !pick.favorite {
            list.insert(0, pick.reference);
        }
        prefs_store::update(cx, |p| p.log_favorites = Some(write_favorites(p.log_favorites.as_deref(), &root, &list, false)));
        self.rebuild_refs(cx);
    }

    pub fn set_refs_view(&mut self, view: RefsView, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.log_refs_view = Some(write_refs_view(view)));
        self.rebuild_refs(cx);
    }

    pub fn fold_refs(&mut self, fold: bool, cx: &mut Context<Self>) {
        let opts = self.tree_opts(cx);
        self.ops.refs.collapsed = self.state.refs.as_ref().filter(|_| fold).map(|r| expandable_ids(r, &opts).into_iter().collect()).unwrap_or_default();
        self.rebuild_refs(cx);
    }

    pub fn navigate_to_ref(&mut self, cx: &mut Context<Self>) {
        let (Some(pick), Some(refs)) = (self.picked(), self.state.refs.as_ref()) else { return };
        let Some(hash) = hash_of(refs, &pick.reference) else { return };
        self.ops.revealing = Some(pick.name);
        let cmds = self.state.reveal(&hash, REVEAL_MAX_PAGES, now_ms(), &super::view::zone());
        self.after_state(cx);
        self.dispatch(cmds, cx);
        self.sync_inputs(cx);
        self.check_reveal(cx);
    }

    pub(super) fn check_reveal(&mut self, cx: &mut Context<Self>) {
        if self.ops.revealing.is_none() || self.state.revealing() {
            return;
        }
        let Some(found) = self.state.revealed.take() else { return };
        let name = self.ops.revealing.take().unwrap_or_default();
        if let Some(ix) = self.selected_index().filter(|_| found) {
            self.table.scroll_to_item(self.display_index(ix), ScrollStrategy::Center);
            cx.notify();
        } else {
            self.say(t_args(cx, "log.branches.notLoaded", &[("name", name)]), true, cx);
        }
    }

    pub(super) fn sync_inputs(&mut self, cx: &mut Context<Self>) {
        let f = self.state.filters.clone();
        let path = f.paths.first().cloned().unwrap_or_default();
        for (input, want) in [(&self.text_input, &f.text), (&self.path_input, &path), (&self.from_input, &f.from), (&self.to_input, &f.to)] {
            if input.read(cx).text() != want {
                input.update(cx, |i, cx| i.set_text(want, cx));
            }
        }
    }

    pub fn toggle_refs_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ops.click_closes(Popup::Refs) || self.ops.refs.menu.take().is_some() {
            cx.notify();
            return;
        }
        let entries = self.refs_menu_entries(cx);
        let menu = cx.new(|cx| kit::Menu::new("log-refs", entries, cx));
        let sub = cx.subscribe_in(&menu, window, |this: &mut LogView, _, ev: &MenuEvent, window, cx| {
            this.ops.refs.menu = None;
            let more = this.ops.refs.bar[BAR_STOPS - 1].clone();
            window.focus(&more, cx);
            if let MenuEvent::Activated(id) = ev {
                this.run_refs_menu(id, window, cx);
            }
            cx.notify();
        });
        let h = menu.read(cx).focus_handle(cx);
        window.focus(&h, cx);
        self.ops.refs.menu = Some((menu, sub));
        cx.notify();
    }

    pub fn refs_menu_entries(&self, cx: &App) -> Vec<MenuEntry> {
        let (a, view) = (self.allowed(), refs_view(cx));
        let fav = if self.picked().is_some_and(|p| p.favorite) { "log.branches.unfavorite" } else { "log.branches.favorite" };
        let item = |id: &str, key: &str, on: bool| {
            let e = MenuEntry::item(id, t(cx, key));
            if on { e } else { e.disabled() }
        };
        vec![
            item("new", "log.branches.new", a.create),
            item("compare", "log.branches.compare", a.compare),
            item("favorite", fav, a.favorite),
            item("navigate", "log.branches.navigate", a.navigate),
            item("delete", "log.branches.delete", a.delete),
            MenuEntry::Separator,
            item("expand", "log.branches.expandAll", true),
            item("collapse", "log.branches.collapseAll", true),
            MenuEntry::Separator,
            item("group", "log.branches.group", true).with_kind(ItemKind::Check(view.group)),
            item("tags", "log.branches.tags", true).with_kind(ItemKind::Check(view.tags)),
        ]
    }

    pub fn run_refs_menu(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let view = refs_view(cx);
        match id {
            "new" => self.open_new_branch(window, cx),
            "compare" => self.compare(cx),
            "favorite" => self.toggle_favorite(cx),
            "navigate" => self.navigate_to_ref(cx),
            "delete" => self.delete_branch(cx),
            "expand" => self.fold_refs(false, cx),
            "collapse" => self.fold_refs(true, cx),
            "group" => self.set_refs_view(RefsView { group: !view.group, ..view }, cx),
            "tags" => self.set_refs_view(RefsView { tags: !view.tags, ..view }, cx),
            _ => {}
        }
    }
}
