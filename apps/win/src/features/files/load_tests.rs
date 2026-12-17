use super::*;
use crate::boot::args::StartOpts;
use crate::vm::channels::FakeChannels;
use crate::vm::files::SampleFileSource;
use crate::window::main_win::install_globals;
use gpui::TestAppContext;

fn text(body: &str) -> Option<Arc<dyn Channels>> {
    Some(Arc::new(FakeChannels::default().with("ccm:read-file", json!({"kind": "text", "text": body}))))
}

#[gpui::test]
fn a_result_that_lands_after_a_newer_file_is_dropped(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let (view, cx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    let late = view.update(cx, |v, cx| {
        v.open_file("/r/one.txt", None, cx);
        v.token
    });
    let newer = view.update(cx, |v, cx| {
        v.open_file("/r/two.txt", None, cx);
        v.token
    });
    cx.run_until_parked();
    let landed = |body: &str, path: &str| prepare(text(body), Arc::new(SampleFileSource), path);
    view.update(cx, |v, cx| v.land(newer, landed("two", "/r/two.txt"), cx));
    view.update(cx, |v, cx| v.land(late, landed("one\none\none", "/r/one.txt"), cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.open_path(), v.lines.as_slice()), (Some("/r/two.txt"), ["two".to_owned()].as_slice())));
}
