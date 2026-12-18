use super::view::LogView;
use crate::vm::git_log::now_ms;
use core_vm::git_refs::REVEAL_MAX_PAGES;
use gpui::{App, Context, Window};
use std::rc::Rc;

pub type OpenCommitFn = Rc<dyn Fn(&str, &str, &mut Window, &mut App)>;

pub fn short_hash(hash: &str) -> String {
    hash.chars().take(7).collect()
}

impl LogView {
    pub fn set_compact(&mut self, open: OpenCommitFn, cx: &mut Context<Self>) {
        self.compact = Some(open);
        cx.notify();
    }

    pub fn is_compact(&self) -> bool {
        self.compact.is_some()
    }

    pub(super) fn pick_commit(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.compact.clone() else {
            self.select_index(ix, cx);
            window.focus(&self.focus, cx);
            return;
        };
        let Some(hash) = self.state.commits.get(ix).map(|c| c.hash.clone()) else { return };
        self.menu = None;
        self.state.selected = Some(hash.clone());
        cx.notify();
        let repo = self.repo.clone();
        window.defer(cx, move |window, cx| open(&repo, &hash, window, cx));
    }

    pub(super) fn settle_wanted(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.compact.is_some() {
            return;
        }
        if self.state.refs.is_some() && self.ops.push.is_none() && super::wanted::wants_push(&self.repo, cx) {
            let this = cx.entity();
            window.defer(cx, move |w, cx| this.update(cx, |v, cx| v.open_wanted_push(w, cx)));
        }
        if self.state.root.is_some() && !self.state.loading && !self.state.revealing() && super::wanted::wants_commit(&self.repo, cx) {
            let this = cx.entity();
            window.defer(cx, move |_, cx| this.update(cx, |v, cx| v.open_wanted_commit(cx)));
        }
    }

    fn open_wanted_commit(&mut self, cx: &mut Context<Self>) {
        let Some(hash) = super::wanted::take_commit(&self.repo, cx) else { return };
        self.menu = None;
        self.ops.revealing = Some(short_hash(&hash));
        let cmds = self.state.reveal(&hash, REVEAL_MAX_PAGES, now_ms(), &super::view::zone());
        self.after_state(cx);
        self.dispatch(cmds, cx);
        self.check_reveal(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::short_hash;

    #[test]
    fn short_hash_keeps_seven_chars() {
        assert_eq!(short_hash("0123456789abcdef"), "0123456");
        assert_eq!(short_hash("abc"), "abc");
    }
}
