use crate::derive::inbox::{inbox_group_of, InboxGroup, InboxReason};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlashInput {
    pub enabled: bool,
    pub fresh: bool,
    pub focused: bool,
    pub quiet: bool,
}

pub fn needs_answer(reason: InboxReason) -> bool {
    matches!(inbox_group_of(reason), InboxGroup::Menu | InboxGroup::Permission | InboxGroup::Question)
}

pub fn need_ids<'a, I>(items: I) -> Vec<&'a str>
where
    I: IntoIterator<Item = (&'a str, InboxReason)>,
{
    items.into_iter().filter(|(_, r)| needs_answer(*r)).map(|(id, _)| id).collect()
}

pub fn badge_count<'a, I>(items: I) -> usize
where
    I: IntoIterator<Item = (&'a str, InboxReason)>,
{
    need_ids(items).len()
}

pub fn has_fresh<S: AsRef<str>>(prev: &std::collections::BTreeSet<String>, ids: &[S]) -> bool {
    ids.iter().any(|id| !prev.contains(id.as_ref()))
}

pub fn should_flash(i: FlashInput) -> bool {
    i.enabled && i.fresh && !i.focused && !i.quiet
}
