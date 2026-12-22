use crate::features::changes::HeaderParts;
use crate::features::gitremote::GitRemoteView;
use crate::features::worktree::{Activity, ActivityFn, WorktreeView};
use crate::vm::model::VmModel;
use gpui::{App, AppContext, WeakEntity};
use crate::vm::git_process::ProcessGitSource;
use crate::vm::dto::Terminal;
use crate::vm::resume::parse_ms;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn activity(vm: &VmModel) -> Activity {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0);
    activity_of(&vm.state.terminals, now)
}

fn activity_of(terminals: &[Terminal], now: f64) -> Activity {
    let mut act = Activity::default();
    for t in terminals {
        let Some(cwd) = t.cwd.clone() else { continue };
        if t.status != "ended" && t.ended_at.is_none() {
            act.busy.push(cwd.clone());
            act.sessions.push((cwd, now));
        } else {
            let last = [&t.ended_at, &t.last_activity_at].into_iter().flatten().find_map(|s| parse_ms(s));
            act.sessions.push((cwd, last.map_or(now, |ms| ms as f64)));
        }
    }
    act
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_live_sessions_hold_a_worktree() {
        let live = Terminal { cwd: Some("/w/a".into()), status: "waiting".into(), ..Default::default() };
        let ended = Terminal { cwd: Some("/w/b".into()), status: "ended".into(), ended_at: Some("2026-12-20T00:00:00Z".into()), ..Default::default() };
        let vague = Terminal { cwd: Some("/w/c".into()), status: "ended".into(), ..Default::default() };
        let act = activity_of(&[live, ended, vague, Terminal::default()], 5.0);
        assert_eq!(act.busy, ["/w/a"]);
        let at = parse_ms("2026-12-20T00:00:00Z").map(|ms| ms as f64).expect("date");
        assert_eq!(act.sessions, [("/w/a".to_owned(), 5.0), ("/w/b".to_owned(), at), ("/w/c".to_owned(), 5.0)]);
    }
}
