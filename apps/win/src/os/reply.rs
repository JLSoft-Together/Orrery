use std::collections::VecDeque;
use std::fmt;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::notify::{Notification, Notifier};

pub const REPLY_TEXT_MAX: usize = 2_000;
pub const KEPT_MAX: usize = 32;
pub const RELEASE_DELAY: Duration = Duration::from_secs(5);

const ARGS_PREFIX: &str = "reply?";
const ARGS_MAX: usize = 1024;

#[derive(Clone, PartialEq, Eq)]
pub struct ReplyAsk {
    pub pane: String,
    pub item: String,
    pub stamp: String,
    pub text: String,
}

impl fmt::Debug for ReplyAsk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReplyAsk").field("pane", &self.pane).field("item", &self.item).field("stamp", &self.stamp).finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Changed,
    PaneGone,
    Busy,
    TooLong,
    Draft,
    TextOnly,
    Unreadable,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Sent,
    Ignored,
    Refused(Refusal),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalText {
    pub title: String,
    pub changed: String,
    pub gone: String,
    pub busy: String,
    pub too_long: String,
    pub draft: String,
    pub text_only: String,
    pub unreadable: String,
    pub unavailable: String,
    pub open: String,
}

impl RefusalText {
    pub fn body(&self, r: Refusal) -> &str {
        match r {
            Refusal::Changed => &self.changed,
            Refusal::PaneGone => &self.gone,
            Refusal::Busy => &self.busy,
            Refusal::TooLong => &self.too_long,
            Refusal::Draft => &self.draft,
            Refusal::TextOnly => &self.text_only,
            Refusal::Unreadable => &self.unreadable,
            Refusal::Unavailable => &self.unavailable,
        }
    }

    pub fn notification(&self, r: Refusal) -> Notification {
        Notification {
            id: "reply-refused".into(),
            thread: "app".into(),
            title: self.title.clone(),
            body: self.body(r).to_owned(),
            session: SessionRef::new(LOCAL_ID, ""),
            security: false,
            open_label: self.open.clone(),
            actions: Vec::new(),
            reply: None,
        }
    }
}

pub fn reply_args(pane: &str, item: &str, stamp: &str) -> String {
    format!("{ARGS_PREFIX}pane={}&item={}&stamp={}", super::links::encode_segment(pane), super::links::encode_segment(item), super::links::encode_segment(stamp))
}

pub fn parse_reply_args(args: &str) -> Option<(String, String, String)> {
    if args.len() > ARGS_MAX || args.chars().any(char::is_control) {
        return None;
    }
    let rest = args.strip_prefix(ARGS_PREFIX)?;
    let (mut pane, mut item, mut stamp) = (None, None, None);
    for part in rest.split('&') {
        let (k, v) = part.split_once('=')?;
        let v = super::links::decode_segment(v)?;
        match k {
            "pane" => pane = Some(v),
            "item" => item = Some(v),
            "stamp" => stamp = Some(v),
            _ => return None,
        }
    }
    Some((pane.filter(|s| !s.is_empty())?, item.filter(|s| !s.is_empty())?, stamp?))
}

pub fn accept(args: &str, typed: String) -> Option<ReplyAsk> {
    let (pane, item, stamp) = parse_reply_args(args)?;
    Some(ReplyAsk { pane, item, stamp, text: typed })
}

fn refusal_of(code: &str) -> Outcome {
    match code {
        "empty" => Outcome::Ignored,
        "changed" => Outcome::Refused(Refusal::Changed),
        "gone" => Outcome::Refused(Refusal::PaneGone),
        "busy" => Outcome::Refused(Refusal::Busy),
        "too-long" => Outcome::Refused(Refusal::TooLong),
        "draft" => Outcome::Refused(Refusal::Draft),
        "text-only" => Outcome::Refused(Refusal::TextOnly),
        _ => Outcome::Refused(Refusal::Unavailable),
    }
}

pub fn submit(ask: &ReplyAsk, send: &dyn Fn(&ReplyAsk) -> Result<(), String>) -> Outcome {
    let text = ask.text.trim();
    if text.is_empty() {
        return Outcome::Ignored;
    }
    if text.chars().count() > REPLY_TEXT_MAX {
        return Outcome::Refused(Refusal::TooLong);
    }
    match send(ask) {
        Ok(()) => Outcome::Sent,
        Err(code) => refusal_of(&code),
    }
}

pub fn log_line(out: Outcome) -> String {
    format!("toast reply: {out:?}")
}

