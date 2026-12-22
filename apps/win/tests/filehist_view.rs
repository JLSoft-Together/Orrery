use super::files_w5_kit;

use files_w5_kit::paint;
use gpui::{Entity, Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{FilesView, Viewer};
use orrery_win::features::files::filehist::{DiffPane, HistoryView, history_model::Slot};
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, Reply, publish};
use orrery_win::ui::kit::code_text_left;
use orrery_win::vm::files::LocalFileSource;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

type Saved = (String, i64, String);

#[derive(Default)]
struct Core {
    files: Mutex<BTreeMap<String, (String, f64)>>,
    versions: Mutex<BTreeMap<String, Vec<Saved>>>,
    log: Mutex<Vec<(String, Value)>>,
    blame: Mutex<Option<Value>>,
    clock: Mutex<f64>,
    refuse_history: Mutex<bool>,
    drop_write: Mutex<bool>,
    cancels: Mutex<u32>,
}

fn committed(hash: &str, lines: usize) -> Value {
    json!({"ok": true, "root": "/r", "commits": {hash: {"author": "Ann", "time": 1000, "summary": "s"}}, "lines": vec![hash; lines]})
}

impl Core {
    fn put(&self, path: &str, text: &str) {
        let mut c = self.clock.lock();
        *c += 10.0;
        self.files.lock().insert(path.to_owned(), (text.to_owned(), *c));
    }

    fn text(&self, path: &str) -> String {
        self.files.lock()[path].0.clone()
    }

    fn calls(&self, channel: &str) -> Vec<Value> {
        self.log.lock().iter().filter(|(c, _)| c == channel).map(|(_, a)| a.clone()).collect()
    }
}

impl Channels for Core {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let a = args.first().cloned().unwrap_or(Value::Null);
        self.log.lock().push((channel.to_owned(), a.clone()));
        let s = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        match channel {
            "ccm:list-dir" => Ok(json!([])),
            "ccm:watch" | "ccm:unwatch" => Ok(json!(true)),
            "ccm:read-file" => Ok(match self.files.lock().get(a.as_str().unwrap_or_default()) {
                Some((t, m)) => json!({"kind": "text", "text": t.trim_start_matches('\u{feff}'), "size": t.len(), "mtimeMs": m}),
                None => json!({"kind": "missing"}),
            }),
            "ccm:lh-list" => {
                if *self.refuse_history.lock() {
                    return Ok(json!({"ok": false, "error": "denied"}));
                }
                let rows: Vec<Value> = self.versions.lock().get(a.as_str().unwrap_or_default()).into_iter().flatten().map(|(id, time, t)| json!({"id": id, "time": time, "size": t.len()})).collect();
                Ok(json!({"ok": true, "versions": rows}))
            }
            "ccm:lh-read" => {
                let found = self.versions.lock().get(&s("path")).and_then(|v| v.iter().find(|r| r.0 == s("id")).cloned());
                Ok(match found {
                    Some((_, time, text)) => json!({"ok": true, "text": text, "time": time}),
                    None => json!({"ok": false, "error": "missing"}),
                })
            }
            "ccm:file-write" => {
                let p = s("path");
                let current = self.files.lock()[&p].1;
                if a["expectedMtime"].as_f64().is_some_and(|e| (current - e).abs() > 0.5) {
                    return Ok(json!({"ok": false, "error": "conflict"}));
                }
                if *self.drop_write.lock() {
                    return Err(ChannelError::Offline);
                }
                let old = self.text(&p);
                let nl = if old.contains("\r\n") { "\r\n" } else { "\n" };
                let body = s("text").replace("\r\n", "\n").replace('\n', nl);
                let bom = if old.starts_with('\u{feff}') { "\u{feff}" } else { "" };
                self.put(&p, &format!("{bom}{body}"));
                Ok(json!({"ok": true}))
            }
            "ccm:git-blame" => {
                let mut cancels = self.cancels.lock();
                if *cancels > 0 {
                    *cancels -= 1;
                    return Ok(json!({"ok": false, "error": "cancelled"}));
                }
                Ok(self.blame.lock().clone().unwrap_or(json!({"ok": false, "error": "untracked"})))
            }
            _ => Err(ChannelError::NotPorted(channel.to_owned())),
        }
    }
}

