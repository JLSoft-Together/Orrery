use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use core_http::parse_client_message;
use core_vm::derive::inbox::InboxItem;
use core_vm::derive::inbox_answer::InboxAnswerPlan;
use core_vm::derive::rail_tree::fold::TreeFold;
use core_vm::derive::usage::UsageQuery;
use core_vm::frame::{Changes, DerivedView, Frame, Rev, VmSnapshot};

use super::entities::{entity_parts, EntityParts};
use super::inbox_feed::{answer_plan, terminal_of_pid, InboxContext};
use super::inputs::{VmInputs, DIRTY_MENUS, DIRTY_TREE, HEADER_EVERY_MS};
use super::status_feed::HostStatus;
use super::pump::{ObserveGuard, Pump, PumpConfig, VmFrame, VmSink};
use super::rail_feed::RailContext;
use super::zone::HostZone;
use super::Monitor;
use crate::sync::lock;
use crate::term_hub::TermBoard;

pub type VmView = DerivedView;
pub type VmFrameSink = Box<dyn Fn(VmFrame) + Send + Sync>;
pub type VmTap = Arc<dyn Fn(&VmFrame) + Send + Sync>;

struct Forward {
    sink: VmFrameSink,
    inbox: Arc<Mutex<Arc<Vec<InboxItem>>>>,
    taps: Arc<Mutex<Vec<VmTap>>>,
}

impl VmSink for Forward {
    fn on_vm_frame(&self, frame: VmFrame) {
        if let Some(items) = &frame.inbox {
            *lock(&self.inbox) = items.clone();
        }
        let taps: Vec<VmTap> = lock(&self.taps).clone();
        for tap in taps {
            tap(&frame);
        }
        (self.sink)(frame);
    }
}

pub struct VmHandle {
    inputs: Arc<VmInputs>,
    pub(super) monitor: Mutex<Option<Monitor>>,
    sink: Mutex<Option<Arc<Forward>>>,
    pump: Mutex<Option<Pump>>,
    inbox: Arc<Mutex<Arc<Vec<InboxItem>>>>,
    taps: Arc<Mutex<Vec<VmTap>>>,
    empty_rev: AtomicU64,
    focused: AtomicBool,
    visible: AtomicBool,
}

impl VmHandle {
    pub fn new(board: Arc<TermBoard>) -> VmHandle {
        VmHandle::with_inputs(Arc::new(VmInputs::new(board, HostZone::local(), HEADER_EVERY_MS)))
    }

    pub fn with_inputs(inputs: Arc<VmInputs>) -> VmHandle {
        let weak = Arc::downgrade(&inputs);
        inputs.board.on_change(Some(Arc::new(move || {
            if let Some(i) = weak.upgrade() {
                i.mark(DIRTY_MENUS);
            }
        })));
        VmHandle {
            inputs,
            monitor: Mutex::new(None),
            sink: Mutex::new(None),
            pump: Mutex::new(None),
            inbox: Arc::default(),
            taps: Arc::default(),
            empty_rev: AtomicU64::new(0),
            focused: AtomicBool::new(false),
            visible: AtomicBool::new(true),
        }
    }

    pub fn inputs(&self) -> &Arc<VmInputs> {
        &self.inputs
    }

    fn launch(&self) {
        let Some(sink) = lock(&self.sink).clone() else { return };
        let monitor = lock(&self.monitor);
        let Some(m) = monitor.as_ref() else { return };
        let old = lock(&self.pump).take();
        drop(old);
        let pump = m.pump(sink, PumpConfig { inputs: self.inputs.clone(), ..PumpConfig::default() });
        if !self.visible.load(Ordering::SeqCst) {
            pump.set_visible(false);
        }
        *lock(&self.pump) = Some(pump);
    }

    pub fn bind(&self, monitor: Option<Monitor>) {
        let unbound = monitor.is_none();
        *lock(&self.monitor) = monitor;
        if unbound {
            let old = lock(&self.pump).take();
            drop(old);
            return;
        }
        self.launch();
    }

    pub fn bound(&self) -> bool {
        lock(&self.monitor).is_some()
    }

    pub fn start(&self, sink: VmFrameSink) {
        let fwd = Arc::new(Forward { sink, inbox: self.inbox.clone(), taps: self.taps.clone() });
        *lock(&self.sink) = Some(fwd.clone());
        if self.bound() {
            self.launch();
            return;
        }
        let rev = self.empty_rev.fetch_add(1, Ordering::SeqCst);
        let frame = Frame { rev: Rev(rev), base_rev: Rev(rev), full: true, changes: Changes::default(), terminal_order: Some(Vec::new()), order_changed: false, header: None, urgent: false };
        fwd.on_vm_frame(VmFrame { frame, rail: None, tree: None, status_bar: None, inbox: None, usage: None, snapshot: Arc::default() });
    }

    pub fn add_tap(&self, tap: VmTap) {
        lock(&self.taps).push(tap);
        if lock(&self.sink).is_none() {
            let fwd = Arc::new(Forward { sink: Box::new(|_| {}), inbox: self.inbox.clone(), taps: self.taps.clone() });
            *lock(&self.sink) = Some(fwd);
            if self.bound() {
                self.launch();
            }
        }
    }

