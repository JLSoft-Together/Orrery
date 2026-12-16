pub const DEBOUNCE_MS: f64 = 150.0;
pub const MAX_WAIT_MS: f64 = 1000.0;
pub const MIN_INTERVAL_MS: f64 = 1000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerKind {
    Watch,
    Focus,
    Shown,
    Refresh,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SchedulerAction {
    CancelTimer,
    ArmTimer(f64),
    StartRead,
}

#[derive(Debug, Clone, Copy)]
struct Pending {
    first: f64,
    last: f64,
    immediate: bool,
}

#[derive(Debug, Clone)]
pub struct ChangesScheduler {
    active: bool,
    pending: Option<Pending>,
    timer: bool,
    in_flight: bool,
    last_start: f64,
    last_end: f64,
    last_duration: f64,
}

impl Default for ChangesScheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl ChangesScheduler {
    pub fn new() -> Self {
        Self { active: false, pending: None, timer: false, in_flight: false, last_start: f64::NEG_INFINITY, last_end: f64::NEG_INFINITY, last_duration: 0.0 }
    }

    fn cancel(&mut self, out: &mut Vec<SchedulerAction>) {
        if self.timer {
            out.push(SchedulerAction::CancelTimer);
        }
        self.timer = false;
    }

    fn start(&mut self, now: f64, out: &mut Vec<SchedulerAction>) {
        self.pending = None;
        self.in_flight = true;
        self.last_start = now;
        out.push(SchedulerAction::StartRead);
    }

    fn schedule(&mut self, now: f64, out: &mut Vec<SchedulerAction>) {
        let Some(p) = self.pending else { return };
        if !self.active || self.in_flight {
            return;
        }
        self.cancel(out);
        let mut due = now;
        if !p.immediate {
            due = (p.last + DEBOUNCE_MS).min(p.first + MAX_WAIT_MS);
            due = due.max(self.last_start + MIN_INTERVAL_MS).max(self.last_end + self.last_duration);
        }
        if due <= now {
            return self.start(now, out);
        }
        self.timer = true;
        out.push(SchedulerAction::ArmTimer(due - now));
    }

    pub fn trigger(&mut self, kind: TriggerKind, now: f64) -> Vec<SchedulerAction> {
        let mut out = Vec::new();
        self.trigger_into(kind, now, &mut out);
        out
    }

    fn trigger_into(&mut self, kind: TriggerKind, now: f64, out: &mut Vec<SchedulerAction>) {
        if !self.active {
            return;
        }
        let immediate = kind != TriggerKind::Watch;
        match &mut self.pending {
            None => self.pending = Some(Pending { first: now, last: now, immediate }),
            Some(p) => {
                p.last = now;
                p.immediate = p.immediate || immediate;
            }
        }
        self.schedule(now, out);
    }

    pub fn set_active(&mut self, next: bool, now: f64) -> Vec<SchedulerAction> {
        let mut out = Vec::new();
        if next == self.active {
            return out;
        }
        self.active = next;
        if next {
            self.trigger_into(TriggerKind::Shown, now, &mut out);
        } else {
            self.cancel(&mut out);
            self.pending = None;
        }
        out
    }

    pub fn timer_fired(&mut self, now: f64) -> Vec<SchedulerAction> {
        let mut out = Vec::new();
        self.timer = false;
        self.schedule(now, &mut out);
        out
    }

    pub fn read_settled(&mut self, now: f64) -> Vec<SchedulerAction> {
        let mut out = Vec::new();
        self.last_end = now;
        self.last_duration = now - self.last_start;
        self.in_flight = false;
        self.schedule(now, &mut out);
        out
    }

    pub fn dispose(&mut self) -> Vec<SchedulerAction> {
        let mut out = Vec::new();
        self.active = false;
        self.cancel(&mut out);
        self.pending = None;
        out
    }
}
