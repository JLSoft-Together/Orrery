use super::model::Phase;
use super::view::ChangesView;
use gpui::{App, Context, Window};
use std::rc::Rc;

pub type OpenDiffFn = Rc<dyn Fn(&str, &str, &mut Window, &mut App)>;

impl ChangesView {
    pub fn set_compact(&mut self, open: OpenDiffFn, cx: &mut Context<Self>) {
        self.compact = Some(open);
        cx.notify();
    }

    pub fn is_compact(&self) -> bool {
        self.compact.is_some()
    }

    pub(super) fn shown_counts(&self) -> Option<(String, usize, usize)> {
        if self.compact.is_some() || self.state.diff_loading || self.state.diff.failed.is_some() {
            return None;
        }
        let path = self.state.selected.clone()?;
        self.is_shown(&path, self.state.side).then_some((path, self.state.added, self.state.removed))
    }

    pub(super) fn pick_file(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.compact.clone() else {
            self.select(path, false, cx);
            return;
        };
        self.state.selected = Some(path.to_owned());
        cx.notify();
        let (repo, path) = (self.repo.clone(), path.to_owned());
        window.defer(cx, move |window, cx| open(&repo, &path, window, cx));
    }

    pub(super) fn settle_wanted(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.compact.is_some() || self.state.phase != Phase::Ready || super::wanted::wanted_file(&self.repo, cx).is_none() {
            return;
        }
        let this = cx.entity();
        window.defer(cx, move |_, cx| {
            this.update(cx, |v, cx| {
                if let Some(path) = super::wanted::take_file(&v.repo, cx).filter(|p| v.state.change(p).is_some()) {
                    v.select(&path, false, cx);
                }
            })
        });
    }
}
