use super::keys::{menu_layout_key, menu_state_key, plan_confirm_keys, plan_highlight_keys};
use super::parse::{TermMenu, TermMenuItem, TermMenuKind};

pub const CLICK_PREDICT_MS: u64 = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Predicted {
    pub state_key: String,
    pub index: usize,
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClickOutcome {
    Stale,
    Ignore,
    Pick { item: usize },
    Confirm { keys: Option<String> },
    Highlight { keys: String, predicted: Predicted },
}

pub fn plan_click(
    shown: &TermMenu,
    fresh: Option<&TermMenu>,
    item: &TermMenuItem,
    detail: u32,
    predicted: Option<&Predicted>,
    now: u64,
) -> ClickOutcome {
    let Some(fresh) = fresh else {
        return ClickOutcome::Stale;
    };
    if menu_layout_key(fresh) != menu_layout_key(shown) {
        return ClickOutcome::Stale;
    }
    let Some(target) = fresh
        .items
        .iter()
        .position(|i| i.row == item.row && i.index == item.index && i.label == item.label)
    else {
        return ClickOutcome::Ignore;
    };
    let t = &fresh.items[target];
    if fresh.kind == TermMenuKind::AskMulti || t.is_submit || t.is_other {
        return if detail <= 1 {
            ClickOutcome::Pick { item: target }
        } else {
            ClickOutcome::Ignore
        };
    }
    let key = menu_state_key(fresh);
    let live = predicted
        .filter(|p| p.state_key == key && now.saturating_sub(p.at) < CLICK_PREDICT_MS)
        .map(|p| p.index);
    if detail >= 2 {
        let keys = plan_confirm_keys(fresh, target, live)
            .map(|p| p.keys)
            .filter(|k| !k.is_empty());
        return ClickOutcome::Confirm { keys };
    }
    match plan_highlight_keys(fresh, target, live) {
        None => ClickOutcome::Ignore,
        Some(keys) => ClickOutcome::Highlight {
            keys,
            predicted: Predicted {
                state_key: key,
                index: target,
                at: now,
            },
        },
    }
}
