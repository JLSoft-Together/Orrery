use super::board_turn::{FETCH_DEADLINE, Fetch, HOVER_HOLD_MS, Peek, Reveal, TurnKey, eligible, fetch_last_turn, mark_of, reveal_of, since_ms};
use super::view::{OrbitEvent, OrbitView};
use crate::vm::channels;
use crate::vm::machines::SessionRef;
use gpui::{AppContext as _, App, Context};
use std::time::{Duration, Instant};

struct Target {
    key: TurnKey,
    cwd: String,
    since: Option<i64>,
}

impl OrbitView {
    fn turn_target(&self, r: &SessionRef, cx: &App) -> Option<Target> {
        let s = self.session_at(r)?;
        if !eligible(r.is_local(), s.status, &s.project_path) {
            return None;
        }
        let t = self.vm.read(cx).state_for(r)?.terminal(&s.id)?;
        let mark = mark_of(t.status_since.as_deref(), t.last_activity_at.as_deref());
        Some(Target { since: since_ms(&mark), key: TurnKey::new(&r.machine, &r.id, &mark), cwd: s.project_path.clone() })
    }

    fn peek_active(&self) -> bool {
        self.board_mode() && !self.board_compact
    }

    pub fn card_reveal(&self, r: &SessionRef, cx: &App) -> Reveal {
        let Some(s) = self.session_at(r) else { return Reveal::Normal };
        let target = self.turn_target(r, cx);
        let peek = target.as_ref().map_or(Peek::Pending, |t| self.ui.turn.peek(&t.key));
        reveal_of(s.branch.as_deref(), target.is_some(), peek)
    }

    pub fn is_revealed(&self, r: &SessionRef) -> bool {
        self.ui.hover_card.as_ref() == Some(r) || self.selected.as_ref() == Some(r)
    }

    pub(super) fn reset_hover(&mut self) {
        self.ui.hover_card = None;
        self.ui.hold.cancel();
    }

    pub fn card_hover(&mut self, r: SessionRef, on: bool, cx: &mut Context<Self>) {
        if on {
            if self.ui.hover_card.as_ref() == Some(&r) {
                return;
            }
            self.ui.hover_card = Some(r.clone());
            self.arm_turn(r, cx);
            cx.notify();
            return;
        }
        if self.ui.hover_card.as_ref() != Some(&r) {
            return;
        }
        self.reset_hover();
        if let Some(sel) = self.selected.clone() {
            self.arm_turn(sel, cx);
        }
        cx.notify();
    }

    pub(super) fn arm_turn(&mut self, r: SessionRef, cx: &mut Context<Self>) {
        self.ui.hold.cancel();
        if !self.peek_active() {
            return;
        }
        let Some(target) = self.turn_target(&r, cx) else { return };
        if !self.ui.turn.wants(&target.key, Instant::now()) {
            return;
        }
        self.ui.hold.set(cx, Duration::from_millis(HOVER_HOLD_MS), move |this, cx| this.start_turn(&r, cx));
    }

    fn start_turn(&mut self, r: &SessionRef, cx: &mut Context<Self>) {
        if !self.peek_active() {
            return;
        }
        let Some(Target { key, cwd, since }) = self.turn_target(r, cx) else { return };
        let Some(seq) = self.ui.turn.begin(key, Instant::now()) else { return };
        let hub = channels::hub(cx);
        let id = r.id.clone();
        let task = cx.background_spawn(async move { fetch_last_turn(&*hub, &cwd, &id, since) });
        cx.spawn(async move |this, cx| {
            let fetch = task.await;
            let _ = this.update(cx, |v, cx| v.turn_done(seq, fetch, cx));
        })
        .detach();
        self.ui.deadline.set(cx, FETCH_DEADLINE, move |this, cx| this.turn_timeout(seq, cx));
    }

    fn turn_done(&mut self, seq: u64, fetch: Fetch, cx: &mut Context<Self>) {
        if !self.ui.turn.finish(seq, fetch, Instant::now()) {
            return;
        }
        self.ui.deadline.cancel();
        self.turn_next(cx);
    }

    fn turn_timeout(&mut self, seq: u64, cx: &mut Context<Self>) {
        if self.ui.turn.expire(seq, Instant::now()) {
            self.turn_next(cx);
        }
    }

    fn turn_next(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let next = self.ui.hover_card.clone().or_else(|| self.selected.clone());
        if let Some(r) = next {
            self.start_turn(&r, cx);
        }
    }

    pub fn open_turn_review(&mut self, r: &SessionRef, cx: &mut Context<Self>) {
        self.menu = None;
        let Some(target) = self.turn_target(r, cx) else { return };
        let Peek::Found(t) = self.ui.turn.peek(&target.key) else { return };
        let ev = OrbitEvent::TurnReview { session: r.clone(), root: t.pair.root.clone(), before: t.pair.before.clone(), after: t.pair.after.clone() };
        cx.emit(ev);
    }
}
