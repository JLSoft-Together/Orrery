use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use serde::Serialize;

pub trait Entity: Clone + PartialEq {
    type Patch;

    fn id(&self) -> &str;

    fn patch_id(patch: &Self::Patch) -> &str;

    fn apply_patch(&mut self, patch: &Self::Patch);

    fn sanitize(self) -> Self {
        self
    }

    fn touched_by(&self, patch: &Self::Patch) -> bool {
        let mut copy = self.clone();
        copy.apply_patch(patch);
        copy != *self
    }
}

pub enum EntityOp<'a, T: Entity> {
    Upsert(&'a T),
    Patch(&'a T::Patch),
    Remove(&'a str),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct KeyDelta {
    pub upserted: Vec<Arc<str>>,
    pub removed: Vec<Arc<str>>,
}

impl KeyDelta {
    pub fn is_empty(&self) -> bool {
        self.upserted.is_empty() && self.removed.is_empty()
    }

    pub fn upsert(&mut self, id: Arc<str>) {
        self.removed.retain(|r| *r != id);
        if !self.upserted.contains(&id) {
            self.upserted.push(id);
        }
    }

    pub fn remove(&mut self, id: Arc<str>) {
        self.upserted.retain(|u| *u != id);
        if !self.removed.contains(&id) {
            self.removed.push(id);
        }
    }

    pub fn merge(&mut self, other: KeyDelta) {
        for id in other.upserted {
            self.upsert(id);
        }
        for id in other.removed {
            self.remove(id);
        }
    }
}

#[derive(Debug, Clone)]
pub struct EntityMap<T> {
    by_id: BTreeMap<Arc<str>, Arc<T>>,
}

impl<T> Default for EntityMap<T> {
    fn default() -> Self {
        EntityMap { by_id: BTreeMap::new() }
    }
}

struct Slot<T> {
    value: Option<T>,
    patched: bool,
}

impl<T: Entity> EntityMap<T> {
    pub fn get(&self, id: &str) -> Option<&Arc<T>> {
        self.by_id.get(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.by_id.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    pub fn keys(&self) -> impl Iterator<Item = &Arc<str>> {
        self.by_id.keys()
    }

    pub fn values(&self) -> impl Iterator<Item = &Arc<T>> {
        self.by_id.values()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Arc<str>, &Arc<T>)> {
        self.by_id.iter()
    }

    fn put(&mut self, value: T, delta: &mut KeyDelta) {
        if self.by_id.get(value.id()).is_some_and(|old| **old == value) {
            return;
        }
        let id: Arc<str> = Arc::from(value.id());
        self.by_id.insert(id.clone(), Arc::new(value));
        delta.upsert(id);
    }

    pub fn replace_all<'a>(&mut self, items: impl IntoIterator<Item = &'a T>) -> KeyDelta
    where
        T: 'a,
    {
        let mut delta = KeyDelta::default();
        let mut keep: BTreeMap<Arc<str>, Arc<T>> = BTreeMap::new();
        for item in items {
            let value = item.clone().sanitize();
            let id: Arc<str> = Arc::from(value.id());
            match self.by_id.get(value.id()) {
                Some(old) if **old == value => {
                    keep.insert(id, old.clone());
                }
                _ => {
                    keep.insert(id.clone(), Arc::new(value));
                    delta.upsert(id);
                }
            }
        }
        for id in self.by_id.keys() {
            if !keep.contains_key(id) {
                delta.remove(id.clone());
            }
        }
        self.by_id = keep;
        delta
    }

    pub fn apply_ops(&mut self, ops: &[EntityOp<'_, T>]) -> KeyDelta {
        let mut order: Vec<Arc<str>> = Vec::new();
        let mut next: HashMap<Arc<str>, Slot<T>> = HashMap::new();
        let set = |id: &str, slot: Slot<T>, order: &mut Vec<Arc<str>>, next: &mut HashMap<Arc<str>, Slot<T>>| {
            let key: Arc<str> = Arc::from(id);
            if !next.contains_key(id) {
                order.push(key.clone());
            }
            next.insert(key, slot);
        };
        for op in ops {
            match op {
                EntityOp::Upsert(value) => {
                    let value = (*value).clone().sanitize();
                    let id = value.id().to_string();
                    set(&id, Slot { value: Some(value), patched: false }, &mut order, &mut next);
                }
                EntityOp::Remove(id) => set(id, Slot { value: None, patched: false }, &mut order, &mut next),
                EntityOp::Patch(patch) => {
                    let id = T::patch_id(patch);
                    if let Some(slot) = next.get_mut(id) {
                        let Some(current) = slot.value.as_mut() else { continue };
                        if !current.touched_by(patch) {
                            continue;
                        }
                        current.apply_patch(patch);
                        slot.patched = true;
                        continue;
                    }
                    let Some(current) = self.by_id.get(id) else { continue };
                    if !current.touched_by(patch) {
                        continue;
                    }
                    let mut copy = (**current).clone();
                    copy.apply_patch(patch);
                    set(id, Slot { value: Some(copy), patched: true }, &mut order, &mut next);
                }
            }
        }
        let mut delta = KeyDelta::default();
        for id in order {
            let Some(slot) = next.remove(&id) else { continue };
            match slot.value {
                None => {
                    if self.by_id.remove(&id).is_some() {
                        delta.remove(id);
                    }
                }
                Some(value) => {
                    let value = if slot.patched { value.sanitize() } else { value };
                    self.put(value, &mut delta);
                }
            }
        }
        delta
    }
}
