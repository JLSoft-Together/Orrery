use host_core::facade::{inbox_group_of, InboxAnswerPlan, InboxItem};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct InboxNoteDto {
    pub text: String,
    pub level: String,
    pub at: String,
    pub merged: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct InboxItemDto {
    pub id: String,
    pub reason: String,
    pub group: String,
    pub terminal_id: Option<String>,
    pub pane_key: Option<String>,
    pub since: Option<String>,
    pub stamp: String,
    pub note: Option<InboxNoteDto>,
    pub question: Option<String>,
    pub file: Option<String>,
    pub peer: Option<String>,
}

impl From<&InboxItem> for InboxItemDto {
    fn from(i: &InboxItem) -> Self {
        InboxItemDto {
            id: i.id.clone(),
            reason: i.reason.as_str().to_owned(),
            group: word!(&inbox_group_of(i.reason)),
            terminal_id: i.terminal_id.clone(),
            pane_key: i.pane_key.clone(),
            since: i.since.clone(),
            stamp: i.stamp.clone(),
            note: i.note.as_ref().map(|n| InboxNoteDto { text: n.text.clone(), level: word!(&n.level), at: n.at.clone(), merged: n.merged }),
            question: i.question.clone(),
            file: i.file.clone(),
            peer: i.peer.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct InboxAnswerOptionDto {
    pub index: i64,
    pub label: String,
    pub primary: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum InboxAnswerPlanDto {
    Options { sig: String, stamp: String, options: Vec<InboxAnswerOptionDto> },
    Text { stamp: String },
}

impl From<InboxAnswerPlan> for InboxAnswerPlanDto {
    fn from(p: InboxAnswerPlan) -> Self {
        match p {
            InboxAnswerPlan::Options { sig, stamp, options } => {
                InboxAnswerPlanDto::Options { sig, stamp, options: options.into_iter().map(|o| InboxAnswerOptionDto { index: o.index, label: o.label, primary: o.primary }).collect() }
            }
            InboxAnswerPlan::Text { stamp } => InboxAnswerPlanDto::Text { stamp },
        }
    }
}