fn world(cx: &mut TestAppContext) -> (Arc<Core>, Entity<FilesView>, &mut VisualTestContext) {
    let core = Arc::new(Core::default());
    core.put("/r/a.rs", "one\ntwo\n");
    core.put("/r/b.rs", "bee\n");
    core.versions.lock().insert("/r/a.rs".into(), vec![("2".into(), 2_000, "one\n".into()), ("1".into(), 1_000, "zero\n".into())]);
    let hub: Arc<dyn Channels> = core.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, cx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
    cx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(800.0)));
    view.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.viewer().clone()), Viewer::Text);
    (core, view, cx)
}

fn history(view: &Entity<FilesView>, cx: &mut VisualTestContext) -> Entity<HistoryView> {
    view.update(cx, |v, cx| v.toggle_history(cx));
    paint(cx);
    view.read_with(cx, |v, _| v.history_view().cloned()).expect("history")
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    paint(cx);
    let at = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn counts(h: &Entity<HistoryView>, cx: &mut VisualTestContext) -> Option<(usize, usize)> {
    h.read_with(cx, |h, _| match h.diff() {
        DiffPane::Ready(d) => Some((d.added, d.removed)),
        _ => None,
    })
}

#[gpui::test]
fn the_newest_version_is_diffed_against_the_file_and_two_versions_against_each_other(cx: &mut TestAppContext) {
    let (_, view, cx) = world(cx);
    let h = history(&view, cx);
    assert_eq!(counts(&h, cx), Some((1, 0)));
    click(cx, "fh-ver-1");
    assert_eq!(counts(&h, cx), Some((2, 1)));
    click(cx, "fh-ver-0");
    click(cx, "fh-cmp-1");
    assert_eq!(counts(&h, cx), Some((1, 1)));
    assert!(!h.read_with(cx, |h, _| h.restorable()), "two versions picked, nothing to restore");
}

#[gpui::test]
fn restore_asks_once_and_writes_with_the_mtime_that_was_read(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    let h = history(&view, cx);
    let mtime = core.files.lock()["/r/a.rs"].1;
    click(cx, "fh-restore");
    assert!(core.calls("ccm:file-write").is_empty());
    click(cx, "fh-confirm-yes");
    let writes = core.calls("ccm:file-write");
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0]["expectedMtime"].as_f64(), Some(mtime));
    assert_eq!(core.text("/r/a.rs"), "one\n");
    assert_eq!(h.read_with(cx, |h, _| h.note()), Some("filehist.history.restore.done"));
    assert!(h.read_with(cx, |h, _| matches!(h.diff(), DiffPane::Same)));
}

#[gpui::test]
fn a_file_changed_after_it_was_read_is_never_overwritten(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    let h = history(&view, cx);
    click(cx, "fh-restore");
    core.put("/r/a.rs", "someone else\n");
    click(cx, "fh-confirm-yes");
    assert_eq!(core.text("/r/a.rs"), "someone else\n");
    assert_eq!(h.read_with(cx, |h, _| h.note()), Some("filehist.history.restore.changed"));

    click(cx, "fh-restore");
    core.put("/r/a.rs", "again\n");
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"root": "/r", "tokens": [], "paths": ["/r/a.rs"]}), cx));
    cx.run_until_parked();
    assert!(!h.read_with(cx, |h, _| h.confirming()), "the question is withdrawn when the file moves");
    assert_eq!(core.calls("ccm:file-write").len(), 1);
}

#[gpui::test]
fn a_late_history_reply_of_the_old_file_is_dropped(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    view.update(cx, |v, cx| {
        v.toggle_history(cx);
        v.open_file("/r/b.rs", None, cx);
    });
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.history_view().is_none() && v.open_path() == Some("/r/b.rs")));
    let h = history(&view, cx);
    assert_eq!(h.read_with(cx, |h, _| h.path().to_owned()), "/r/b.rs");
    assert!(h.read_with(cx, |h, _| h.list().ready().is_some_and(Vec::is_empty)));
    assert!(core.calls("ccm:file-write").is_empty());
}

