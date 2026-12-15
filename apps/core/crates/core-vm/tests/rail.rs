use core_vm::derive::rail::{group_state, RailState::*};
use core_vm::derive::rail_peek::{PeekCloseReason, PeekCtl, PeekEvent, PeekVia, PEEK_DELAY_MS, PEEK_GRACE_MS};
use core_vm::text::{mask_email, mask_text, mask_token, mask_user_path};

struct Clock {
    now: u64,
    ctl: PeekCtl,
    shown: Vec<String>,
    hidden: Vec<PeekCloseReason>,
}

impl Clock {
    fn new() -> Clock {
        Clock { now: 0, ctl: PeekCtl::default(), shown: Vec::new(), hidden: Vec::new() }
    }

    fn take(&mut self, events: Vec<PeekEvent>) {
        for e in events {
            match e {
                PeekEvent::Show { key, .. } => self.shown.push(key),
                PeekEvent::Hide(r) => self.hidden.push(r),
            }
        }
    }

    fn advance(&mut self, ms: u64) {
        let end = self.now + ms;
        while let Some(due) = self.ctl.next_due().filter(|d| *d <= end) {
            self.now = due.max(self.now);
            let ev = self.ctl.tick(self.now);
            self.take(ev);
        }
        self.now = end;
    }

    fn enter(&mut self, k: &str) {
        let ev = self.ctl.enter(k, self.now);
        self.take(ev);
    }

    fn leave(&mut self) {
        self.ctl.leave(self.now);
    }
}

#[test]
fn group_state_ranks_like_the_web() {
    assert_eq!(group_state(&[Idle, Working, Asked]), Asked);
    assert_eq!(group_state(&[Done, Failed, Asked]), Failed);
    assert_eq!(group_state(&[Idle, Subagents, Starting]), Subagents);
    assert_eq!(group_state(&[Working, Subagents]), Working);
    assert_eq!(group_state(&[Ended, Done, Idle]), Done);
    assert_eq!(group_state(&[Idle, Ended]), Ended);
    assert_eq!(group_state(&[]), Idle);
    assert_eq!(group_state(&[Parked, Idle]), Idle);
    assert_eq!(group_state(&[Parked, Parked]), Parked);
}

#[test]
fn peek_opens_after_dwell_and_restarts_on_move() {
    let mut c = Clock::new();
    c.enter("a");
    c.advance(PEEK_DELAY_MS - 1);
    assert!(c.shown.is_empty());
    assert_eq!(c.ctl.pending_key(), Some("a"));
    c.advance(1);
    assert_eq!(c.shown, ["a"]);
    assert_eq!(c.ctl.open_key(), Some("a"));

    let mut c = Clock::new();
    c.enter("a");
    c.advance(300);
    c.enter("b");
    c.advance(300);
    assert!(c.shown.is_empty());
    c.advance(100);
    assert_eq!(c.shown, ["b"]);
}

#[test]
fn peek_leave_cancels_pending_and_grace_closes_open() {
    let mut c = Clock::new();
    c.enter("a");
    c.leave();
    c.advance(PEEK_DELAY_MS * 2);
    assert!(c.shown.is_empty());
    assert_eq!(c.ctl.pending_key(), None);

    let mut c = Clock::new();
    c.enter("a");
    c.advance(PEEK_DELAY_MS);
    c.leave();
    c.ctl.over_card();
    c.advance(PEEK_GRACE_MS * 3);
    assert!(c.hidden.is_empty());
    c.leave();
    c.advance(PEEK_GRACE_MS);
    assert_eq!(c.hidden, [PeekCloseReason::Leave]);
    assert_eq!(c.ctl.open_key(), None);
}

#[test]
fn peek_switches_rows_while_open() {
    let mut c = Clock::new();
    c.enter("a");
    c.advance(PEEK_DELAY_MS);
    c.leave();
    c.enter("a");
    c.advance(PEEK_GRACE_MS * 2);
    assert!(c.hidden.is_empty());
    c.enter("b");
    assert_eq!(c.shown, ["a", "b"]);
}