    pub fn stop(&self) {
        let old = lock(&self.pump).take();
        drop(old);
        lock(&self.sink).take();
    }

    pub fn running(&self) -> bool {
        lock(&self.pump).is_some()
    }

    pub fn set_focus(&self, on: bool) {
        self.focused.store(on, Ordering::SeqCst);
    }

    pub fn set_visible(&self, on: bool) {
        self.visible.store(on, Ordering::SeqCst);
        if let Some(p) = lock(&self.pump).as_ref() {
            p.set_visible(on);
        }
    }

    pub fn focused(&self) -> bool {
        self.focused.load(Ordering::SeqCst)
    }

    pub fn visible(&self) -> bool {
        self.visible.load(Ordering::SeqCst)
    }

    pub fn focus_session(&self, terminal: Option<&str>, agent: Option<&str>) {
        if let Some(p) = lock(&self.pump).as_ref() {
            p.set_focus(terminal, agent);
        }
    }

    pub fn observe(&self, view: VmView) -> ObserveGuard {
        ObserveGuard::new(self.inputs.clone(), view)
    }

    pub fn send(&self, json: &str) -> Result<(), String> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(|_| "invalid".to_owned())?;
        let msg = parse_client_message(&value).ok_or_else(|| "invalid".to_owned())?;
        let pump = lock(&self.pump);
        let p = pump.as_ref().ok_or_else(|| "offline".to_owned())?;
        p.send(msg).map_err(|e| e.to_string())
    }

    pub fn snapshot(&self) -> Arc<VmSnapshot> {
        lock(&self.pump).as_ref().map(Pump::snapshot).unwrap_or_default()
    }

    pub fn terminals_json(&self, ids: &[String]) -> Vec<String> {
        let snap = self.snapshot();
        ids.iter().filter_map(|id| snap.state.terminals.get(id)).filter_map(|t| serde_json::to_string(t.as_ref()).ok()).collect()
    }

    pub fn entities(&self) -> Option<EntityParts> {
        entity_parts(&self.snapshot(), &Changes::default(), true)
    }

    pub fn terminal_of_pid(&self, pid: u32) -> Option<String> {
        terminal_of_pid(&self.snapshot().state, pid)
    }

    pub fn set_rail_context(&self, ctx: Option<RailContext>) {
        self.inputs.set_rail(ctx);
    }

    pub fn bind_tree_prefs(&self, prefs: Arc<core_prefs::Prefs>) {
        self.inputs.tree.bind(prefs);
        self.inputs.mark(DIRTY_TREE);
    }

    pub fn tree_fold(&self) -> TreeFold {
        self.inputs.tree.fold()
    }

    pub fn set_tree_folded(&self, id: &str, folded: bool, default_folded: bool) {
        self.inputs.tree.edit(|f| f.set(id, folded, default_folded));
        self.inputs.mark(DIRTY_TREE);
    }

    pub fn toggle_tree_node(&self, id: &str, default_folded: bool) -> bool {
        let mut now = false;
        self.inputs.tree.edit(|f| now = f.toggle(id, default_folded));
        self.inputs.mark(DIRTY_TREE);
        now
    }

    pub fn set_tree_scroll(&self, top: f64) {
        self.inputs.tree.edit(|f| f.set_scroll(top));
    }

    pub fn set_host_status(&self, host: HostStatus) {
        self.inputs.set_host_status(host);
    }

    pub fn set_inbox_context(&self, ctx: InboxContext) {
        self.inputs.set_inbox(ctx);
    }

    pub fn set_usage_query(&self, q: UsageQuery) {
        self.inputs.set_usage(q);
    }

    pub fn set_rail_context_json(&self, json: Option<&str>) -> Result<(), String> {
        let ctx = json.map(RailContext::parse).transpose()?;
        self.inputs.set_rail(ctx);
        Ok(())
    }

    pub fn set_inbox_context_json(&self, json: &str) -> Result<(), String> {
        self.inputs.set_inbox(InboxContext::parse(json)?);
        Ok(())
    }

    pub fn set_usage_query_json(&self, json: &str) -> Result<(), String> {
        self.inputs.set_usage(usage_query(json)?);
        Ok(())
    }

    pub fn inbox(&self) -> Arc<Vec<InboxItem>> {
        lock(&self.inbox).clone()
    }

    pub fn answer_plan(&self, item_id: &str) -> Option<InboxAnswerPlan> {
        let items = self.inbox();
        let item = items.iter().find(|i| i.id == item_id)?;
        let pane = item.pane_key.as_deref().and_then(|k| self.inputs.board.pane(k));
        answer_plan(item, pane.as_ref())
    }
}

pub fn usage_query(json: &str) -> Result<UsageQuery, String> {
    let over: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("usage query: {e}"))?;
    let mut base = serde_json::to_value(UsageQuery::default()).map_err(|e| e.to_string())?;
    if let (Some(b), Some(o)) = (base.as_object_mut(), over.as_object()) {
        for (k, v) in o {
            b.insert(k.clone(), v.clone());
        }
    }
    serde_json::from_value(base).map_err(|e| format!("usage query: {e}"))
}

impl Drop for VmHandle {
    fn drop(&mut self) {
        self.inputs.board.on_change(None);
    }
}
