use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use core_vm::derive::usage::UsageQuery;
use core_vm::frame::DerivedView;

use super::inbox_feed::InboxContext;
use super::rail_feed::RailContext;
use super::zone::HostZone;
use crate::sync::lock;
use crate::term_hub::TermBoard;

pub const DIRTY_RAIL: u32 = 1;
pub const DIRTY_INBOX: u32 = 1 << 1;
pub const DIRTY_USAGE: u32 = 1 << 2;
pub const DIRTY_OBSERVE: u32 = 1 << 3;
pub const DIRTY_MENUS: u32 = 1 << 4;
pub const HEADER_EVERY_MS: u64 = 60_000;

pub type Waker = Arc<dyn Fn() + Send + Sync>;

pub struct VmInputs {
    pub(crate) observers: Mutex<HashMap<DerivedView, usize>>,
    pub(crate) rail: Mutex<Option<Arc<RailContext>>>,
    pub(crate) inbox: Mutex<Arc<InboxContext>>,
    pub(crate) usage: Mutex<UsageQuery>,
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

    pub fn set_inbox(&self, ctx: InboxContext) {
        *lock(&self.inbox) = Arc::new(ctx);
        self.mark(DIRTY_INBOX);
    }

    pub fn set_usage(&self, q: UsageQuery) {
        *lock(&self.usage) = q;
        self.mark(DIRTY_USAGE);
    }
}
