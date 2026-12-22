use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::core::ShellKind;
use crate::desk_wire::{boot, env_for, wire, EmitHook, HostCall};
use crate::testing::{lock, temp_core, FakeEffects, FakeUi, FakeWorkspace};
use crate::ui::HostUi;

const MAIN: &str = "main";

fn with_desk(tag: &str, ui: Arc<FakeUi>, workspace: Arc<FakeWorkspace>) -> (Arc<HostCore>, PathBuf) {
    let (core, dir) = temp_core(tag);
    std::fs::create_dir_all(&dir).unwrap();
    core.attach(ui, ShellKind::Page(workspace));
    let host: HostCall = Arc::new(|_, method, _| Err(format!("no host for {method}")));
    let on_emit: EmitHook = Arc::new(|_, _| {});
    wire(&core, boot(&env_for(&dir, "9.9.9")), host, on_emit);
    (core, dir)
}

fn quit_answer(core: &Arc<HostCore>) -> bool {
    let (tx, rx) = mpsc::channel();
    assert!(core.confirm_quit(move |ok| {
        let _ = tx.send(ok);
    }));
    rx.recv_timeout(Duration::from_secs(20)).expect("quit answer")
}

#[test]
fn migrate_runs_only_when_the_statusline_is_the_rust_bridge() {
    let rust = format!("\"/data/bin/{BRIDGE_EXE}\" statusline-bridge");
    let hook = format!("\"/data/bin/{BRIDGE_EXE}\" hook-bridge");
    assert_eq!(migrate_args(&json!({"statusline": rust, "hook": hook})), Some(json!([{"statusline": rust, "hook": hook}])));
    assert_eq!(migrate_args(&json!({"statusline": rust, "hook": null})), Some(json!([{"statusline": rust, "hook": null}])));
    assert_eq!(migrate_args(&json!({"statusline": "node \"/x/statusline-bridge.mjs\"", "hook": hook})), None);
    assert_eq!(migrate_args(&json!({"statusline": null, "hook": hook})), None);
}

#[test]
fn only_a_real_move_is_logged() {
    assert!(moved(&json!({"result": "moved"})));
    assert!(!moved(&json!({"result": "none"})));
    assert!(!moved(&json!(null)));
}

#[test]
fn run_boot_reply_gives_the_previous_run() {
    assert_eq!(unclean_of(&json!({"unclean": true})), Some(true));
    assert_eq!(unclean_of(&json!({"unclean": false})), Some(false));
    assert_eq!(unclean_of(&json!(null)), None);
}

#[test]
fn nothing_live_means_no_quit_prompt() {
    let t = QuitText::of("en");
    let home = Path::new("/h");
    assert_eq!(quit_prompt(&t, Some(&[]), &[], home), None);
    assert_eq!(quit_prompt(&t, Some(&[json!({"preset": "shell", "cwd": "/x", "alive": false})]), &[], home), None);
}

#[test]
fn the_quit_prompt_lists_terminals_and_runs() {
    let t = QuitText::of("en");
    let home = PathBuf::from("/h");
    let census = vec![json!({"preset": "claude", "cwd": "/h/app", "alive": true}), json!({"preset": "shell", "cwd": "/opt", "alive": true})];
    let runs = vec![json!({"configName": "app", "deviceName": "Pixel", "cwd": "/h/app"})];
    let (message, detail) = quit_prompt(&t, Some(&census), &runs, &home).unwrap();
    assert_eq!(message, "Quit and close 2 terminals?");
    let app = Path::new("~").join("app").to_string_lossy().into_owned();
    assert_eq!(detail, format!("{}\n• claude - {app}\n• shell - /opt\n\n{}\n• app → Pixel - {app}", t.detail(), t.runs()));
}

#[test]
fn only_runs_use_the_runs_title_and_no_census_still_names_terminals() {
    let t = QuitText::of("vi");
    let home = Path::new("/h");
    let runs = vec![json!({"configName": "web", "cwd": "/w"})];
    let (message, detail) = quit_prompt(&t, Some(&[]), &runs, home).unwrap();
    assert_eq!(message, "Thoát và dừng 1 app đang chạy?");
    assert_eq!(detail, format!("{}\n• web - /w", t.runs()));
    let (message, detail) = quit_prompt(&t, None, &[], home).unwrap();
    assert_eq!(message, "Thoát và đóng các terminal đang mở?");
    assert_eq!(detail, t.detail());
}

