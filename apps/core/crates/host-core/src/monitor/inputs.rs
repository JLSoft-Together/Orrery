use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use core_vm::derive::inbox::InboxNote;
use core_vm::derive::usage::UsageQuery;
use core_vm::frame::DerivedView;

use super::inbox_feed::InboxContext;
use super::rail_feed::RailContext;
use super::status_feed::HostStatus;
use super::tree_feed::TreeStore;
use super::zone::HostZone;
use crate::sync::lock;
use crate::term_hub::TermBoard;

pub const DIRTY_RAIL: u32 = 1;
pub const DIRTY_INBOX: u32 = 1 << 1;
pub const DIRTY_USAGE: u32 = 1 << 2;
pub const DIRTY_OBSERVE: u32 = 1 << 3;
pub const DIRTY_MENUS: u32 = 1 << 4;
pub const DIRTY_TREE: u32 = 1 << 5;
pub const DIRTY_STATUS: u32 = 1 << 6;
pub const HEADER_EVERY_MS: u64 = 60_000;

pub type Waker = Arc<dyn Fn() + Send + Sync>;

pub struct VmInputs {
    pub(crate) observers: Mutex<HashMap<DerivedView, usize>>,
    pub(crate) rail: Mutex<Option<Arc<RailContext>>>,
    pub(crate) inbox: Mutex<Arc<InboxContext>>,
    pub(crate) usage: Mutex<UsageQuery>,
    host_notes: Mutex<HashMap<String, InboxNote>>,
    pub(crate) tree: TreeStore,
    pub(crate) host: Mutex<HostStatus>,
    pub(crate) board: Arc<TermBoard>,
    pub(crate) zone: HostZone,
    pub(crate) header_every_ms: u64,
    dirty: AtomicU32,
    waker: Mutex<Option<Waker>>,
}

impl Default for VmInputs {
    fn default() -> Self {
        VmInputs::new(Arc::default(), HostZone::local(), HEADER_EVERY_MS)
    }
}

impl VmInputs {
    pub fn new(board: Arc<TermBoard>, zone: HostZone, header_every_ms: u64) -> VmInputs {
        VmInputs {
            observers: Mutex::new(HashMap::new()),
            rail: Mutex::new(None),
            inbox: Mutex::new(Arc::default()),
            usage: Mutex::new(UsageQuery::default()),
            host_notes: Mutex::new(HashMap::new()),
            tree: TreeStore::default(),
            host: Mutex::new(HostStatus::default()),
            board,
            zone,
            header_every_ms: header_every_ms.max(1),
            dirty: AtomicU32::new(0),
            waker: Mutex::new(None),
        }
    }

    pub fn mark(&self, bits: u32) {
        self.dirty.fetch_or(bits, Ordering::SeqCst);
        let w = lock(&self.waker).clone();
        if let Some(w) = w {
            w();
        }
    }

    pub fn take(&self) -> u32 {
        self.dirty.swap(0, Ordering::SeqCst)
    }

    pub fn set_waker(&self, w: Option<Waker>) {
        *lock(&self.waker) = w;
    }

    pub fn observed(&self, view: DerivedView) -> bool {
        lock(&self.observers).get(&view).is_some_and(|n| *n > 0)
    }

    pub fn observe(&self, view: DerivedView) {
        *lock(&self.observers).entry(view).or_insert(0) += 1;
        self.mark(DIRTY_OBSERVE);
    }

    pub fn unobserve(&self, view: DerivedView) {
        {
            let mut map = lock(&self.observers);
            if let Some(n) = map.get_mut(&view) {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    map.remove(&view);
                }
            }
        }
        self.mark(DIRTY_OBSERVE);
    }

    pub fn set_rail(&self, ctx: Option<RailContext>) {
        *lock(&self.rail) = ctx.map(Arc::new);
        self.mark(DIRTY_RAIL);
    }

    pub fn set_inbox(&self, mut ctx: InboxContext) {
        self.merge_notes(&mut ctx);
        *lock(&self.inbox) = Arc::new(ctx);
        self.mark(DIRTY_INBOX);
    }

    pub fn set_host_notes(&self, notes: HashMap<String, InboxNote>) {
        let old = std::mem::replace(&mut *lock(&self.host_notes), notes);
        let mut ctx = (**lock(&self.inbox)).clone();
        if let Some(map) = ctx.notes.as_mut() {
            let host = lock(&self.host_notes);
            map.retain(|k, _| !old.contains_key(k) || host.contains_key(k));
        }
        self.merge_notes(&mut ctx);
        *lock(&self.inbox) = Arc::new(ctx);
        self.mark(DIRTY_INBOX);
    }

    fn merge_notes(&self, ctx: &mut InboxContext) {
        let host = lock(&self.host_notes);
        if host.is_empty() && ctx.notes.is_none() {
            return;
        }
        let merged = ctx.notes.get_or_insert_with(HashMap::new);
        merged.retain(|k, _| !host.contains_key(k));
        merged.extend(host.iter().map(|(k, v)| (k.clone(), v.clone())));
    }

    pub fn set_host_status(&self, host: HostStatus) {
        *lock(&self.host) = host;
        self.mark(DIRTY_STATUS | DIRTY_TREE);
    }

    pub fn set_usage(&self, q: UsageQuery) {
        *lock(&self.usage) = q;
        self.mark(DIRTY_USAGE);
    }
}
