mod derived;
mod entities;
mod inbox_feed;
mod inputs;
mod pump;
mod rail_feed;
mod source;
mod status_feed;
mod tree_feed;
mod turns;
mod vm;
mod zone;
#[cfg(test)]
mod entities_tests;
#[cfg(test)]
mod pump_tests;
#[cfg(test)]
mod vm_tests;

use std::sync::Arc;

use core_serve::{TapError, TapGuard, TrustedTap};
pub use derived::DerivedOut;
pub use entities::{entity_parts, EntityParts, HistoryParts};
pub use inbox_feed::{answer_menu, answer_plan, build_inbox, idle_item, is_idle_item, menu_kind, terminal_of_pid, InboxContext};
pub use inputs::{VmInputs, HEADER_EVERY_MS};
pub use pump::{ObserveGuard, Pump, PumpConfig, VmFrame, VmSink, CHANNEL_CAPACITY};
pub use rail_feed::{probe_facts, RailCheckoutHead, RailContext, RailFeed, RailFrame, RailHead};
pub use vm::{VmFrameSink, VmHandle, VmTap, VmView};
pub use zone::{local_offset_min, HostZone};

pub use core_vm::derive::header::{HeaderSlice, LimitKey, LimitLevel, LimitRisk, WorstLimit};
pub use core_vm::derive::inbox::{inbox_group_of, InboxGroup, InboxItem, InboxNote, InboxReason, NoteLevel};
pub use core_vm::derive::inbox_answer::{InboxAnswerOption, InboxAnswerPlan};
pub use core_vm::derive::rail::{PeerDir, PeerKind, RailDelta, RailGroup, RailGroupProject, RailItem, RailPeer, RailRow, RailState, RowKind, RunBadge};
pub use core_vm::derive::usage::{Aggregate, DayRow, GroupRow, OriginFilter, PreviousWindow, ProjectRow, SeriesKey, SeriesValues, UsageMetric, UsageQuery, UsageRange, UsageView};
pub use core_vm::frame::{Changes, DerivedView, Rev, SliceMask, VmSnapshot};
pub use status_feed::HostStatus;
pub use core_vm::derive::rail_tree::fold::TreeFold;
pub use core_vm::derive::rail_tree::{AppPage, RailTree, TreeKind, TreeNode};
pub use core_vm::derive::statusbar::{Cell, CellId, Metric, UpdateInfo};
pub use source::{Listener, PumpSource, VmError};
use core_store::model::TerminalStatus;
use serde_json::Value;

use crate::core::HostCore;
use crate::serve::Serve;
use crate::sync::lock;

pub struct Monitor {
    tap: TrustedTap,
}

impl Monitor {
    pub fn attach(&self, f: impl Fn(Arc<str>) + Send + Sync + 'static) -> (String, TapGuard) {
        self.tap.attach(f)
    }

    pub fn send(&self, msg: Value, reply: impl Fn(Arc<str>) + Send + Sync + 'static) -> Result<Option<String>, TapError> {
        self.tap.send(msg, reply)
    }

    pub fn turn_of(&self, id: &str) -> Option<(TerminalStatus, Option<String>)> {
        self.tap.turn_of(id)
    }

    pub fn snapshot(&self) -> String {
        self.tap.snapshot()
    }

    pub fn pump(&self, sink: Arc<dyn VmSink>, config: PumpConfig) -> Pump {
        Pump::start(self.tap.clone(), sink, config)
    }
}

impl HostCore {
    pub fn monitor(&self) -> Option<Monitor> {
        lock(&self.serve).as_ref().and_then(Serve::trusted).map(|tap| Monitor { tap })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_serve_means_no_monitor() {
        let (core, dir) = crate::testing::temp_core("monitor");
        assert!(core.monitor().is_none());
        assert!(core.serve_tap().is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