#[test]
fn paths_under_home_are_shortened() {
    let home = Path::new("/h");
    assert_eq!(short("/h", home), "~");
    assert_eq!(short("/hx/a", home), "/hx/a");
    assert_eq!(short("/other", Path::new("")), "/other");
}

#[test]
fn titles_follow_counts_in_both_locales() {
    let en = QuitText::of("en");
    assert_eq!(en.title(1), "Quit and close 1 terminal?");
    assert_eq!(en.runs_title(3), "Quit and stop 3 running apps?");
    assert_eq!(en.unsaved_title(1), "Save changes to 1 file before quitting?");
    assert_eq!(en.unsaved_title(2), "Save changes to 2 files before quitting?");
    assert_eq!(QuitText::of("vi").unsaved_title(1), "Lưu thay đổi của 1 file trước khi thoát?");
    assert_eq!(QuitText::of("xx").confirm(), "Thoát");
}

#[test]
fn the_unsaved_prompt_names_each_file() {
    let t = QuitText::of("en");
    let (message, detail) = unsaved_prompt(&t, &[json!({"name": "a.ts", "path": "/w/a.ts"})]);
    assert_eq!(message, "Save changes to 1 file before quitting?");
    assert_eq!(detail, "Edited in Orrery and not saved yet:\n• a.ts - /w/a.ts");
}

#[test]
fn unsaved_buttons_map_to_save_discard_cancel() {
    let t = QuitText::of("en");
    let req = unsaved_request(&t, &[json!({"name": "a.ts", "path": "/w/a.ts"})]);
    assert_eq!(req.buttons, vec!["Save", "Don't save", "Cancel"]);
    assert_eq!(req.cancel, 2);
    assert_eq!(unsaved_choice(0), Unsaved::Save);
    assert_eq!(unsaved_choice(1), Unsaved::Discard);
    assert_eq!(unsaved_choice(2), Unsaved::Cancel);
    assert_eq!(unsaved_choice(7), Unsaved::Cancel);
}

#[test]
fn pages_get_stable_ids_per_label() {
    let mut labels = Vec::new();
    assert_eq!(page_of(&mut labels, MAIN), 1);
    assert_eq!(page_of(&mut labels, "compact"), 2);
    assert_eq!(page_of(&mut labels, MAIN), 1);
    assert_eq!(label_of(&labels, 2).as_deref(), Some("compact"));
    assert_eq!(label_of(&labels, 0), None);
    assert_eq!(label_of(&labels, 3), None);
    assert_ne!(save_reply_key(MAIN, 1), save_reply_key("compact", 1));
}

