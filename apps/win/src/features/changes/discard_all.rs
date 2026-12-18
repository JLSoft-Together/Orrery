use super::actions::{WriteDone, error_note};
use super::flow::{DiscardAllPlan, discard_all_targets};
use super::model::Confirm;
use super::view::ChangesView;
use crate::vm::git::GitError;
use gpui::{AppContext, Context};

impl ChangesView {
    pub fn request_discard_all(&mut self, cx: &mut Context<Self>) {
        let changes = discard_all_targets(&self.state.files);
        if changes.is_empty() || self.state.busy {
            return;
        }
        self.state.confirm = Some(Confirm::DiscardAll(DiscardAllPlan { changes: changes.clone(), guards: None }));
        self.confirm_seq += 1;
        let mine = self.confirm_seq;
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { changes.iter().map(|c| git.file_guard(&repo, c)).collect::<Result<Vec<u64>, GitError>>() });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.confirm_seq != mine {
                    return;
                }
                let Some(Confirm::DiscardAll(plan)) = v.state.confirm.as_mut() else { return };
                match res {
                    Ok(guards) => plan.guards = Some(guards),
                    Err(e) => {
                        v.state.confirm = None;
                        v.state.note = Some(error_note(&e, cx));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn run_discard_all(&mut self, plan: DiscardAllPlan, cx: &mut Context<Self>) {
        let Some(guards) = plan.guards else { return };
        let changes = plan.changes;
        self.write(cx, move |g, r| {
            let mut first: Option<GitError> = None;
            for (change, seen) in changes.iter().zip(guards) {
                if let Err(e) = g.discard(r, change, seen) {
                    first.get_or_insert(e);
                }
            }
            first.map_or(Ok(WriteDone::Plain), Err)
        });
    }
}