#[gpui::test]
fn loading_timeout_and_refusal_states_have_a_retry(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    view.update(cx, |v, cx| v.toggle_history(cx));
    let h = view.read_with(cx, |v, _| v.history_view().cloned()).expect("history");
    assert!(h.read_with(cx, |h, _| *h.list() == Slot::Loading && *h.current() == Slot::Loading));
    h.update(cx, HistoryView::time_out);
    cx.run_until_parked();
    assert_eq!(h.read_with(cx, |h, _| h.list().clone()), Slot::Failed("filehist.timeout"), "late replies stay dropped");
    click(cx, "fh-retry");
    assert!(h.read_with(cx, |h, _| h.list().ready().is_some_and(|l| l.len() == 2)));

    *core.refuse_history.lock() = true;
    h.update(cx, HistoryView::load);
    cx.run_until_parked();
    assert_eq!(h.read_with(cx, |h, _| h.list().clone()), Slot::Failed("filehist.history.err.denied"));
    click(cx, "fh-close");
    assert!(view.read_with(cx, |v, _| v.history_view().is_none()));
}

#[gpui::test]
fn blame_cells_open_the_commit_and_failures_are_spelled_out(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    let opened: std::rc::Rc<std::cell::RefCell<Vec<(String, String)>>> = Default::default();
    let seen = opened.clone();
    view.update(cx, |v, _| v.set_open_commit(std::rc::Rc::new(move |r: &str, h: &str, _: &mut gpui::App| seen.borrow_mut().push((r.to_owned(), h.to_owned())))));
    click(cx, "files-blame");
    paint(cx);
    assert!(cx.debug_bounds("files-blame-error").is_some(), "untracked file says so");

    let hash = "a".repeat(40);
    *core.blame.lock() = Some(json!({"ok": true, "root": "/r", "commits": {hash.clone(): {"author": "Ann", "time": 1000, "summary": "s"}}, "lines": [hash.clone(), ""]}));
    click(cx, "files-blame-retry");
    click(cx, "fv-blame-0");
    click(cx, "fv-blame-1");
    assert_eq!(*opened.borrow(), vec![("/r".to_owned(), hash)], "the uncommitted line opens nothing");

    click(cx, "files-blame");
    paint(cx);
    assert!(view.read_with(cx, |v, _| !v.blame_on() && v.blame_column().is_none()));
}

#[gpui::test]
fn blame_follows_the_open_file_and_drops_the_late_reply(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    view.update(cx, |v, cx| {
        v.toggle_blame(cx);
        v.open_file("/r/b.rs", None, cx);
    });
    cx.run_until_parked();
    let column = view.read_with(cx, |v, _| v.blame_column().cloned()).expect("column");
    assert_eq!(column.read_with(cx, |c, _| c.path().to_owned()), "/r/b.rs");
    column.update(cx, |c, cx| {
        c.retry(cx);
        c.time_out(cx);
    });
    cx.run_until_parked();
    assert_eq!(column.read_with(cx, |c, _| c.state().clone()), Slot::Failed("filehist.timeout"));
    assert!(core.calls("ccm:git-blame").len() >= 2);
}

#[gpui::test]
fn restoring_over_crlf_and_bom_keeps_them_and_an_eol_only_version_is_not_restorable(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    core.put("/r/a.rs", "\u{feff}one\r\ntwo\r\n");
    core.versions.lock().insert("/r/a.rs".into(), vec![("2".into(), 2_000, "one\ntwo\n".into()), ("1".into(), 1_000, "zero\n".into())]);
    let h = history(&view, cx);
    assert!(h.read_with(cx, |h, _| matches!(h.diff(), DiffPane::EolOnly) && !h.restorable()));
    click(cx, "fh-ver-1");
    assert_eq!(counts(&h, cx), Some((2, 1)), "line endings do not show up as changes");
    click(cx, "fh-restore");
    click(cx, "fh-confirm-yes");
    assert_eq!(core.text("/r/a.rs"), "\u{feff}zero\r\n");
    assert_eq!(core.calls("ccm:file-write")[0]["requireHistory"], json!(true));
}

#[gpui::test]
fn the_result_of_a_restore_still_reaches_the_user_after_the_panel_is_gone(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    let said: std::rc::Rc<std::cell::RefCell<Vec<String>>> = Default::default();
    let seen = said.clone();
    view.update(cx, |v, _| v.set_notice(std::rc::Rc::new(move |text: String, _: &mut gpui::App| seen.borrow_mut().push(text))));
    let h = history(&view, cx);
    h.update(cx, |h, cx| {
        h.ask_restore(cx);
        h.confirm_restore(cx);
    });
    drop(h);
    view.update(cx, |v, cx| v.open_file("/r/b.rs", None, cx));
    cx.run_until_parked();
    assert_eq!(said.borrow().len(), 1);
    assert!(said.borrow()[0].starts_with("a.rs: "));

    view.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    cx.run_until_parked();
    core.put("/r/a.rs", "other\n");
    *core.drop_write.lock() = true;
    let h = history(&view, cx);
    click(cx, "fh-restore");
    click(cx, "fh-confirm-yes");
    assert_eq!(h.read_with(cx, |h, _| h.note()), Some("filehist.history.restore.unknown"));
    assert_eq!(said.borrow().len(), 1, "a visible panel needs no toast");
}

