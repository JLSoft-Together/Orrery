use super::beat::Beat;
use super::dnd::{RowInfo, row_infos};
use super::peek::Peek;
use super::geom::RailGeom;
use super::mark::Inks;
use super::list::{Unfold, measure};
use super::filter::{expanded_for_filter, filter_text};
use super::rows::{RailRow, RowKind, flatten_mode, machine_key, project_key, toggle};
use super::shape::{RailAgent, RailShape, RegroupOp};
use crate::ui::i18n::t;
use crate::ui::kit::{self, FieldSize, InputEvent, TextInput};
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use crate::ui::tokens::shell::SideTree;
use crate::vm::model::VmModel;
use crate::vm::prefs::RailMode;
use crate::vm::prefs_store;
use crate::vm::tree::RailTree;
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, IntoElement, KeyDownEvent, Modifiers, MouseButton, MouseMoveEvent, Pixels, Point, Render, ScrollEvent, ScrollHandle, Subscription, Task,
    Window, div, prelude::*,
};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderOp {
    Session,
    Shell,
    Changes,
    Log,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RailEvent {
    AddProject,
    HomeShell,
    Folder(FolderOp, String),
    OpenSession(String),
    OpenPalette,
    OpenProject { machine: String, path: String },
    ViewDiff(String),
    CloseSession(String),
    CloseMany(Vec<String>),
    ShowInOrbit(String),
    Regroup(RegroupOp),
    Agent(RailAgent, String),
    Adopt(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailNav {
    #[default]
    None,
    Inbox,
    Orbit,
}

pub fn mode_width(mode: RailMode) -> Pixels {
    match mode {
        RailMode::Full => SideTree::W,
        RailMode::Compact => Size::RAIL_COMPACT,
        RailMode::Icons => Size::RAIL_ICONS,
    }
}

pub struct RailView {
    pub(super) vm: Entity<VmModel>,
    folded: HashSet<String>,
    pub(super) rows: Rc<Vec<RailRow>>,
    pub(super) tree: Rc<RailTree>,
    pub(super) selected: Option<String>,
    pub(super) nav: RailNav,
    pub(super) mode: RailMode,
    pub(super) open: HashSet<String>,
    pub(super) external: HashSet<String>,
    pub(super) shape: RailShape,
    pub(super) proj: Rc<HashMap<String, RowInfo>>,
    pub(super) drag_hint: Option<&'static str>,
    pub(super) hint_owner: Option<super::dnd::Target>,
    pub(super) menu_ref: Option<crate::vm::machines::SessionRef>,
    pub(super) menu: Option<(String, Point<Pixels>)>,
    pub(super) pmenu: Option<(String, Point<Pixels>)>,
    pub(super) filter: Entity<TextInput>,
    pub(super) query: String,
    pub(super) filter_timer: kit::Timer,
    pub(super) renaming: Option<(String, Entity<TextInput>)>,
    pub(super) noting: bool,
    pub(super) multi: Vec<String>,
    pub(super) anchor: Option<String>,
    pub(super) peek: Option<Peek>,
    pub(super) hover: Option<String>,
    pub(super) hot: Option<String>,
    pub(super) peek_hovered: bool,
    pub(super) mouse: Point<Pixels>,
    pub(super) scroll: ScrollHandle,
    pub(super) geom: RailGeom,
    pub(super) reveal: Option<usize>,
    pub(super) unfold: Option<Unfold>,
    folds: usize,
    pub(super) beat: Beat,
    pub(super) inks: Inks,
    pub(super) hover_task: Option<Task<()>>,
    pub(super) focus: FocusHandle,
    pub(super) status_filter: crate::vm::orbit::StatusFilter,
    pub(super) orbit_menu: bool,
    _obs: Subscription,
    _filter_sub: Subscription,
    _ci_sub: Subscription,
}

impl EventEmitter<RailEvent> for RailView {}

impl RailView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> RailView {
        let obs = cx.observe(&vm, |this, _, cx| {
            this.refresh(cx);
            cx.notify();
        });
        let mode = prefs_store::try_get(cx).map(|p| p.rail_mode).unwrap_or_default();
        let hint = t(cx, "rail.filter.hint");
        let filter = cx.new(|cx| TextInput::search(hint, "rail-filter", cx).framed(FieldSize::Sm));
        let filter_sub = cx.subscribe(&filter, |this, _, ev: &InputEvent, cx| this.on_filter_event(ev, cx));
        let mut v = RailView {
            vm,
            folded: HashSet::new(),
            rows: Rc::new(Vec::new()),
            tree: Rc::new(RailTree::default()),
            selected: None,
            nav: RailNav::None,
            mode,
            open: HashSet::new(),
            external: HashSet::new(),
            shape: RailShape::default(),
            proj: Rc::new(HashMap::new()),
            drag_hint: None,
            hint_owner: None,
            menu_ref: None,
            menu: None,
            pmenu: None,
            filter,
            query: String::new(),
            filter_timer: Default::default(),
            renaming: None,
            noting: false,
            multi: Vec::new(),
            anchor: None,
            peek: None,
            hover: None,
            hot: None,
            peek_hovered: false,
            mouse: Point::default(),
            scroll: ScrollHandle::new(),
            geom: RailGeom::default(),
            reveal: None,
            unfold: None,
            folds: 0,
            beat: Beat::default(),
            inks: Inks::of(theme(cx)),
            hover_task: None,
            focus: cx.focus_handle(),
            status_filter: Default::default(),
            orbit_menu: false,
            _obs: obs,
            _filter_sub: filter_sub,
            _ci_sub: super::ci_chip::follow(cx),
        };
        v.refresh(cx);
        v
    }

    pub(super) fn rebuild_rows(&mut self) {
        let querying = self.is_filtering();
        let rows = if querying {
            flatten_mode(&self.tree, &expanded_for_filter(&self.tree), self.mode)
        } else {
            flatten_mode(&self.tree, &self.folded, self.mode)
        };
        let rows = super::rows::filter_status(rows, self.status_filter);
        self.rows = Rc::new(if querying { filter_text(rows, &self.query) } else { rows });
        self.geom = measure(&self.rows, self.mode);
        self.proj = Rc::new(row_infos(&self.rows));
        self.prune_multi();
        if self.pmenu.as_ref().is_some_and(|(k, _)| !self.rows.iter().any(|r| r.key == *k)) {
            self.pmenu = None;
        }
        if (self.is_filtering() || self.status_filter != crate::vm::orbit::StatusFilter::All) && self.selected.as_deref().is_some_and(|id| super::keys::row_index(&self.rows, id).is_none()) {
            self.selected = super::keys::step_session(&self.rows, None, 1);
            self.anchor = self.selected.clone();
            self.menu = None;
        }
        if let Some(p) = &self.peek
            && !self.rows.iter().any(|r| matches!(&r.kind, RowKind::Session { id, .. } if *id == p.id))
        {
            self.peek = None;
        }
    }

    fn refresh(&mut self, cx: &App) {
        let tree = self.vm.read(cx).tree.clone();
        if Rc::ptr_eq(&tree, &self.tree) && !self.rows.is_empty() {
            return;
        }
        self.tree = tree;
        self.rebuild_rows();
    }

    pub fn set_orbit_menu(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.orbit_menu != on {
            self.orbit_menu = on;
            cx.notify();
        }
    }

    pub fn set_status_filter(&mut self, f: crate::vm::orbit::StatusFilter, cx: &mut Context<Self>) {
        self.status_filter = f;
        self.rebuild_rows();
        cx.notify();
    }

    pub fn status_filter(&self) -> crate::vm::orbit::StatusFilter {
        self.status_filter
    }

    pub fn rows(&self) -> &[RailRow] {
        &self.rows
    }

    pub fn mode(&self) -> RailMode {
        self.mode
    }

    pub fn width(&self) -> Pixels {
        mode_width(self.mode)
    }

    pub fn set_mode(&mut self, mode: RailMode, cx: &mut Context<Self>) {
        if self.mode != mode {
            self.mode = mode;
            self.peek = None;
            prefs_store::update(cx, |p| p.rail_mode = mode);
            self.rebuild_rows();
            cx.notify();
        }
    }

    pub fn cycle_mode(&mut self, cx: &mut Context<Self>) {
        self.set_mode(self.mode.next(), cx);
    }

    pub fn set_nav(&mut self, nav: RailNav, cx: &mut Context<Self>) {
        if self.nav != nav {
            self.nav = nav;
            cx.notify();
        }
    }

    pub fn set_external(&mut self, external: HashSet<String>, cx: &mut Context<Self>) {
        if self.external != external {
            self.external = external;
            cx.notify();
        }
    }

    pub fn is_external(&self, id: &str) -> bool {
        self.external.contains(id)
    }

    pub fn set_open(&mut self, open: HashSet<String>, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            cx.notify();
        }
    }

    pub fn set_shape(&mut self, shape: RailShape, cx: &mut Context<Self>) {
        let open = shape.open_ids();
        if self.shape != shape || self.open != open {
            self.shape = shape;
            self.open = open;
            cx.notify();
        }
    }

    pub fn shape(&self) -> &RailShape {
        &self.shape
    }

    pub fn select(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        if self.selected != id {
            self.selected = id;
            cx.notify();
        }
    }

    pub(super) fn open(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected = Some(id.clone());
        self.menu = None;
        self.peek = None;
        cx.emit(RailEvent::OpenSession(id));
        cx.notify();
    }

    pub(super) fn fold_projects(&mut self, machine: &str, close: bool, cx: &mut Context<Self>) {
        if self.is_filtering() {
            return;
        }
        let Some(m) = self.tree.machines.iter().find(|m| m.info.id == machine) else { return };
        for p in &m.projects {
            let key = project_key(machine, &p.path);
            if close {
                self.folded.insert(key);
            } else {
                self.folded.remove(&key);
            }
        }
        let head = machine_key(machine);
        if self.rows.iter().any(|r| r.key == head && !r.open) {
            toggle(&mut self.folded, &head);
        }
        self.rebuild_rows();
        cx.notify();
    }

    pub(super) fn fold(&mut self, ix: usize, cx: &mut Context<Self>) {
        if self.is_filtering() {
            return;
        }
        let Some(row) = self.rows.get(ix) else { return };
        if row.foldable {
            let (key, opens) = (row.key.clone(), !row.open);
            toggle(&mut self.folded, &key);
            self.folds += 1;
            self.unfold = opens.then(|| Unfold { key, seq: self.folds, since: std::time::Instant::now() });
            self.rebuild_rows();
            cx.notify();
        }
    }

    pub fn click(&mut self, ix: usize, mods: Modifiers, cx: &mut Context<Self>) {
        match self.rows.get(ix).map(|r| r.kind.clone()) {
            Some(RowKind::Session { id, .. }) if self.renaming.as_ref().is_some_and(|(r, _)| *r == id) => {}
            Some(RowKind::Session { id, .. }) => self.click_session(id, mods, cx),
            Some(_) => self.fold(ix, cx),
            None => {}
        }
    }
}

impl Render for RailView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = self.menu_layer(cx);
        let pmenu = self.project_menu_layer(cx);
        let peek = self.peek_layer(window, cx);
        let hint = self.drag_hint_layer(cx);
        let bg = theme(cx).chrome;
        div()
            .id("rail")
            .debug_selector(|| "rail".into())
            .w(self.width())
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .bg(bg)
            .track_focus(&self.focus)
            .key_context("Rail")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.focus, cx);
                    this.close_menu(cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, _| this.mouse = ev.position))
            .on_scroll(cx.listener(|this, _: &ScrollEvent, _, cx| {
                if this.peek.take().is_some() {
                    cx.notify();
                }
            }))
            .child(self.header(cx))
            .child(div().flex_1().min_h_0().flex().flex_col().child(self.body(cx)))
            .children(hint)
            .child(self.footer(cx))
            .children(menu)
            .children(pmenu)
            .children(peek)
    }
}
