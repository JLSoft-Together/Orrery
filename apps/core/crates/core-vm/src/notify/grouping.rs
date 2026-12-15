use serde::{Deserialize, Serialize};

use crate::remote::ser_num;

pub const GROUP_WINDOW_MS: f64 = 8_000.0;
pub const GROUP_NAMES_SHOWN: usize = 4;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroupMember {
    pub id: String,
    pub name: String,
    pub waiting: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupState {
    #[serde(serialize_with = "ser_num")]
    pub started_at: f64,
    pub members: Vec<GroupMember>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GroupCounts {
    #[serde(serialize_with = "ser_num")]
    pub done: f64,
    #[serde(serialize_with = "ser_num")]
    pub waiting: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GroupNames {
    pub shown: String,
    #[serde(serialize_with = "ser_num")]
    pub more: f64,
}

pub fn join_group(state: Option<&GroupState>, at: f64, member: GroupMember) -> GroupState {
    let open = state.filter(|s| at - s.started_at <= GROUP_WINDOW_MS);
    let mut members: Vec<GroupMember> = open.map(|s| s.members.iter().filter(|m| m.id != member.id).cloned().collect()).unwrap_or_default();
    members.push(member);
    GroupState { started_at: open.map_or(at, |s| s.started_at), members }
}

pub fn is_merged(state: &GroupState) -> bool {
    state.members.len() > 1
}

pub fn group_counts(state: &GroupState) -> GroupCounts {
    let waiting = state.members.iter().filter(|m| m.waiting).count();
    GroupCounts { done: (state.members.len() - waiting) as f64, waiting: waiting as f64 }
}

pub fn group_lead(state: &GroupState) -> Option<&GroupMember> {
    state.members.iter().find(|m| m.waiting).or_else(|| state.members.first())
}

pub fn group_names(state: &GroupState) -> GroupNames {
    let names: Vec<&str> = state.members.iter().map(|m| m.name.as_str()).collect();
    GroupNames { shown: names.iter().take(GROUP_NAMES_SHOWN).copied().collect::<Vec<_>>().join(", "), more: names.len().saturating_sub(GROUP_NAMES_SHOWN) as f64 }
}

pub fn group_tag(state: &GroupState) -> String {
    format!("ccm-group|{}", crate::js::js_num(state.started_at))
}
