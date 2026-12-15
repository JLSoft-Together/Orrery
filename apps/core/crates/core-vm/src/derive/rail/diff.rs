use std::collections::HashMap;

use super::model::RailItem;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RailDelta {
    pub upserted: Vec<RailItem>,
    pub removed: Vec<String>,
    pub order: Option<Vec<String>>,
}

impl RailDelta {
    pub fn is_empty(&self) -> bool {
        self.upserted.is_empty() && self.removed.is_empty() && self.order.is_none()
    }
}

pub fn diff_items(prev: &[RailItem], next: &[RailItem]) -> RailDelta {
    let old: HashMap<&str, &RailItem> = prev.iter().map(|i| (i.key(), i)).collect();
    let new: HashMap<&str, &RailItem> = next.iter().map(|i| (i.key(), i)).collect();
    let upserted = next.iter().filter(|i| old.get(i.key()).is_none_or(|o| *o != *i)).cloned().collect();
    let removed = prev.iter().filter(|i| !new.contains_key(i.key())).map(|i| i.key().to_string()).collect();
    let same_order = prev.len() == next.len() && prev.iter().zip(next).all(|(a, b)| a.key() == b.key());
    let order = (!same_order).then(|| next.iter().map(|i| i.key().to_string()).collect());
    RailDelta { upserted, removed, order }
}
