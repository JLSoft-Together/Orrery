use std::sync::Arc;

use super::*;
use crate::services::facts::flag;
use crate::testing::temp_core;

#[test]
fn every_switch_is_accepted_and_read_back_by_the_core() {
    let (core, dir) = temp_core("app-flags");
    assert!(!set(&core, &[(KEY_NOTIFY.to_owned(), false)]));
    core.use_prefs(Arc::new(core_prefs::Prefs::open(&dir).expect("prefs")));
    let all = |on: bool| KEYS.map(|k| (k.to_owned(), on));
    assert!(set(&core, &all(false)));
    assert!(KEYS.iter().all(|k| !flag(&core, k, true)));
    assert!(set(&core, &all(true)));
    assert!(KEYS.iter().all(|k| flag(&core, k, false)));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn other_keys_are_ignored_and_equal_values_write_nothing() {
    let (core, dir) = temp_core("app-flags-other");
    let prefs = Arc::new(core_prefs::Prefs::open(&dir).expect("prefs"));
    core.use_prefs(prefs.clone());
    assert!(set(&core, &[("ccm.workspace.panes".to_owned(), false), (KEY_BREAK.to_owned(), false)]));
    assert_eq!(prefs.get("ccm.workspace.panes"), None);
    let rev = prefs.apply(&[]).expect("rev").rev;
    assert!(set(&core, &[(KEY_BREAK.to_owned(), false)]));
    assert_eq!(prefs.apply(&[]).expect("rev").rev, rev);
    let _ = std::fs::remove_dir_all(dir);
}
