use std::sync::Arc;

use super::*;
use crate::testing::{temp_core, FakeEffects, FakeUi};

#[test]
fn remote_is_installed_once_without_a_window_and_stays_off_until_wanted() {
    let (core, dir) = temp_core("auto-remote");
    core.attach(Arc::new(FakeUi::new()), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
    assert!(core.remote().is_none());
    assert!(start_remote(&core));
    assert!(core.remote().is_some());
    assert!(!start_remote(&core));
    assert!(!core.remote().unwrap().wants_on());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_update_start_is_spawned_and_a_missing_desk_only_logs() {
    let (core, dir) = temp_core("auto-update");
    core.attach(Arc::new(FakeUi::new()), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
    assert!(start_update(&core));
    let _ = std::fs::remove_dir_all(dir);
}
