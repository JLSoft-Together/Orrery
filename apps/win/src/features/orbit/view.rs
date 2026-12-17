use super::board_model::{self, BoardView};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::board::{Board, BoardColumn, CommandRow, board, running_commands};
use crate::vm::machines::SessionRef;
use crate::vm::model::VmModel;
use crate::vm::orbit::{OrbitFilter, OrbitSession, StatusFilter, build_sessions, counts_by_filter, machines_of};
use crate::vm::orbit_detail::{SessionDetail, detail};
use crate::vm::orbit_lanes::{Lane, OrbitRow, lanes, rows};
use crate::vm::prefs_store;
use crate::vm::tree::Provider;
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Point, Subscription};
use jiff::tz::TimeZone;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum OrbitEvent {
    OpenSession(SessionRef),
    ViewDiff(SessionRef),
    TurnReview { session: SessionRef, root: String, before: String, after: String },
    ExitCompact,
    OpenWorkspace,
}

#[derive(Default)]
pub struct OrbitData {
    pub sessions: Vec<OrbitSession>,
    pub lanes: Vec<Lane>,
    pub rows: Vec<OrbitRow>,
    pub counts: HashMap<StatusFilter, usize>,
    pub board: Board,
    pub bview: BoardView,
    pub commands: Vec<CommandRow>,
    pub snoozed: HashSet<SessionRef>,
}

pub struct OrbitView {
    pub(super) vm: Entity<VmModel>,
    pub(super) data: Rc<OrbitData>,
    pub(super) filter: OrbitFilter,
    pub(super) toggled: HashSet<String>,
    pub(super) selected: Option<SessionRef>,
    pub(super) detail: Option<Rc<SessionDetail>>,
    pub(super) search: Entity<TextInput>,
    pub(super) menu: Option<(SessionRef, Point<Pixels>)>,
    pub(super) tz: TimeZone,
    pub(super) focus: FocusHandle,
    pub(super) board_mode: bool,
    pub(super) board_compact: bool,
    pub(super) commands_open: bool,
    pub(super) compact: bool,
    pub(super) open_columns: HashSet<BoardColumn>,
    pub(super) ui: super::board_state::BoardUi,
    refreshes: usize,
    _subs: Vec<Subscription>,
}

impl EventEmitter<OrbitEvent> for OrbitView {}

