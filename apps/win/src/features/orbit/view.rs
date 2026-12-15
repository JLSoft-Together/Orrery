use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::machines::SessionRef;
use crate::vm::model::VmModel;
use crate::vm::orbit::{OrbitFilter, OrbitSession, StatusFilter, build_sessions, counts_by_filter, machines_of};
use crate::vm::orbit_detail::{SessionDetail, detail};
use crate::vm::orbit_lanes::{Lane, OrbitRow, lanes, rows};
use crate::vm::tree::Provider;
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Point, Subscription};
use jiff::tz::TimeZone;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum OrbitEvent {
    OpenSession(String),
    ViewDiff(String),
}

#[derive(Default)]
pub struct OrbitData {
    pub sessions: Vec<OrbitSession>,
    pub lanes: Vec<Lane>,
    pub rows: Vec<OrbitRow>,
    pub counts: HashMap<StatusFilter, usize>,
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
        let sessions = build_sessions(&machines_of(&vm.local, &vm.state, &vm.peers), &pinned, now);
        let counts = counts_by_filter(&sessions);
        let lanes = lanes(&sessions, &self.filter);
        let rows = rows(&sessions, &lanes, &self.toggled);
        self.detail = self.selected.as_ref().and_then(|r| vm.state_of(&r.id).filter(|(m, _)| m.id == r.machine).map(|(_, s)| Rc::new(detail(s, &r.id, now, &self.tz))));
        self.data = Rc::new(OrbitData { sessions, lanes, rows, counts });
        cx.notify();
    }

    pub(super) fn relayout(&mut self, cx: &mut Context<Self>) {
        let d = &self.data;
        let lanes = lanes(&d.sessions, &self.filter);
        let rows = rows(&d.sessions, &lanes, &self.toggled);
        self.data = Rc::new(OrbitData { sessions: d.sessions.clone(), lanes, rows, counts: d.counts.clone() });
        cx.notify();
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
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    pub fn open_pane(&mut self, id: &str, cx: &mut Context<Self>) {
        self.menu = None;
        cx.emit(OrbitEvent::OpenSession(id.to_owned()));
    }

    pub fn view_diff(&mut self, id: &str, cx: &mut Context<Self>) {
        self.menu = None;
        cx.emit(OrbitEvent::ViewDiff(id.to_owned()));
    }

    pub fn toggle_pin(&mut self, id: &str, cx: &mut Context<Self>) {
        self.menu = None;
        let id = id.to_owned();
        self.vm.update(cx, |m, cx| m.toggle_pin(&id, cx));
    }
}
