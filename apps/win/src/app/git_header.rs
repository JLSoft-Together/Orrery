use crate::features::changes::HeaderParts;
use crate::features::gitremote::GitRemoteView;
use crate::features::worktree::{Activity, ActivityFn, WorktreeView};
use crate::vm::dto::Terminal;
use crate::vm::model::VmModel;
use gpui::{App, AppContext, WeakEntity};
use crate::vm::git_process::ProcessGitSource;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn activity(vm: &VmModel) -> Activity {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0);
    live_activity(&vm.state.terminals, now)
}

pub fn live_activity(terminals: &[Terminal], now: f64) -> Activity {
    let cwds: Vec<String> = terminals.iter().filter(|t| t.ended_at.is_none()).filter_map(|t| t.cwd.clone()).collect();
    Activity { sessions: cwds.iter().map(|c| (c.clone(), now)).collect(), busy: cwds }
}

pub fn activity_fn(vm: WeakEntity<VmModel>) -> ActivityFn {
    Rc::new(move |cx: &App| vm.upgrade().map(|m| activity(m.read(cx))).unwrap_or_default())
}

pub fn parts(repo: &str, act: ActivityFn, cx: &mut App) -> HeaderParts {
    let remote = cx.new(|_| GitRemoteView::new(repo.to_owned()));
    let worktree = cx.new(|cx| {
        let mut w = WorktreeView::new(repo.to_owned(), cx);
        w.set_git(Arc::new(ProcessGitSource::default()));
        w.set_activity(act, cx);
        w
    });
    let target = remote.clone();
    HeaderParts {
        views: vec![remote.into(), worktree.into()],
        on_branch: Rc::new(move |branch, cx| {
            target.update(cx, |r, cx| r.set_branch(branch, cx));
        }),
    }
}
