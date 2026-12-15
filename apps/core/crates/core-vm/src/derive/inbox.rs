use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use core_store::model::TerminalStatus;
use core_store::time::iso_of_ms;
use serde::{Deserialize, Serialize};

use crate::collate::locale_compare;
use crate::derive::groups::SessionLike;
use crate::derive::status::{wait_reason, WaitReason};

mod model;
mod remote;

pub use model::{
    group_rank, inbox_group_of, is_urgent_inbox_group, ClashPeer, InboxClash, InboxGroup, InboxItem, InboxMenu, InboxNote, InboxPane, InboxReason,
    NoteLevel, INBOX_GROUPS, INBOX_REASONS,
};
pub use remote::{parse_remote_inbox, sort_inbox, InboxSortable, RemoteInbox, REMOTE_INBOX_TEXT_MAX};

pub type PaneOf<'a> = &'a dyn Fn(&str) -> Option<String>;

pub struct InboxInput<'a, S> {
    pub terminals: &'a [S],
    pub loops: &'a HashMap<String, String>,
    pub stuck: &'a HashSet<String>,
    pub failed_roots: &'a [String],
    pub done_unseen: &'a HashSet<String>,
    pub notes: Option<&'a HashMap<String, InboxNote>>,
    pub menus: &'a [InboxMenu],
    pub clashes: &'a [InboxClash],
    pub panes: &'a [InboxPane],
    pub pane_of: Option<PaneOf<'a>>,
    pub snoozed: Option<&'a dyn Fn(&str) -> bool>,
    pub dismissed: &'a HashMap<String, String>,
}

fn norm(p: &str) -> String {
    p.trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase()
}

fn inside(dir: &str, root: &str) -> bool {
    let (d, r) = (norm(dir), norm(root));
    d == r || d.starts_with(&format!("{r}\\"))
}

fn iso(ms: Option<f64>) -> Option<String> {
    ms.filter(|m| *m != 0.0 && !m.is_nan()).map(|m| iso_of_ms(m as i64))
}

fn truthy(s: Option<&str>) -> Option<&str> {
    s.filter(|v| !v.is_empty())
}

struct Reason {
    reason: InboxReason,
    since: Option<String>,
    question: Option<String>,
}

impl Reason {
    fn new(reason: InboxReason, since: Option<&str>) -> Reason {
        Reason { reason, since: since.map(str::to_string), question: None }
    }
}

#[derive(Default)]
struct Bucket {
    terminal_id: Option<String>,
    pane_key: Option<String>,
    status: Option<TerminalStatus>,
    status_since: Option<String>,
    reasons: Vec<Reason>,
}

struct Buckets<'a, S> {
    live: &'a HashMap<&'a str, &'a S>,
    order: Vec<String>,
    by_id: HashMap<String, Bucket>,
}

impl<'a, S: SessionLike> Buckets<'a, S> {
    fn get(&mut self, terminal_id: Option<&str>, pane_key: Option<&str>) -> &mut Bucket {
        let term = truthy(terminal_id).and_then(|t| self.live.get(t).copied());
        let id = match term {
            Some(x) => x.id().to_string(),
            None => format!("pane:{}", pane_key.unwrap_or("undefined")),
        };
        if !self.by_id.contains_key(&id) {
            let b = match term {
                Some(x) => Bucket {
                    terminal_id: Some(x.id().to_string()),
                    status: Some(x.status()),
                    status_since: x.status_since().map(str::to_string),
                    ..Bucket::default()
                },
                None => Bucket::default(),
            };
            self.order.push(id.clone());
            self.by_id.insert(id.clone(), b);
        }
        let b = self.by_id.get_mut(&id).expect("bucket");
        if let Some(p) = truthy(pane_key) {
            if b.pane_key.is_none() {
                b.pane_key = Some(p.to_string());
            }
        }
        b
    }
}

fn status_str(s: TerminalStatus) -> &'static str {
    match s {
        TerminalStatus::Working => "working",
        TerminalStatus::Waiting => "waiting",
        TerminalStatus::Idle => "idle",
        TerminalStatus::Stale => "stale",
        TerminalStatus::Error => "error",
        TerminalStatus::Unknown => "unknown",
    }
}

