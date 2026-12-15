use super::rows::{RailRow, RowKind, SessionFit, flatten, show_model, toggle};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, TextInput, Tone};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::machines::MachineReach;
use crate::vm::model::VmModel;
use crate::vm::source::Conn;
use crate::vm::status::Status;
use crate::vm::tree::{Provider, RailTree};
use gpui::{
    AnyElement, App, Context, Entity, EventEmitter, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, Render, SharedString, Subscription, Window, div,
    prelude::*, uniform_list,
};
use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum RailEvent {
    OpenSession(String),
    OpenPalette,
    OpenInbox,
    OpenOrbit,
    OpenSettings,
    ViewDiff(String),
    CloseSession(String),
    ShowInOrbit(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailNav {
    #[default]
    None,
    Inbox,
    Orbit,
}

fn session_avail(depth: u8) -> Pixels {
    let gaps = Space::SM * 4.0;
    Size::RAIL - Space::MD * 3.0 - Size::HAIRLINE - kit::indent(depth) - Size::ICON * 3.0 - Size::AGE - gaps
}

pub struct RailView {
    pub(super) vm: Entity<VmModel>,
    folded: HashSet<String>,
    pub(super) rows: Rc<Vec<RailRow>>,
    tree: Rc<RailTree>,
    selected: Option<String>,
    nav: RailNav,
    pub(super) open: HashSet<String>,
    pub(super) menu: Option<(String, Point<Pixels>)>,
    pub(super) renaming: Option<(String, Entity<TextInput>)>,
    _obs: Subscription,
}

impl EventEmitter<RailEvent> for RailView {}

impl RailView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> RailView {
        let obs = cx.observe(&vm, |this, _, cx| {
            this.refresh(cx);
            cx.notify();
        });
        let mut v = RailView {
            vm,
            folded: HashSet::new(),
            rows: Rc::new(Vec::new()),
            tree: Rc::new(RailTree::default()),
            selected: None,
            nav: RailNav::None,
            open: HashSet::new(),
            menu: None,
            renaming: None,
            _obs: obs,
        };
        v.refresh(cx);
        v
    }

    fn refresh(&mut self, cx: &App) {
        let tree = self.vm.read(cx).tree.clone();
        if Rc::ptr_eq(&tree, &self.tree) && !self.rows.is_empty() {
            return;
        }
        self.rows = Rc::new(flatten(&tree, &self.folded));
        self.tree = tree;
    }

    pub fn rows(&self) -> &[RailRow] {
        &self.rows
    }

    pub fn set_nav(&mut self, nav: RailNav, cx: &mut Context<Self>) {
        if self.nav != nav {
            self.nav = nav;
            cx.notify();
        }
    }

    pub fn set_open(&mut self, open: HashSet<String>, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            cx.notify();
        }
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
        cx.emit(RailEvent::OpenSession(id));
        cx.notify();
    }

    fn fold(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(ix) else { return };
        if row.foldable {
            let key = row.key.clone();
            toggle(&mut self.folded, &key);
            self.rows = Rc::new(flatten(&self.tree, &self.folded));
            cx.notify();
        }
    }

    fn click(&mut self, ix: usize, cx: &mut Context<Self>) {
        match self.rows.get(ix).map(|r| r.kind.clone()) {
            Some(RowKind::Session { id, .. }) if self.renaming.as_ref().is_some_and(|(r, _)| *r == id) => {}
            Some(RowKind::Session { id, .. }) => self.open(id, cx),
            Some(_) => self.fold(ix, cx),
            None => {}
        }
    }

    fn session_row(&self, row: &RailRow, base: gpui::Stateful<gpui::Div>, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let RowKind::Session { id, title, status, provider, model, age, pinned } = &row.kind else { return base.into_any_element() };
        let agent = if *provider == Provider::Codex { Icon::Codex } else { Icon::Claude };
        let model = model.clone().filter(|m| {
            let fit = SessionFit {
                avail: f32::from(session_avail(row.depth)),
                title: f32::from(kit::text_width(window, title, Type::BASE)),
                tag: f32::from(kit::tag_width(window, m)),
                gap: f32::from(Space::SM),
            };
            show_model(&fit) && !pinned
        });
        let editing = self.renaming.as_ref().filter(|(r, _)| r == id).map(|(_, i)| i.clone());
        let name: AnyElement = match editing {
            Some(input) => div().flex_1().min_w_0().child(input).into_any_element(),
            None => kit::truncate(SharedString::from(title.clone())).into_any_element(),
        };
        let menu_id = id.clone();
        base.tooltip(kit::tip(t(cx, status.key())))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_menu(&menu_id, ev.position, cx)))
            .child(kit::status_icon(*status, cx))
            .child(kit::icon(agent, Tone::Tertiary, cx))
            .child(name)
            .when(*pinned, |r| r.child(kit::icon(Icon::Pin, Tone::Accent, cx)))
            .when_some(model, |r, m| r.child(kit::tag(m, cx)))
            .child(kit::caption(age.clone().unwrap_or_default(), cx).w(Size::AGE).flex_none().text_right())
            .into_any_element()
    }

    fn render_row(&self, ix: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let row = &self.rows[ix];
        let sel = matches!(&row.kind, RowKind::Session { id, .. } if self.selected.as_deref() == Some(id));
        let mut fold = kit::fold_slot(("fold", ix)).on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.fold(ix, cx);
        }));
        if row.foldable {
            fold = fold.child(kit::icon(if row.open { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx));
        }
        let base = kit::list_row(("rail-row", ix), sel, cx).gap(Space::SM).pl(kit::indent(row.depth)).on_click(cx.listener(move |this, _, _, cx| this.click(ix, cx))).child(fold);
        match &row.kind {
            RowKind::Machine { name, count, role, reach, .. } => {
                let label = match name {
                    Some(n) => t_args(cx, "rail.peer", &[("name", n.clone()), ("count", count.to_string())]),
                    None => t_args(cx, "rail.machine", &[("os", os_name().into()), ("count", count.to_string())]),
                };
                let (tone, reach_key) = match reach {
                    MachineReach::Online => (Tone::Status(Status::Done), "reach.online"),
                    MachineReach::Stale => (Tone::Status(Status::Waiting), "reach.stale"),
                    MachineReach::Offline => (Tone::Tertiary, "reach.offline"),
                };
                base.tooltip(kit::tip(t(cx, reach_key)))
                    .child(kit::dot(tone, cx))
                    .child(kit::truncate(label))
                    .when_some(*role, |r, role| r.child(kit::tag(t(cx, role.key()), cx)))
                    .into_any_element()
            }
            RowKind::Project { name } => base.child(kit::icon(Icon::Folder, Tone::Tertiary, cx)).child(kit::truncate(SharedString::from(name.clone()))).into_any_element(),
            RowKind::Worktree { branch, count } => {
                let name: SharedString = branch.clone().map_or_else(|| t(cx, "rail.noBranch"), SharedString::from);
                base.child(kit::icon(Icon::Branch, Tone::Tertiary, cx)).child(kit::truncate(name)).child(kit::count(*count, cx)).into_any_element()
            }
            RowKind::Session { .. } => self.session_row(row, base, window, cx),
            RowKind::Agent { label, status, tool } => base
                .text_size(Type::SM)
                .tooltip(kit::tip(t(cx, status.key())))
                .child(kit::status_icon(*status, cx))
                .child(kit::icon(Icon::Agent, Tone::Tertiary, cx))
                .child(kit::truncate(SharedString::from(label.clone())))
                .when_some(tool.clone(), |r, tool| r.child(kit::tag(tool, cx)))
                .into_any_element(),
        }
    }

    fn nav_row(&self, id: &'static str, icon: Icon, key: &str, nav: RailNav, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let on = self.nav == nav && nav != RailNav::None;
        kit::list_row(id, on, cx).child(kit::icon(icon, Tone::Secondary, cx)).child(kit::truncate(t(cx, key)).text_color(Tone::Primary.color(crate::ui::theme::theme(cx))))
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let waiting = self.tree.waiting;
        div()
            .flex()
            .flex_col()
            .gap(Space::XXS)
            .child(
                kit::list_row("rail-search", false, cx)
                    .child(kit::icon(Icon::Search, Tone::Secondary, cx))
                    .child(kit::truncate(t(cx, "rail.search")))
                    .child(kit::kbd("Ctrl+K", cx))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenPalette))),
            )
            .child(
                self.nav_row("rail-inbox", Icon::Inbox, "rail.inbox", RailNav::Inbox, cx)
                    .when(waiting > 0, |r| r.child(kit::attention_badge(waiting, cx)))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenInbox))),
            )
            .child(
                self.nav_row("rail-orbit", Icon::Orbit, "rail.orbit", RailNav::Orbit, cx)
                    .child(kit::count(self.tree.session_count, cx))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenOrbit))),
            )
            .child(kit::list_row("rail-tasks", false, cx).child(kit::icon(Icon::Tasks, Tone::Secondary, cx)).child(kit::truncate(t(cx, "rail.tasks"))))
            .child(kit::menu_section(t(cx, "rail.projects"), cx))
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let vm = self.vm.read(cx);
        let waiting_first_data = matches!(vm.conn, Conn::Connecting) && !vm.received;
        if self.tree.session_count == 0 {
            if waiting_first_data {
                return kit::shimmer(5, cx).into_any_element();
            }
            return kit::empty_state(Icon::Terminal, t(cx, "rail.empty.title"), t(cx, "rail.empty.body"), cx).into_any_element();
        }
        uniform_list("rail-list", self.rows.len(), cx.processor(|this, range: Range<usize>, window, cx| range.map(|ix| this.render_row(ix, window, cx)).collect::<Vec<_>>()))
            .flex_1()
            .into_any_element()
    }
}

impl Render for RailView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = self.menu_layer(cx);
        kit::sidebar(cx)
            .id("rail")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_menu(cx)))
            .child(self.header(cx))
            .child(div().flex_1().min_h_0().flex().flex_col().child(self.body(cx)))
            .child(kit::rule(cx).my(Space::XS))
            .child(
                kit::list_row("rail-settings", false, cx)
                    .child(kit::icon(Icon::Gear, Tone::Secondary, cx))
                    .child(kit::truncate(t(cx, "rail.settings")))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenSettings))),
            )
            .child(kit::list_row("rail-help", false, cx).child(kit::icon(Icon::Help, Tone::Secondary, cx)).child(kit::truncate(t(cx, "rail.help"))))
            .children(menu)
    }
}
