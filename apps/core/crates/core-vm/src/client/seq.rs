use core_store::{MonitorEvent, ServerMessage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accept {
    Apply { immediate: bool },
    Drop,
    Resync,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeqGate {
    last_seq: i64,
    awaiting_resync: bool,
}

impl Default for SeqGate {
    fn default() -> Self {
        SeqGate { last_seq: -1, awaiting_resync: false }
    }
}

impl SeqGate {
    pub fn last_seq(&self) -> i64 {
        self.last_seq
    }

    pub fn awaiting_resync(&self) -> bool {
        self.awaiting_resync
    }

    pub fn reset(&mut self) {
        *self = SeqGate::default();
    }

    pub fn accept(&mut self, m: &ServerMessage) -> Accept {
        if m.direct == Some(true) {
            return Accept::Apply { immediate: true };
        }
        let is_snapshot = matches!(m.events.first(), Some(MonitorEvent::Snapshot(_)));
        if !is_snapshot && self.last_seq >= 0 && m.seq != self.last_seq + 1 {
            if m.seq > self.last_seq + 1 && !self.awaiting_resync {
                self.awaiting_resync = true;
                return Accept::Resync;
            }
            return Accept::Drop;
        }
        if is_snapshot {
            self.awaiting_resync = false;
        }
        self.last_seq = m.seq;
        Accept::Apply { immediate: is_snapshot }
    }

    pub fn lost(&mut self) -> bool {
        if self.awaiting_resync {
            return false;
        }
        self.awaiting_resync = true;
        true
    }
}