pub fn waiting_reason(waiting_for: Option<&str>) -> InboxReason {
    if wait_reason(waiting_for) == WaitReason::Permission {
        InboxReason::Permission
    } else {
        InboxReason::Question
    }
}

fn terminal_reasons<S: SessionLike>(x: &S, input: &InboxInput<'_, S>) -> Vec<Reason> {
    let mut reasons = Vec::new();
    let status = x.status();
    if status == TerminalStatus::Waiting {
        reasons.push(Reason::new(waiting_reason(x.waiting_for()), x.status_since()));
    }
    if status == TerminalStatus::Error {
        reasons.push(Reason::new(InboxReason::Failed, x.status_since()));
    }
    if let Some(since) = input.loops.get(x.id()) {
        reasons.push(Reason::new(InboxReason::Loop, Some(since)));
    }
    if let Some(cwd) = truthy(x.cwd()) {
        if input.failed_roots.iter().any(|r| inside(cwd, r)) {
            reasons.push(Reason::new(InboxReason::Checks, None));
        }
    }
    if input.stuck.contains(x.id()) {
        reasons.push(Reason::new(InboxReason::Stuck, x.last_activity_at()));
    }
    if input.done_unseen.contains(x.id()) && status != TerminalStatus::Working {
        reasons.push(Reason::new(InboxReason::Done, x.status_since()));
    }
    if let Some(note) = input.notes.and_then(|n| n.get(x.id())) {
        reasons.push(Reason::new(InboxReason::Note, Some(&note.at)));
    }
    reasons
}

fn item_of<S>(id: String, b: &mut Bucket, input: &InboxInput<'_, S>) -> Option<InboxItem> {
    b.reasons.sort_by(|a, c| a.reason.severity().total_cmp(&c.reason.severity()));
    let top = b.reasons.first()?;
    let note = match (&b.terminal_id, top.reason) {
        (Some(t), InboxReason::Note) => input.notes.and_then(|n| n.get(t)).cloned(),
        _ => None,
    };
    let stamp = match (&note, top.reason) {
        (Some(n), _) => format!("note|{}", n.at),
        (None, InboxReason::Menu) => format!("menu|{}", top.since.as_deref().unwrap_or("")),
        _ => format!(
            "{}|{}|{}",
            top.reason.as_str(),
            b.status.map_or("pane", status_str),
            b.status_since.as_deref().or(top.since.as_deref()).unwrap_or("")
        ),
    };
    Some(InboxItem {
        id,
        reason: top.reason,
        terminal_id: b.terminal_id.clone(),
        pane_key: b.pane_key.clone(),
        since: top.since.clone(),
        stamp,
        note,
        question: truthy(top.question.as_deref()).map(str::to_string),
        file: None,
        peer: None,
    })
}