#[test]
fn peek_close_press_toggle_and_dispose() {
    for reason in [PeekCloseReason::Dismiss, PeekCloseReason::Scroll, PeekCloseReason::Tab, PeekCloseReason::Gone, PeekCloseReason::Resize, PeekCloseReason::Blur] {
        let mut c = Clock::new();
        c.enter("a");
        c.advance(PEEK_DELAY_MS);
        let ev = c.ctl.close(reason);
        c.take(ev);
        assert_eq!(c.hidden, [reason]);
        c.advance(PEEK_DELAY_MS);
        assert_eq!(c.hidden, [reason]);
    }

    let mut c = Clock::new();
    c.enter("a");
    let ev = c.ctl.close(PeekCloseReason::Scroll);
    c.take(ev);
    c.advance(PEEK_DELAY_MS * 2);
    assert!(c.shown.is_empty());

    let mut c = Clock::new();
    c.enter("a");
    c.advance(PEEK_DELAY_MS);
    let ev = c.ctl.press();
    c.take(ev);
    assert_eq!(c.hidden, [PeekCloseReason::Press]);
    c.enter("b");
    let ev = c.ctl.press();
    c.take(ev);
    c.advance(PEEK_DELAY_MS * 2);
    assert_eq!(c.shown, ["a"]);

    let mut c = Clock::new();
    let ev = c.ctl.toggle("a");
    c.take(ev);
    assert_eq!(c.shown, ["a"]);
    assert_eq!(c.ctl.open_via(), Some(PeekVia::Key));
    let ev = c.ctl.toggle("a");
    c.take(ev);
    assert_eq!(c.hidden, [PeekCloseReason::Key]);
    assert_eq!(c.ctl.open_via(), None);

    let mut c = Clock::new();
    c.enter("a");
    c.ctl.dispose();
    assert_eq!(c.ctl.timer_count(), 0);
    c.advance(PEEK_DELAY_MS);
    assert!(c.shown.is_empty());
}

#[test]
fn peek_keeps_at_most_one_timer() {
    let mut c = Clock::new();
    c.enter("a");
    c.enter("b");
    c.enter("a");
    assert_eq!(c.ctl.timer_count(), 1);
    c.advance(PEEK_DELAY_MS);
    c.leave();
    c.enter("b");
    c.leave();
    assert_eq!(c.ctl.timer_count(), 1);
}

#[test]
fn mask_text_matches_core_lib_mask() {
    assert_eq!(mask_user_path("C:\\Users\\jane\\app and c:/users/Bob/x"), "C:\\Users\\•••\\app and c:/users/•••/x");
    assert_eq!(mask_user_path("/mnt/c/Users/jane/x"), "/mnt/c/Users/•••/x");
    assert_eq!(mask_user_path("/home/al/x and (/Users/bo) and a/home/cy"), "/home/•••/x and (/Users/••• and a/home/cy");
    assert_eq!(mask_email("mail jane.doe@example.com or git@github.com or a@b"), "mail •••@••• or git@github.com or a@b");
    assert_eq!(mask_token("x ghp_abcdefghijklmnopqrst1 ghp_abc"), "x ••• ghp_abc");
    assert_eq!(mask_token("github_pat_abcdefghij_klmnopqrst"), "•••");
    assert_eq!(mask_text("C:\\Users\\jane ghp_abcdefghijklmnopqrstu"), "C:\\Users\\••• •••");
}

#[test]
fn rail_items_diff_by_id() {
    use core_vm::derive::rail::{diff_items, RailItem, RailRow};
    let row = |k: &str, t: &str| RailItem::Row { key: k.into(), row: Box::new(RailRow { key: k.into(), agent: t.into(), ..RailRow::default() }), group: None };
    let a = vec![row("p1", "x"), row("p2", "y")];
    assert!(diff_items(&a, &a).is_empty());
    let b = vec![row("p2", "y2"), row("p3", "z")];
    let d = diff_items(&a, &b);
    assert_eq!(d.upserted.iter().map(RailItem::key).collect::<Vec<_>>(), ["p2", "p3"]);
    assert_eq!(d.removed, ["p1"]);
    assert_eq!(d.order.as_deref(), Some(&["p2".to_string(), "p3".to_string()][..]));
    let c = vec![row("p1", "x2"), row("p2", "y")];
    let d = diff_items(&a, &c);
    assert_eq!(d.upserted.len(), 1);
    assert!(d.removed.is_empty() && d.order.is_none());
}
