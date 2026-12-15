use super::remote::{PaneHost, PaneOpen};
use super::session::{RemotePty, TermFeed};
use crate::vm::core_source::CoreSlot;
use host_core::facade::{TermEvent, TermOpen, TermPane, TermSink};
use std::sync::Arc;
use std::time::Duration;

pub const READY_WAIT: Duration = Duration::from_secs(8);

pub struct HubHost {
    slot: Arc<CoreSlot>,
}

impl HubHost {
    pub fn new(slot: Arc<CoreSlot>) -> HubHost {
        HubHost { slot }
    }
}

pub fn term_open(what: &PaneOpen) -> TermOpen {
    match what {
        PaneOpen::Attach(id) => TermOpen::Attach { id: id.clone(), view: false },
        PaneOpen::Shell(cwd) => TermOpen::Shell { cwd: cwd.clone() },
    }
}

pub fn sink(feed: TermFeed) -> TermSink {
    Arc::new(move |ev| match ev {
        TermEvent::Data(bytes) => feed.data(&bytes),
        TermEvent::Exit { .. } | TermEvent::Gone | TermEvent::Closed => feed.end(),
        TermEvent::Error(e) => eprintln!("orrery-win: term hub: {e}"),
        TermEvent::Ready { .. } => {}
    })
}

struct HubPane {
    pane: TermPane,
    kill: bool,
}

impl RemotePty for HubPane {
    fn input(&self, data: &[u8]) -> bool {
        self.pane.input(data)
    }

    fn resize(&self, cols: u16, rows: u16) {
        self.pane.resize(cols, rows);
    }

    fn close(&self) {
        if self.kill { self.pane.kill() } else { self.pane.detach() }
    }
}

impl PaneHost for HubHost {
    fn owner(&self, pids: &[u32]) -> Option<String> {
        let hub = self.slot.wait_hub(READY_WAIT)?;
        let owners = hub.owners(pids);
        pids.iter().find_map(|p| owners.get(p).cloned())
    }

    fn open(&self, what: &PaneOpen, cols: u16, rows: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        let hub = self.slot.wait_hub(READY_WAIT).ok_or_else(|| "core not ready".to_owned())?;
        let pane = hub.open(&term_open(what), cols, rows, sink(feed))?;
        Ok(Box::new(HubPane { pane, kill: matches!(what, PaneOpen::Shell(_)) }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shells_spawn_and_sessions_attach_as_owner() {
        assert_eq!(term_open(&PaneOpen::Attach("p1".into())), TermOpen::Attach { id: "p1".into(), view: false });
        assert_eq!(term_open(&PaneOpen::Shell(Some("/tmp".into()))), TermOpen::Shell { cwd: Some("/tmp".into()) });
        let (tx, rx) = async_channel::bounded(4);
        let feed = TermFeed::new(20, 4, tx);
        let s = sink(feed);
        s(TermEvent::Data(b"hi".to_vec()));
        assert!(rx.try_recv().is_ok());
        s(TermEvent::Gone);
        assert!(rx.try_recv().is_ok());
    }

    #[test]
    fn a_slot_without_core_never_blocks_long() {
        let host = HubHost::new(CoreSlot::new());
        host.slot.shutdown();
        let t = std::time::Instant::now();
        assert!(host.owner(&[1]).is_none());
        assert!(host.open(&PaneOpen::Shell(None), 80, 24, TermFeed::new(80, 24, async_channel::bounded(1).0)).is_err());
        assert!(t.elapsed() < Duration::from_secs(1));
    }
}