fn clash_item<S>(c: &InboxClash, live: &HashMap<&str, &S>, input: &InboxInput<'_, S>) -> Option<InboxItem> {
    let mut peers: Vec<&ClashPeer> = c.peers.iter().filter(|p| live.contains_key(p.terminal_id.as_str())).collect();
    peers.sort_by(|a, b| b.at.partial_cmp(&a.at).unwrap_or(Ordering::Equal));
    let lead = peers.first()?;
    if peers.len() < 2 {
        return None;
    }
    let min = peers.iter().map(|p| p.at).fold(f64::INFINITY, f64::min);
    let mut ids: Vec<&str> = peers.iter().map(|p| p.terminal_id.as_str()).collect();
    ids.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    Some(InboxItem {
        id: format!("clash:{}", c.file_key),
        reason: InboxReason::Clash,
        terminal_id: Some(lead.terminal_id.clone()),
        pane_key: input.pane_of.and_then(|f| f(&lead.terminal_id)).filter(|p| !p.is_empty()),
        since: iso(Some(min)),
        stamp: format!("clash|{}", ids.join(",")),
        note: None,
        question: None,
        file: Some(c.file.clone()),
        peer: Some(peers[1..].iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ")),
    })
}

fn by_since(a: f64, b: f64) -> Ordering {
    let d = a - b;
    if d.is_nan() || d == 0.0 {
        Ordering::Equal
    } else if d < 0.0 {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

pub fn inbox_items<S: SessionLike>(input: &InboxInput<'_, S>) -> Vec<InboxItem> {
    let mut live: HashMap<&str, &S> = HashMap::new();
    let mut live_order: Vec<&str> = Vec::new();
    for x in input.terminals.iter().filter(|x| x.status() != TerminalStatus::Stale) {
        if live.insert(x.id(), x).is_none() {
            live_order.push(x.id());
        }
    }
    let mut buckets = Buckets { live: &live, order: Vec::new(), by_id: HashMap::new() };
    for id in &live_order {
        let x = live[id];
        let reasons = terminal_reasons(x, input);
        if !reasons.is_empty() {
            let pane = input.pane_of.and_then(|f| f(x.id()));
            buckets.get(Some(x.id()), pane.as_deref()).reasons.extend(reasons);
        }
    }
    let mut menu_panes: HashSet<&str> = HashSet::new();
    for m in input.menus {
        menu_panes.insert(m.pane_key.as_str());
        let reason = Reason { reason: InboxReason::Menu, since: iso(Some(m.since)), question: Some(m.question.clone()) };
        buckets.get(m.terminal_id.as_deref(), Some(&m.pane_key)).reasons.push(reason);
    }
    for p in input.panes {
        if menu_panes.contains(p.key.as_str()) || (!p.failed && !p.asked) {
            continue;
        }
        let b = buckets.get(p.terminal_id.as_deref(), Some(&p.key));
        let since = iso(p.since).or_else(|| b.status_since.clone());
        if p.failed {
            b.reasons.push(Reason { reason: InboxReason::Failed, since, question: None });
        } else if b.terminal_id.is_none() || b.status != Some(TerminalStatus::Waiting) {
            b.reasons.push(Reason { reason: InboxReason::Question, since, question: None });
        }
    }
    let Buckets { order, mut by_id, .. } = buckets;
    let mut out: Vec<InboxItem> = Vec::new();
    for id in order {
        let mut b = by_id.remove(&id).unwrap_or_default();
        out.extend(item_of(id, &mut b, input));
    }
    out.extend(input.clashes.iter().filter_map(|c| clash_item(c, &live, input)));
    let mut shown: Vec<InboxItem> = out
        .into_iter()
        .filter(|i| input.dismissed.get(&i.id) != Some(&i.stamp))
        .filter(|i| !input.snoozed.is_some_and(|f| f(i.pane_key.as_deref().unwrap_or(&i.id))))
        .collect();
    let rank = |i: &InboxItem| group_rank(inbox_group_of(i.reason));
    shown.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| by_since(remote::at(a), remote::at(b))).then_with(|| locale_compare(&a.id, &b.id)));
    shown
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InboxGroupRows {
    pub group: InboxGroup,
    pub items: Vec<InboxItem>,
}

pub fn inbox_groups(items: &[InboxItem]) -> Vec<InboxGroupRows> {
    INBOX_GROUPS
        .iter()
        .map(|g| InboxGroupRows { group: *g, items: items.iter().filter(|i| inbox_group_of(i.reason) == *g).cloned().collect() })
        .filter(|g| !g.items.is_empty())
        .collect()
}

pub fn next_inbox_item<'a>(items: &'a [InboxItem], current_pane: Option<&str>) -> Option<&'a InboxItem> {
    if items.is_empty() {
        return None;
    }
    let at = truthy(current_pane).and_then(|c| items.iter().position(|i| i.pane_key.as_deref() == Some(c)));
    items.get(at.map_or(0, |a| (a + 1) % items.len()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InboxTone {
    Waiting,
    Error,
    Warning,
    Muted,
}

pub fn inbox_tone(items: &[InboxItem]) -> InboxTone {
    let groups: HashSet<InboxGroup> = items.iter().map(|i| inbox_group_of(i.reason)).collect();
    if groups.contains(&InboxGroup::Menu) || groups.contains(&InboxGroup::Permission) || groups.contains(&InboxGroup::Question) {
        InboxTone::Waiting
    } else if groups.contains(&InboxGroup::Error) {
        InboxTone::Error
    } else if groups.contains(&InboxGroup::Clash) {
        InboxTone::Warning
    } else {
        InboxTone::Muted
    }
}

pub fn prune_dismissed(dismissed: &HashMap<String, String>, live_ids: &HashSet<String>) -> HashMap<String, String> {
    dismissed.iter().filter(|(id, _)| live_ids.contains(*id)).map(|(k, v)| (k.clone(), v.clone())).collect()
}
