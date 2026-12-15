use std::sync::{Arc, Mutex};

use core_prefs::{PrefOp, Prefs};
use core_vm::derive::rail::RailCluster;
use core_vm::derive::rail_tree::fold::{load_tree_fold, parse_tree_fold, serialize_tree_fold, LEGACY_COLLAPSED_KEY, LEGACY_GROUP_KEY, TREE_KEY};
use core_vm::derive::rail_tree::fold::TreeFold;
use core_vm::derive::rail_tree::{build_rail_tree, MachineInput, RailTree, RailTreeInput};

use crate::sync::lock;

pub const LOCAL_MACHINE_ID: &str = "local";

#[derive(Default)]
pub struct TreeStore {
    fold: Mutex<TreeFold>,
    prefs: Mutex<Option<Arc<Prefs>>>,
}

impl TreeStore {
    pub fn bind(&self, prefs: Arc<Prefs>) {
        let current = prefs.get(TREE_KEY);
        let loaded = load_tree_fold(current.as_deref(), prefs.get(LEGACY_GROUP_KEY).as_deref(), prefs.get(LEGACY_COLLAPSED_KEY).as_deref());
        let migrated = parse_tree_fold(current.as_deref()).is_none();
        *lock(&self.fold) = loaded.clone();
        *lock(&self.prefs) = Some(prefs);
        if migrated {
            self.save(&loaded);
        }
    }

    pub fn fold(&self) -> TreeFold {
        lock(&self.fold).clone()
    }

    pub fn edit(&self, f: impl FnOnce(&mut TreeFold)) -> TreeFold {
        let next = {
            let mut g = lock(&self.fold);
            f(&mut g);
            g.clone()
        };
        self.save(&next);
        next
    }

    fn save(&self, fold: &TreeFold) {
        let Some(prefs) = lock(&self.prefs).clone() else { return };
        let _ = prefs.apply(&[PrefOp::Set { key: TREE_KEY.to_owned(), value: serialize_tree_fold(fold) }]);
    }
}

pub fn tree_of(clusters: &[RailCluster], fold: &TreeFold, machine_name: &str, tasks: usize, now_ms: f64) -> RailTree {
    let name = if machine_name.is_empty() { LOCAL_MACHINE_ID } else { machine_name };
    let machines = [MachineInput { id: LOCAL_MACHINE_ID, name, local: true, clusters }];
    build_rail_tree(&RailTreeInput { machines: &machines, fold, now_ms, tasks })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_keys_migrate_once_and_the_new_key_wins_afterwards() {
        let dir = crate::config::test_temp_dir().join(format!("tree-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let prefs = Arc::new(Prefs::open(&dir).unwrap());
        prefs.apply(&[PrefOp::Set { key: LEGACY_GROUP_KEY.to_owned(), value: "status".to_owned() }, PrefOp::Set { key: LEGACY_COLLAPSED_KEY.to_owned(), value: "[\"repo:/w/app\"]".to_owned() }]).unwrap();
        let store = TreeStore::default();
        store.bind(prefs.clone());
        let fold = store.fold();
        assert_eq!(fold.folded, vec!["p:repo:/w/app".to_owned()]);
        assert!(prefs.get(TREE_KEY).unwrap().contains("\"needs\""));
        store.edit(|f| f.set("m:local", true, false));
        let again = TreeStore::default();
        again.bind(prefs.clone());
        assert!(again.fold().folded.contains(&"m:local".to_owned()));
        assert_eq!(again.fold().default, fold.default);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_empty_layout_gives_one_local_machine_node() {
        let tree = tree_of(&[], &TreeFold::default(), "", 0, 0.0);
        assert_eq!(tree.nodes.len(), 1);
        assert_eq!(tree.nodes[0].id, "m:local");
        assert_eq!(tree.sessions, 0);
    }
}