#[test]
fn editor_dirty_pages_reach_the_desk_tracker() {
    let dir = crate::config::test_temp_dir().join(format!("orrery-hc-editors-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let desk = boot(&env_for(&dir, "9.9.9"));
    let files = json!([{"name": "a.ts", "path": "/w/a.ts"}]);
    desk.dispatch("desk:editor-dirty", json!([1, files, true])).unwrap();
    let got = desk.dispatch("desk:editor-state", json!([])).unwrap();
    assert_eq!(got["files"], files);
    assert_eq!(got["autoSave"], true);
    assert_eq!(page_ids(&got), vec![1]);
    desk.dispatch("desk:editor-dirty", json!([1, [], false])).unwrap();
    assert!(page_ids(&desk.dispatch("desk:editor-state", json!([])).unwrap()).is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn boot_then_clean_round_trips_through_the_desk() {
    let dir = crate::config::test_temp_dir().join(format!("orrery-hc-lifecycle-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let desk = boot(&env_for(&dir, "9.9.9"));
    let first = desk.dispatch("desk:run-boot", json!([])).unwrap();
    assert_eq!(unclean_of(&first), Some(false));
    let crashed = boot(&env_for(&dir, "9.9.9"));
    assert_eq!(unclean_of(&crashed.dispatch("desk:run-boot", json!([])).unwrap()), Some(true));
    crashed.dispatch("desk:run-clean", json!([])).unwrap();
    let next = boot(&env_for(&dir, "9.9.9"));
    assert_eq!(unclean_of(&next.dispatch("desk:run-boot", json!([])).unwrap()), Some(false));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn boot_run_keeps_the_previous_run_on_the_core() {
    let ui = Arc::new(FakeUi::new());
    let (core, dir) = with_desk("boot-run", ui, Arc::new(FakeWorkspace::new()));
    assert_eq!(core.previous_unclean(), None);
    core.boot_run();
    assert_eq!(core.previous_unclean(), Some(false));
    assert_eq!(crate::hosts::call(&core, None, "restore.previous", &json!({})), Some(Ok(json!({ "unclean": false }))));
    core.clean_desk();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_failed_save_asks_then_reports_and_cancels_the_quit() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = Arc::new(FakeUi::new().with_main(true));
    ui.answer_confirm(Some(0));
    let workspace = Arc::new(FakeWorkspace::new().online());
    let (core, dir) = with_desk("quit-save-fails", ui.clone(), workspace.clone());
    core.editor_dirty(MAIN, &json!([{"name": "a.ts", "path": "/w/a.ts"}]), &json!(true));
    assert!(!quit_answer(&core));
    assert_eq!(workspace.saves.load(Ordering::SeqCst), 2);
    let asked = lock(&ui.confirms).clone();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].title, QuitText::of(&core.locale()).unsaved_title(1));
    assert_eq!(asked[0].buttons.len(), 3);
    assert_eq!(asked[1].kind, DialogKind::Error);
    assert_eq!(asked[1].buttons.len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn discarding_unsaved_files_goes_on_to_the_quit_prompt() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = Arc::new(FakeUi::new().with_main(true));
    ui.answer_confirm(Some(1));
    let workspace = Arc::new(FakeWorkspace::new().online());
    let (core, dir) = with_desk("quit-discard", ui.clone(), workspace.clone());
    core.editor_dirty(MAIN, &json!([{"name": "a.ts", "path": "/w/a.ts"}]), &json!(false));
    assert!(quit_answer(&core));
    assert_eq!(workspace.saves.load(Ordering::SeqCst), 0);
    assert_eq!(lock(&ui.confirms).len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_quit_asked_from_the_ui_thread_runs_off_it_and_does_not_block() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = Arc::new(FakeUi::new().with_main(true));
    ui.mark_ui_thread();
    ui.answer_confirm(Some(2));
    let workspace = Arc::new(FakeWorkspace::new().online());
    let (core, dir) = with_desk("quit-ui-thread", ui.clone(), workspace.clone());
    core.editor_dirty(MAIN, &json!([{"name": "a.ts", "path": "/w/a.ts"}]), &json!(false));
    let (tx, rx) = mpsc::channel();
    assert!(ui.is_ui_thread());
    assert!(core.confirm_quit(move |ok| {
        let _ = tx.send(ok);
    }));
    assert!(!core.confirm_quit(|_| {}));
    assert_eq!(rx.recv_timeout(Duration::from_secs(20)), Ok(false));
    assert_eq!(ui.confirms_on_ui_thread(), 0);
    assert_eq!(lock(&ui.confirms).len(), 1);
    let (again, rx2) = mpsc::channel();
    assert!(core.confirm_quit(move |ok| {
        let _ = again.send(ok);
    }));
    assert_eq!(rx2.recv_timeout(Duration::from_secs(20)), Ok(false));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn no_quit_is_asked_while_quitting() {
    let (core, dir) = temp_core("quit-quitting");
    core.quitting.store(true, Ordering::SeqCst);
    assert!(!core.confirm_quit(|_| {}));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_native_shell_is_asked_to_save_its_editors_before_quitting() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = Arc::new(FakeUi::new().with_main(true));
    let (core, dir) = temp_core("quit-native-save");
    std::fs::create_dir_all(&dir).unwrap();
    core.attach(ui.clone(), ShellKind::Native(Arc::new(FakeEffects::new())));
    let host: HostCall = Arc::new(|_, method, _| Err(format!("no host for {method}")));
    let on_emit: EmitHook = Arc::new(|_, _| {});
    wire(&core, boot(&env_for(&dir, "9.9.9")), host, on_emit);
    core.editor_dirty(MAIN, &json!([{"name": "a.ts", "path": "/w/a.ts"}]), &json!(true));
    let (replier_core, replier_ui) = (core.clone(), ui.clone());
    let replier = std::thread::spawn(move || {
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            let asked = replier_ui.emitted().into_iter().find(|(_, e, _)| e == crate::workspace::page::SAVE_ALL_EVENT);
            if let Some(id) = asked.and_then(|(_, _, p)| p.as_u64()) {
                let key = crate::workspace::page::save_reply_key(MAIN, id);
                if replier_core.asks().reply(&key, json!(true)) {
                    return true;
                }
            }
            std::thread::yield_now();
        }
        false
    });
    assert!(quit_answer(&core));
    assert!(replier.join().unwrap());
    assert!(lock(&ui.confirms).is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

fn native(tag: &str, ui: Arc<FakeUi>, auto: bool) -> (Arc<HostCore>, PathBuf) {
    let (core, dir) = temp_core(tag);
    std::fs::create_dir_all(&dir).unwrap();
    core.attach(ui, ShellKind::Native(Arc::new(FakeEffects::new())));
    let host: HostCall = Arc::new(|_, method, _| Err(format!("no host for {method}")));
    let on_emit: EmitHook = Arc::new(|_, _| {});
    wire(&core, boot(&env_for(&dir, "9.9.9")), host, on_emit);
    core.editor_dirty(MAIN, &json!([{"name": "a.ts", "path": "/w/a.ts"}]), &json!(auto));
    (core, dir)
}

fn cancelling(answer: usize) -> Arc<FakeUi> {
    let ui = Arc::new(FakeUi::new().with_main(true));
    ui.answer_confirm(Some(answer));
    ui
}

#[test]
fn cancelling_on_an_update_restart_answers_no_and_leaves_no_pending_file() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = cancelling(2);
    let (core, dir) = native("update-cancel", ui.clone(), false);
    *lock(&core.hosts.prepared) = Some(crate::update::Prepared::Nsis(dir.join("setup.exe")));
    let pending = dir.join("pending.json");
    let args = json!({"version": "9.9.10", "pending": {"file": pending.to_string_lossy(), "text": "{}"}});
    assert_eq!(crate::update::call(&core, "update.restart", &args), Some(json!(false)));
    assert!(!pending.exists());
    assert!(!core.quitting.load(Ordering::SeqCst));
    assert_eq!(lock(&ui.confirms).len(), 1);
    assert!(!core.may_leave());
    assert_eq!(lock(&ui.confirms).len(), 2);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn cancelling_on_a_relaunch_keeps_the_app_running() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = cancelling(2);
    let (core, dir) = native("relaunch-cancel", ui.clone(), false);
    core.relaunch();
    assert!(!core.quitting.load(Ordering::SeqCst));
    assert_eq!(lock(&ui.confirms).len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_save_that_never_answers_asks_instead_of_leaving() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = cancelling(2);
    let (core, dir) = native("save-timeout", ui.clone(), true);
    core.set_save_wait(Duration::from_millis(50));
    let start = std::time::Instant::now();
    assert!(!quit_answer(&core));
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_eq!(lock(&ui.confirms).len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_save_answered_no_is_reported_and_cancels() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = cancelling(0);
    let (core, dir) = native("save-false", ui.clone(), false);
    let (replier_core, replier_ui) = (core.clone(), ui.clone());
    let replier = std::thread::spawn(move || {
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            let asked = replier_ui.emitted().into_iter().find(|(_, e, _)| e == crate::workspace::page::SAVE_ALL_EVENT);
            if let Some(id) = asked.and_then(|(_, _, p)| p.as_u64()) {
                if replier_core.asks().reply(&crate::workspace::page::save_reply_key(MAIN, id), json!(false)) {
                    return true;
                }
            }
            std::thread::yield_now();
        }
        false
    });
    assert!(!quit_answer(&core));
    assert!(replier.join().unwrap());
    let asked = lock(&ui.confirms).clone();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[1].kind, DialogKind::Error);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn dirty_editors_are_asked_for_drafts_before_a_relaunch_stops_the_core() {
    if std::env::var(E2E_CONFIRM).is_ok() {
        return;
    }
    let ui = cancelling(1);
    let (core, dir) = native("relaunch-drafts", ui.clone(), false);
    let (replier_core, replier_ui) = (core.clone(), ui.clone());
    let replier = std::thread::spawn(move || {
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            let asked = replier_ui.emitted().into_iter().find(|(_, e, _)| e == crate::workspace::page::DRAFT_FLUSH_EVENT);
            if let Some(id) = asked.and_then(|(_, _, p)| p.as_u64()) {
                let alive = replier_core.call_inside("desk:editor-state", json!([])).is_ok();
                replier_core.asks().reply(&crate::workspace::page::save_reply_key(MAIN, id), json!(true));
                return alive;
            }
            std::thread::yield_now();
        }
        false
    });
    core.relaunch();
    assert!(replier.join().unwrap(), "asked while the core was still up");
    assert!(core.quitting.load(Ordering::SeqCst));
    let _ = std::fs::remove_dir_all(dir);
}
