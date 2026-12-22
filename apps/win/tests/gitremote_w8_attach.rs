use super::git_support;
use super::w8_support;

use git_support::{Repo, mount};
use gpui::TestAppContext;
use orrery_win::app::git_header;
use orrery_win::vm::channels::{ChannelHub, Channels};
use orrery_win::vm::git_process::ProcessGitSource;
use serde_json::json;
use std::sync::Arc;
use w8_support::Script;

#[gpui::test]
fn the_changes_header_asks_for_the_pr_of_the_current_branch_and_the_worktrees_of_the_repo(cx: &mut TestAppContext) {
    let r = Repo::new("w8-attach");
    r.write("a.txt", "1\n");
    r.save("base");
    r.git(&["checkout", "-q", "-b", "feat/x"]);
    r.write("a.txt", "2\n");
    let hub = Script::new();
    hub.when(|ch, a| match (ch, a["op"].as_str()) {
        ("ccm:gh-pr", Some("find")) => Some(json!({ "ok": true, "pr": { "number": 7, "title": "T", "url": "https://github.com/o/r/pull/7", "state": "open", "draft": false, "head": "feat/x", "headSha": "0123456789abcdef0123456789abcdef01234567", "base": "main", "mergeable": true, "mergeableState": "clean" } })),
        ("ccm:gh-ci", Some("status")) => Some(json!({ "ok": true, "state": "pending", "sha": "0123456789abcdef0123456789abcdef01234567", "runs": [] })),
        ("ccm:wt-sweep", Some("scan")) => Some(json!({ "ok": true, "repos": [], "idleDays": 14.0 })),
        _ => None,
    });
    let shared: Arc<dyn Channels> = hub.clone();
    cx.update(|cx| cx.set_global(ChannelHub(shared)));
    let (view, vcx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    let parts = vcx.update(|_, cx| git_header::parts(&r.path(), std::rc::Rc::new(|_| Default::default()), cx));
    view.update(vcx, |v, cx| {
        v.set_header(parts);
        v.load(cx);
    });
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert_eq!(hub.of("ccm:gh-pr")[0]["head"], "feat/x");
    assert_eq!(hub.of("ccm:gh-pr")[0]["root"], r.path());
    assert_eq!(hub.of("ccm:wt-sweep")[0]["roots"], json!([r.path()]));
    assert!(vcx.debug_bounds("w8-pr").is_some());
    assert!(vcx.debug_bounds("w8-ci").is_some());
}
