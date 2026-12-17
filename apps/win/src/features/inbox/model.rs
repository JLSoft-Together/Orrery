use crate::vm::dto::{GitDiffStat, Terminal};
use crate::vm::machines::{AnswerChoice, MachineInfo, QuestionKind, Questions, SessionRef};
use crate::vm::pane_input::{AnswerOutcome, ItemKey, PaneInput};
use crate::vm::state::MonitorState;
use crate::vm::status::Status;
use crate::vm::tree::{Provider, age_label, project_name, session_status, session_title};
use jiff::Timestamp;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Permission,
    Question,
    Waiting,
    Error,
    Changes,
}

impl CardKind {
    pub fn rank(self) -> u8 {
        match self {
            CardKind::Permission | CardKind::Question => 0,
            CardKind::Waiting => 1,
            CardKind::Error => 2,
            CardKind::Changes => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InboxCard {
    pub id: String,
    pub session: SessionRef,
    pub kind: CardKind,
    pub status: Status,
    pub provider: Provider,
    pub message: Option<String>,
    pub detail: Option<String>,
    pub choices: Vec<AnswerChoice>,
    pub question_id: Option<String>,
    pub item: Option<ItemKey>,
    pub age: Option<String>,
    pub can_answer: bool,
    pub can_open_pane: bool,
    pub diff: Option<GitDiffStat>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InboxGroup {
    pub id: String,
    pub machine: MachineInfo,
    pub project: Option<String>,
    pub branch: Option<String>,
    pub title: String,
    pub cards: Vec<InboxCard>,
    sort: (u8, i64),
}

pub struct MachineInput<'a> {
    pub info: &'a MachineInfo,
    pub state: &'a MonitorState,
    pub questions: &'a Questions,
}

fn stamp(t: &Terminal) -> &str {
    t.status_since.as_deref().or(t.last_activity_at.as_deref()).unwrap_or("")
}

fn secs(t: &Terminal, now: Timestamp) -> Option<i64> {
    let ts: Timestamp = t.status_since.as_deref().or(t.last_activity_at.as_deref())?.parse().ok()?;
    Some(now.as_second() - ts.as_second())
}

fn card(t: &Terminal, m: &MachineInput<'_>, now: Timestamp) -> Option<InboxCard> {
    let status = session_status(t);
    let main = m.state.main_agent(&t.id);
    let provider = Provider::of(t.provider.as_deref().or(main.and_then(|a| a.provider.as_deref())));
    let mid = &m.info.id;
    let mut c = InboxCard {
        id: String::new(),
        session: SessionRef::new(mid, &t.id),
        kind: CardKind::Waiting,
        status,
        provider,
        message: None,
        detail: None,
        choices: Vec::new(),
        question_id: None,
        item: None,
        age: secs(t, now).map(age_label),
        can_answer: m.info.can_answer(),
        can_open_pane: m.info.can_open_pane(),
        diff: None,
    };
    match status {
        Status::Waiting => match m.questions.get(&t.id) {
            Some(q) => {
                c.kind = if q.kind == QuestionKind::Permission { CardKind::Permission } else { CardKind::Question };
                c.message = Some(q.prompt.clone());
                c.detail = q.detail.clone();
                c.choices = q.choices.clone();
                c.question_id = Some(q.id.clone());
                c.id = format!("{mid}/{}/q/{}", t.id, q.id);
            }
            None => {
                c.message = t.waiting_for.clone();
                c.id = format!("{mid}/{}/w/{}", t.id, stamp(t));
            }
        },
        Status::Error => {
            c.kind = CardKind::Error;
            c.id = format!("{mid}/{}/e/{}", t.id, stamp(t));
        }
        Status::Idle | Status::Done => {
            let d = t.diff.filter(|d| d.files > 0)?;
            c.kind = CardKind::Changes;
            c.diff = Some(d);
            c.id = format!("{mid}/{}/c/{}/{}/{}/{}", t.id, stamp(t), d.files, d.insertions, d.deletions);
        }
        _ => return None,
    }
    Some(c)
}

pub fn build(inputs: &[MachineInput<'_>], dismissed: &HashSet<String>, now: Timestamp) -> Vec<InboxGroup> {
    let mut groups = Vec::new();
    for m in inputs {
        for t in &m.state.terminals {
            let Some(c) = card(t, m, now).filter(|c| !dismissed.contains(&c.id)) else { continue };
            let sort = (c.kind.rank(), -secs(t, now).unwrap_or(i64::MAX / 2));
            groups.push(InboxGroup {
                id: format!("{}/{}", m.info.id, t.id),
                machine: m.info.clone(),
                project: t.cwd.as_deref().map(project_name),
                branch: t.git_branch.clone(),
                title: session_title(t),
                cards: vec![c],
                sort,
            });
        }
    }
    groups.sort_by(|a, b| a.sort.0.cmp(&b.sort.0).then(b.sort.1.cmp(&a.sort.1)).then(a.id.cmp(&b.id)));
    groups
}

pub fn hide_snoozed(groups: &mut Vec<InboxGroup>, snoozed: impl Fn(&SessionRef) -> bool) {
    for g in groups.iter_mut() {
        g.cards.retain(|c| !(c.status.needs_owner() && snoozed(&c.session)));
    }
    groups.retain(|g| !g.cards.is_empty());
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerState {
    Sending(String),
    Sent(String),
    Unavailable,
    Refused,
    Changed,
    TextOnly,
    QuestionChanged,
    Busy,
    Draft,
}

#[derive(Default)]
pub struct InboxState {
    pub filter: Option<String>,
    pub dismissed: HashSet<String>,
    pub answers: HashMap<String, AnswerState>,
    pub selected: Option<String>,
    pub editing: Option<String>,
    pub drafts: HashMap<String, String>,
}

impl InboxState {
    pub fn shown<'a>(&self, groups: &'a [InboxGroup]) -> impl Iterator<Item = &'a InboxGroup> + 'a {
        let f = self.filter.clone();
        groups.iter().filter(move |g| f.as_ref().is_none_or(|f| &g.machine.id == f))
    }

    pub fn can_send(&self, card: &InboxCard) -> bool {
        card.can_answer && card.question_id.as_ref().is_some_and(|q| !matches!(self.answers.get(q), Some(AnswerState::Sent(_) | AnswerState::Sending(_) | AnswerState::TextOnly)))
    }

    pub fn begin(&mut self, card: &InboxCard, choice: &AnswerChoice) -> Option<String> {
        if !self.can_send(card) || !card.choices.contains(choice) {
            return None;
        }
        let qid = card.question_id.clone()?;
        self.answers.insert(qid.clone(), AnswerState::Sending(choice.label.clone()));
        Some(qid)
    }

    pub fn finish(&mut self, qid: &str, label: &str, out: AnswerOutcome) -> AnswerState {
        let state = match out {
            AnswerOutcome::Sent => AnswerState::Sent(label.to_owned()),
            AnswerOutcome::Unavailable => AnswerState::Unavailable,
            AnswerOutcome::Refused => AnswerState::Refused,
            AnswerOutcome::TextOnly => AnswerState::TextOnly,
            AnswerOutcome::Changed => AnswerState::QuestionChanged,
            AnswerOutcome::Busy => AnswerState::Busy,
            AnswerOutcome::Draft => AnswerState::Draft,
        };
        if matches!(self.answers.get(qid), Some(AnswerState::Sending(_))) {
            self.answers.insert(qid.to_owned(), state.clone());
        }
        state
    }

    pub fn answer(&mut self, card: &InboxCard, choice: &AnswerChoice, input: &dyn PaneInput) -> Option<AnswerState> {
        let qid = self.begin(card, choice)?;
        Some(self.finish(&qid, &choice.label, input.answer(&card.session, &choice.key)))
    }

    pub fn prune(&mut self, groups: &[InboxGroup]) {
        let live: HashSet<&str> = groups.iter().flat_map(|g| &g.cards).filter_map(|c| c.question_id.as_deref()).collect();
        self.answers.retain(|k, _| live.contains(k.as_str()));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MachineCount {
    pub id: String,
    pub name: Option<String>,
    pub count: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counts {
    pub waiting: usize,
    pub total: usize,
    pub machines: Vec<MachineCount>,
}

pub fn counts(groups: &[InboxGroup]) -> Counts {
    let mut per: Vec<MachineCount> = Vec::new();
    let mut waiting = 0;
    let mut total = 0;
    for g in groups {
        total += g.cards.len();
        waiting += g.cards.iter().filter(|c| c.status == Status::Waiting).count();
        match per.iter_mut().find(|m| m.id == g.machine.id) {
            Some(slot) => slot.count += g.cards.len(),
            None => per.push(MachineCount { id: g.machine.id.clone(), name: (!g.machine.is_local()).then(|| g.machine.name.clone()), count: g.cards.len() }),
        }
    }
    Counts { waiting, total, machines: per }
}

#[cfg(test)]
mod tests;
