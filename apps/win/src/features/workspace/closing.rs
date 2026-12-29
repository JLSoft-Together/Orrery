use super::layout::TabId;
use super::view::{WorkspaceEvent, WorkspaceView};
use crate::vm::layouts::SavedLayout;
use gpui::{AnyView, App, Context, Window};
use std::collections::HashSet;

pub(super) enum After {
    Close(TabId),
    Restore(Box<SavedLayout>),
}

impl WorkspaceView {
    fn blocker(&self, after: &After, cx: &App) -> Option<(TabId, AnyView)> {
        let doomed: Vec<TabId> = match after {
            After::Close(id) => vec![*id],
            After::Restore(saved) => {
                let vm = self.vm.read(cx);
                let keep: HashSet<TabId> = self.layout.restored(saved, &|id| vm.state_of(id).is_some()).tab_ids().collect();
                self.layout.tab_ids().filter(|id| !keep.contains(id)).collect()
            }
        };
        doomed.into_iter().find_map(|id| self.tools.get(&id).filter(|v| self.panes.unsaved(v, cx)).map(|v| (id, v.clone())))
    }

    pub(super) fn gate(&mut self, after: After, window: &mut Window, cx: &mut Context<Self>) {
        let Some((id, view)) = self.blocker(&after, cx) else {
            self.apply_after(after, window, cx);
            return;
        };
        self.layout.activate(id);
        self.after_change(window, cx);
        let (me, handle) = (cx.weak_entity(), window.window_handle());
        let done = Box::new(move |cx: &mut App| {
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = me.update(cx, |w, cx| w.gate(after, window, cx));
                });
            });
        });
        let panes = self.panes.clone();
        panes.request_close(&view, done, cx);
    }

    fn apply_after(&mut self, after: After, window: &mut Window, cx: &mut Context<Self>) {
        match after {
            After::Close(id) => {
                self.remember(id, cx);
                if !self.layout.close(id) {
                    return;
                }
            }
            After::Restore(saved) => {
                let next = {
                    let vm = self.vm.read(cx);
                    self.layout.restored(&saved, &|id| vm.state_of(id).is_some())
                };
                self.layout = next;
                self.restores += 1;
                self.saved_weights = self.layout.weights();
                if self.saved_weights.len() >= 2 {
                    cx.emit(WorkspaceEvent::Weights(self.saved_weights.clone()));
                }
            }
        }
        self.after_change(window, cx);
    }
}
