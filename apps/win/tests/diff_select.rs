use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::ui::kit::{DiffItem, DiffSel, TextPos};
use orrery_win::vm::git::GitSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::rc::Rc;
use std::sync::Arc;

const ROWS: &str = "apps/win/src/features/rail/rows.rs";

fn deps(git: Arc<dyn GitSource>) -> ChangesDeps {
    ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) }
}

fn mount(cx: &mut TestAppContext) -> (gpui::Entity<ChangesView>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let d = deps(Arc::new(SampleGitSource::default()));
    let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), d, cx));
    vcx.run_until_parked();
    view.update(vcx, |v, cx| v.select(ROWS, false, cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn ascii_row(view: &gpui::Entity<ChangesView>, cx: &VisualTestContext) -> (usize, String) {
    view.read_with(cx, |v, _| {
        v.state()
            .diff
            .inline
            .items
            .iter()
            .enumerate()
            .find_map(|(i, it)| match it {
                DiffItem::Row(r) if r.text.len() >= 6 && r.text.is_ascii() => Some((i, r.text.clone())),
                _ => None,
            })
            .expect("an ascii row")
    })
}

#[gpui::test]
fn select_all_copies_plain_rows_in_visible_order(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    let text = view.read_with(cx, |v, _| v.text_selection_string()).expect("text");
    let expect = view.read_with(cx, |v, _| v.state().diff.inline.copy_all());
    assert_eq!(text, expect);
    assert!(!text.contains("@@"));
    assert_eq!(view.update(cx, |v, cx| v.copy_text_selection(cx)), Some(expect));
}

#[gpui::test]
fn partial_selection_copies_only_the_chosen_columns(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    let (ix, text) = ascii_row(&view, cx);
    let sel = DiffSel { anchor: TextPos { item: ix, col: 1 }, head: TextPos { item: ix, col: 4 } };
    view.update(cx, |v, cx| v.set_text_selection(Some(sel), cx));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_string()), Some(text[1..4].to_owned()));
    let reversed = DiffSel { anchor: sel.head, head: sel.anchor };
    view.update(cx, |v, cx| v.set_text_selection(Some(reversed), cx));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_string()), Some(text[1..4].to_owned()));
}

#[gpui::test]
fn caret_and_stale_selections_copy_nothing(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    let (ix, _) = ascii_row(&view, cx);
    view.update(cx, |v, cx| v.set_text_selection(Some(DiffSel::caret(TextPos { item: ix, col: 2 })), cx));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_string()), None);
    assert_eq!(view.update(cx, |v, cx| v.copy_text_selection(cx)), None);
    let stale = DiffSel { anchor: TextPos { item: 9_999, col: 0 }, head: TextPos { item: 10_000, col: 3 } };
    view.update(cx, |v, cx| v.set_text_selection(Some(stale), cx));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_string()), None);
}

#[gpui::test]
fn an_identical_reload_keeps_the_selection_and_another_file_or_clear_drops_it(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    let before = view.read_with(cx, |v, _| v.text_selection_string());
    view.update(cx, |v, cx| v.select(ROWS, true, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_string()), before);
    let other = view.read_with(cx, |v, _| v.state().files.iter().map(|f| f.path.clone()).find(|p| p != ROWS)).expect("another file");
    view.update(cx, |v, cx| v.select(&other, false, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
    view.update(cx, |v, cx| v.select(ROWS, false, cx));
    cx.run_until_parked();
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    view.update(cx, |v, cx| v.clear_text_selection(cx));
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
}