pub fn run(ask: &ReplyAsk, send: &dyn Fn(&ReplyAsk) -> Result<(), String>, notifier: &dyn Notifier, text: &RefusalText) -> Outcome {
    let out = submit(ask, send);
    if let Outcome::Refused(r) = out {
        notifier.post(&text.notification(r));
    }
    out
}

pub type Reply = Result<ReplyAsk, Refusal>;

pub type ReplySink = Box<dyn Fn(Reply) + Send + Sync>;

static SINK: OnceLock<ReplySink> = OnceLock::new();

pub fn install(sink: ReplySink) -> bool {
    SINK.set(sink).is_ok()
}

pub fn deliver(reply: Reply) {
    if let Some(sink) = SINK.get() {
        sink(reply);
    }
}

struct Entry<T> {
    seq: u64,
    tag: String,
    group: String,
    until: Option<Instant>,
    _item: T,
}

pub struct Kept<T> {
    items: VecDeque<Entry<T>>,
    next: u64,
}

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Kept { items: VecDeque::new(), next: 0 }
    }
}

impl<T> Kept<T> {
    pub fn ticket(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    pub fn hold(&mut self, seq: u64, tag: &str, group: &str, item: T) -> Option<(String, String)> {
        self.forget(tag, group);
        self.items.push_back(Entry { seq, tag: tag.to_owned(), group: group.to_owned(), until: None, _item: item });
        if self.items.len() <= KEPT_MAX {
            return None;
        }
        self.items.pop_front().map(|e| (e.tag, e.group))
    }

    pub fn forget(&mut self, tag: &str, group: &str) {
        self.items.retain(|e| e.tag != tag || e.group != group);
    }

    pub fn release(&mut self, seq: u64) {
        self.items.retain(|e| e.seq != seq);
    }

    pub fn expire(&mut self, seq: u64, at: Instant) {
        for e in self.items.iter_mut().filter(|e| e.seq == seq) {
            e.until = Some(at);
        }
    }

    pub fn sweep(&mut self, now: Instant) {
        self.items.retain(|e| e.until.is_none_or(|at| at > now));
    }

    pub fn next_wait(&self, now: Instant) -> Option<Duration> {
        self.items.iter().filter_map(|e| e.until).min().map(|at| at.saturating_duration_since(now))
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::notify::RecordingNotifier;
    use std::cell::RefCell;
    use std::sync::Arc;

    const TYPED: &str = "my secret answer 42";

    fn ask(text: &str) -> ReplyAsk {
        accept(&reply_args("p1", "i1", "s1"), text.to_owned()).expect("ask")
    }

    fn labels() -> RefusalText {
        RefusalText {
            title: "Reply not sent".into(),
            changed: "changed".into(),
            gone: "gone".into(),
            busy: "busy".into(),
            too_long: "long".into(),
            draft: "draft".into(),
            text_only: "typed".into(),
            unreadable: "unreadable".into(),
            unavailable: "unavailable".into(),
            open: "Open".into(),
        }
    }

    #[test]
    fn args_round_trip_and_reject_garbage() {
        let a = reply_args("p 1", "i&1", "s=1");
        assert_eq!(parse_reply_args(&a), Some(("p 1".into(), "i&1".into(), "s=1".into())));
        for bad in ["", "reply?", "reply?pane=p&item=i", "reply?pane=&item=i&stamp=s", "reply?pane=p&item=i&stamp=s&x=1", "orrery://session/a/b", "reply?pane=%zz&item=i&stamp=s"] {
            assert_eq!(parse_reply_args(bad), None, "{bad}");
        }
    }

    #[test]
    fn link_activations_are_never_taken_as_replies() {
        for url in ["orrery://session/local/t1", "agent-monitor://menu?k=a&p=p&s=s", "agent-monitor://snooze?id=t1", ""] {
            assert!(accept(url, TYPED.into()).is_none(), "{url}");
        }
    }

    #[test]
    fn reply_is_sent_unchanged_to_the_pane_of_the_toast() {
        let seen = RefCell::new(Vec::new());
        let typed = "  token sk-abc  keep   spaces ";
        let out = submit(&ask(typed), &|a| {
            seen.borrow_mut().push(a.clone());
            Ok(())
        });
        assert_eq!(out, Outcome::Sent);
        let seen = seen.into_inner();
        assert_eq!(seen.len(), 1);
        assert_eq!((seen[0].pane.as_str(), seen[0].item.as_str(), seen[0].stamp.as_str(), seen[0].text.as_str()), ("p1", "i1", "s1", typed));
    }

    #[test]
    fn reply_empty_ignored() {
        let rec = RecordingNotifier::default();
        for text in ["", "  \n"] {
            assert_eq!(run(&ask(text), &|_| panic!("must not send"), &rec, &labels()), Outcome::Ignored);
        }
        assert_eq!(run(&ask("\u{1}x"), &|_| Err("empty".into()), &rec, &labels()), Outcome::Ignored);
        assert!(rec.posted().is_empty());
    }

    #[test]
    fn reply_over_2000_characters_is_refused_not_cut() {
        assert_eq!(submit(&ask(&"đ".repeat(REPLY_TEXT_MAX)), &|_| Ok(())), Outcome::Sent);
        assert_eq!(submit(&ask(&"đ".repeat(REPLY_TEXT_MAX + 1)), &|_| panic!("must not send")), Outcome::Refused(Refusal::TooLong));
    }

    #[test]
    fn reply_refused_when_pane_gone() {
        let rec = RecordingNotifier::default();
        assert_eq!(run(&ask(TYPED), &|_| Err("gone".into()), &rec, &labels()), Outcome::Refused(Refusal::PaneGone));
        let posted = rec.posted();
        assert_eq!(posted.len(), 1);
        assert_eq!((posted[0].title.as_str(), posted[0].body.as_str()), ("Reply not sent", "gone"));
        assert!(posted[0].reply.is_none());
    }

    #[test]
    fn every_core_code_has_its_own_message() {
        for (code, body) in [("changed", "changed"), ("gone", "gone"), ("busy", "busy"), ("too-long", "long"), ("draft", "draft"), ("text-only", "typed"), ("failed", "unavailable"), ("offline", "unavailable")] {
            let rec = RecordingNotifier::default();
            run(&ask(TYPED), &|_| Err(code.into()), &rec, &labels());
            assert_eq!(rec.posted()[0].body, body, "{code}");
        }
    }

    #[test]
    fn reply_text_never_logged() {
        let rec = RecordingNotifier::default();
        let a = ask(TYPED);
        let mut all = format!("{a:?}{:?}", Some(&a));
        for code in [None, Some("gone"), Some("changed"), Some("boom")] {
            let out = run(&a, &|_| code.map_or(Ok(()), |c| Err(c.to_owned())), &rec, &labels());
            all.push_str(&log_line(out));
        }
        all.push_str(&format!("{:?}", rec.posted()));
        assert!(!all.contains("secret") && !all.contains("42"), "{all}");
        assert_eq!(log_line(Outcome::Sent), "toast reply: Sent");
    }

    #[test]
    fn a_dismissed_toast_stays_alive_for_a_few_seconds() {
        let mut k = Kept::default();
        let t0 = Instant::now();
        let seq = k.ticket();
        k.hold(seq, "a", "g", ());
        assert_eq!(k.next_wait(t0), None);
        k.expire(seq, t0 + RELEASE_DELAY);
        assert_eq!(k.next_wait(t0), Some(RELEASE_DELAY));
        k.sweep(t0 + Duration::from_secs(1));
        assert_eq!(k.len(), 1);
        k.sweep(t0 + RELEASE_DELAY);
        assert!(k.is_empty());
        assert_eq!(k.next_wait(t0), None);
    }

    #[test]
    fn kept_toasts_replace_the_same_tag_and_stop_at_the_max() {
        let alive = Arc::new(());
        let mut k = Kept::default();
        let first = k.ticket();
        assert!(k.hold(first, "a", "g", alive.clone()).is_none());
        let second = k.ticket();
        assert!(k.hold(second, "a", "g", alive.clone()).is_none());
        assert_eq!(k.len(), 1);
        k.release(first);
        assert_eq!(k.len(), 1);
        k.release(second);
        assert!(k.is_empty());
        assert_eq!(Arc::strong_count(&alive), 1);
        for i in 0..KEPT_MAX {
            let seq = k.ticket();
            assert!(k.hold(seq, &format!("t{i}"), "g", alive.clone()).is_none());
        }
        let seq = k.ticket();
        assert_eq!(k.hold(seq, "last", "g", alive.clone()), Some(("t0".into(), "g".into())));
        assert_eq!((k.len(), Arc::strong_count(&alive)), (KEPT_MAX, KEPT_MAX + 1));
        k.forget("last", "other");
        assert_eq!(k.len(), KEPT_MAX);
        k.forget("last", "g");
        assert_eq!(k.len(), KEPT_MAX - 1);
    }
}