#[gpui::test]
fn a_cancelled_blame_is_asked_again_once(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    *core.blame.lock() = Some(committed(&"a".repeat(40), 2));
    *core.cancels.lock() = 1;
    view.update(cx, |v, cx| v.toggle_blame(cx));
    cx.run_until_parked();
    let column = view.read_with(cx, |v, _| v.blame_column().cloned()).expect("column");
    assert!(column.read_with(cx, |c, _| c.state().ready().is_some()));
    assert_eq!(core.calls("ccm:git-blame").len(), 2);
    *core.cancels.lock() = 2;
    column.update(cx, |c, cx| c.load(cx));
    cx.run_until_parked();
    assert!(column.read_with(cx, |c, _| matches!(c.state(), Slot::Failed(_))));
    assert_eq!(core.calls("ccm:git-blame").len(), 4);
}

#[gpui::test]
fn blame_reloads_after_a_commit_and_a_burst_of_ticks_is_one_queued_run(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    let watcher = Arc::new(ManualWatcher::default());
    view.update(cx, |v, _| v.set_repo_watcher(watcher.clone()));
    view.update(cx, |v, cx| v.toggle_blame(cx));
    cx.run_until_parked();
    let column = view.read_with(cx, |v, _| v.blame_column().cloned()).expect("column");
    *core.blame.lock() = Some(committed(&"b".repeat(40), 2));
    watcher.fire();
    cx.run_until_parked();
    assert!(column.read_with(cx, |c, _| c.state().ready().is_some()));
    let before = core.calls("ccm:git-blame").len();
    column.update(cx, |c, cx| {
        c.load(cx);
        for _ in 0..20 {
            c.refresh(cx);
        }
        assert!(matches!(c.state(), Slot::Loading), "the old column is not kept while the file reloads");
    });
    cx.run_until_parked();
    assert_eq!(core.calls("ccm:git-blame").len(), before + 2);
}

#[gpui::test]
fn blame_is_only_asked_for_text_files(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    view.update(cx, |v, cx| v.toggle_blame(cx));
    cx.run_until_parked();
    let before = core.calls("ccm:git-blame").len();
    view.update(cx, |v, cx| v.open_file("/r/gone.rs", None, cx));
    cx.run_until_parked();
    assert_eq!(core.calls("ccm:git-blame").len(), before);
    assert!(view.read_with(cx, |v, _| v.blame_column().is_none()));
}

#[gpui::test]
fn dragging_selects_the_right_text_with_the_blame_column_and_the_target_row_stays_full_width(cx: &mut TestAppContext) {
    let (core, view, cx) = world(cx);
    *core.blame.lock() = Some(committed(&"a".repeat(40), 3));
    view.update(cx, |v, cx| {
        v.open_file("/r/a.rs", Some(1), cx);
        v.toggle_blame(cx);
    });
    paint(cx);
    paint(cx);
    let area = view.read_with(cx, |v, _| v.code_bounds());
    let cell = cx.debug_bounds("fv-blame-0").expect("cell");
    let line = cx.debug_bounds("fv-blame-line-0").expect("line");
    assert!(line.size.width >= area.size.width - cell.size.width - gpui::px(1.0), "target fill reaches the edge: {line:?} in {area:?}");

    let row = f32::from(orrery_win::ui::tokens::parts::CodeView::ROW);
    let from = gpui::point(area.origin.x + cell.size.width + code_text_left() + gpui::px(1.0), area.origin.y + gpui::px(row * 0.5));
    let to = gpui::point(area.origin.x + area.size.width - gpui::px(40.0), area.origin.y + gpui::px(row * 1.5));
    cx.simulate_event(MouseDownEvent { position: from, modifiers: Modifiers::none(), button: MouseButton::Left, click_count: 1, first_mouse: false });
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_string()).as_deref(), Some("one\ntwo"));
}