impl Focusable for OrbitView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl OrbitView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> OrbitView {
        let search = cx.new(|cx| TextInput::new(t(cx, "orbit.search"), Some(Icon::Search), cx));
        let subs = vec![
            cx.observe(&vm, |this, _, cx| this.refresh(cx)),
            cx.subscribe(&search, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Changed(q) => {
                    this.filter.query.clone_from(q);
                    this.relayout(cx);
                }
            }),
        ];
        let (board_mode, board_compact, commands_open) = prefs_store::try_get(cx).map_or((false, false, true), |p| (p.orbit_board, p.board_compact, p.commands_open));
        let mut v = OrbitView {
            vm,
            data: Rc::new(OrbitData::default()),
            filter: OrbitFilter::default(),
            toggled: HashSet::new(),
            selected: None,
            detail: None,
            search,
            menu: None,
            tz: TimeZone::system(),
            focus: cx.focus_handle(),
            board_mode,
            board_compact,
            commands_open,
            compact: false,
            open_columns: HashSet::new(),
            ui: Default::default(),
            refreshes: 0,
            _subs: subs,
        };
        v.refresh(cx);
        v
    }

    pub fn data(&self) -> &OrbitData {
        &self.data
    }

    pub fn filter(&self) -> &OrbitFilter {
        &self.filter
    }

    pub fn selected(&self) -> Option<&SessionRef> {
        self.selected.as_ref()
    }

    pub fn detail(&self) -> Option<&SessionDetail> {
        self.detail.as_deref()
    }

    pub fn refresh_count(&self) -> usize {
        self.refreshes
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refreshes += 1;
        let now = jiff::Timestamp::now();
        let vm = self.vm.read(cx);
        let pinned: HashSet<String> = vm.pinned.iter().cloned().collect();
        let machines = machines_of(&vm.local, &vm.state, &vm.peers);
        let mut sessions = build_sessions(&machines, &pinned, now);
        for s in sessions.iter_mut().filter(|s| s.note.is_none() && s.is_local()) {
            s.note = vm.local_notes.get(&s.id).cloned();
        }
        let snoozed: HashSet<SessionRef> = sessions.iter().filter(|s| s.is_local() && vm.is_snoozed(&s.id)).map(|s| SessionRef::new(&s.machine, &s.id)).collect();
        let counts = counts_by_filter(&sessions);
        let lanes = lanes(&sessions, &self.filter);
        let rows = rows(&sessions, &lanes, &self.toggled);
        let commands = running_commands(&machines, now);
        self.detail = self.selected.as_ref().and_then(|r| vm.state_for(r).map(|s| Rc::new(detail(s, &r.id, now, &self.tz))));
        let (board, bview) = self.compose_board(&sessions, &snoozed, now);
        self.data = Rc::new(OrbitData { sessions, lanes, rows, counts, board, bview, commands, snoozed });
        self.prune_edit();
        cx.notify();
    }

    fn compose_board(&self, sessions: &[OrbitSession], snoozed: &HashSet<SessionRef>, now: jiff::Timestamp) -> (Board, BoardView) {
        let mut board = board(sessions, &self.filter, snoozed);
        let project = self.ui.project_for(self.ui.group_by, sessions);
        board_model::apply_project(&mut board, sessions, project.as_deref());
        board_model::apply_freeze(&mut board, sessions, &self.ui.frozen);
        let offset = self.tz.to_offset(now).seconds() / 60;
        let bview = board_model::compose(sessions, &self.filter, &board, self.ui.group_by, now, offset, &self.ui.frozen);
        (board, bview)
    }

    pub(super) fn update_detail(&mut self, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now();
        let vm = self.vm.read(cx);
        self.detail = self.selected.as_ref().and_then(|r| vm.state_for(r).map(|s| Rc::new(detail(s, &r.id, now, &self.tz))));
    }

    pub(super) fn relayout(&mut self, cx: &mut Context<Self>) {
        let d = self.data.clone();
        let lanes = lanes(&d.sessions, &self.filter);
        let rows = rows(&d.sessions, &lanes, &self.toggled);
        let (board, bview) = self.compose_board(&d.sessions, &d.snoozed, jiff::Timestamp::now());
        self.data = Rc::new(OrbitData { sessions: d.sessions.clone(), lanes, rows, counts: d.counts.clone(), board, bview, commands: d.commands.clone(), snoozed: d.snoozed.clone() });
        self.prune_edit();
        cx.notify();
    }

    pub fn board_mode(&self) -> bool {
        self.board_mode || self.compact
    }

    pub fn set_board_mode(&mut self, on: bool, cx: &mut Context<Self>) {
        self.board_mode = on;
        self.reset_hover();
        prefs_store::update(cx, |p| p.orbit_board = on);
        cx.notify();
    }

    pub fn toggle_board_compact(&mut self, cx: &mut Context<Self>) {
        self.board_compact = !self.board_compact;
        self.reset_hover();
        let on = self.board_compact;
        prefs_store::update(cx, |p| p.board_compact = on);
        cx.notify();
    }

    pub fn commands_open(&self) -> bool {
        self.commands_open
    }

    pub fn toggle_commands(&mut self, cx: &mut Context<Self>) {
        self.commands_open = !self.commands_open;
        let on = self.commands_open;
        prefs_store::update(cx, |p| p.commands_open = on);
        cx.notify();
    }

    pub fn set_compact(&mut self, on: bool, cx: &mut Context<Self>) {
        self.compact = on;
        self.reset_hover();
        cx.notify();
    }

    pub fn toggle_column(&mut self, c: BoardColumn, cx: &mut Context<Self>) {
        if !self.open_columns.remove(&c) {
            self.open_columns.insert(c);
        }
        cx.notify();
    }

    pub fn column_ids(&self, c: BoardColumn) -> Vec<&str> {
        self.data.board.column(c).iter().map(|&i| self.data.sessions[i].id.as_str()).collect()
    }

    pub fn set_status_filter(&mut self, f: StatusFilter, cx: &mut Context<Self>) {
        self.filter.status = f;
        self.relayout(cx);
    }

    pub fn set_provider(&mut self, p: Option<Provider>, cx: &mut Context<Self>) {
        self.filter.provider = p;
        self.relayout(cx);
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        self.search.update(cx, |i, cx| i.set_text(q, cx));
        self.filter.query = q.to_owned();
        self.relayout(cx);
    }

    pub fn toggle_agents(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.toggled.remove(id) {
            self.toggled.insert(id.to_owned());
        }
        self.relayout(cx);
    }

    pub fn select(&mut self, r: Option<SessionRef>, cx: &mut Context<Self>) {
        self.selected = r;
        self.menu = None;
        self.refresh(cx);
    }

    pub fn select_id(&mut self, id: &str, cx: &mut Context<Self>) {
        let r = self.data.sessions.iter().find(|s| s.id == id).map(|s| SessionRef::new(&s.machine, &s.id));
        self.select(r, cx);
    }

    pub fn selected_session(&self) -> Option<&OrbitSession> {
        let r = self.selected.as_ref()?;
        self.data.sessions.iter().find(|s| s.id == r.id && s.machine == r.machine)
    }

    pub(super) fn session_at(&self, r: &SessionRef) -> Option<&OrbitSession> {
        self.data.sessions.iter().find(|s| s.id == r.id && s.machine == r.machine)
    }

    pub fn open_menu(&mut self, r: SessionRef, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = Some((r, at));
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        let had = self.menu.take().is_some() | self.ui.subagents.take().is_some() | self.ui.project_menu.take().is_some();
        if had {
            cx.notify();
        }
    }

    pub fn open_pane(&mut self, r: &SessionRef, cx: &mut Context<Self>) {
        self.menu = None;
        if !r.is_local() {
            let msg = t(cx, "card.remoteUnavailable");
            self.flash(msg, true, cx);
            return;
        }
        cx.emit(OrbitEvent::OpenSession(r.clone()));
    }

    pub fn view_diff(&mut self, r: &SessionRef, cx: &mut Context<Self>) {
        self.menu = None;
        if !r.is_local() {
            let msg = t(cx, "card.remoteUnavailable");
            self.flash(msg, true, cx);
            return;
        }
        cx.emit(OrbitEvent::ViewDiff(r.clone()));
    }

    pub fn toggle_pin(&mut self, id: &str, cx: &mut Context<Self>) {
        self.toggle_pin_of(&SessionRef::new(crate::vm::machines::LOCAL_ID, id), cx);
    }

    pub fn toggle_pin_of(&mut self, r: &SessionRef, cx: &mut Context<Self>) {
        self.menu = None;
        let r = r.clone();
        self.vm.update(cx, |m, cx| m.toggle_pin_of(&r, cx));
    }
}
