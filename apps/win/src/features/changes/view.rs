use super::model::{ChangesState, Phase, error_key, kind_tone, line_tone, parse};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, CodeLine, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::git::GitSource;
use crate::vm::tree::project_name;
use gpui::{AnyElement, App, Context, FocusHandle, Focusable, IntoElement, Render, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;
use std::sync::Arc;

pub struct ChangesView {
    repo: String,
    git: Arc<dyn GitSource>,
    state: ChangesState,
    token: u64,
    focus: FocusHandle,
}

impl Focusable for ChangesView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl ChangesView {
    pub fn new(repo: String, git: Arc<dyn GitSource>, cx: &mut Context<Self>) -> ChangesView {
        let mut v = ChangesView { repo, git, state: ChangesState::default(), token: 0, focus: cx.focus_handle() };
        v.load(cx);
        v
    }

    pub fn state(&self) -> &ChangesState {
        &self.state
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        let (git, repo) = (self.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { git.status(&repo) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                if let Some(keep) = v.state.set_files(result) {
                    v.select(&keep.path, true, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn select(&mut self, path: &str, force: bool, cx: &mut Context<Self>) {
        if !force && self.state.selected.as_deref() == Some(path) {
            return;
        }
        let Some(change) = self.state.change(path).cloned() else { return };
        self.state.begin_diff(path);
        self.token += 1;
        let mine = self.token;
        let (git, repo) = (self.git.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { parse(&git.diff(&repo, &change).unwrap_or_default()) });
        cx.spawn(async move |this, cx| {
            let rows = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.token == mine {
                    v.state.set_diff(rows);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn file_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|ix| self.state.files.get(ix).map(|f| (ix, f.clone())))
            .map(|(ix, f)| {
                let sel = self.state.selected.as_deref() == Some(f.path.as_str());
                let path = f.path.clone();
                let name = f.path.rsplit('/').next().unwrap_or(&f.path).to_owned();
                kit::list_row(("chg-file", ix), sel, cx)
                    .tooltip(kit::tip(SharedString::from(f.path.clone())))
                    .child(kit::strong(f.kind.letter(), kind_tone(f.kind), cx).w(Space::LG).flex_none())
                    .child(kit::truncate(SharedString::from(name)))
                    .on_click(cx.listener(move |this, _, _, cx| this.select(&path, false, cx)))
                    .into_any_element()
            })
            .collect()
    }

    fn diff_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let rows = self.state.rows.clone();
        range
            .filter_map(|ix| rows.get(ix).map(|r| (ix, r)))
            .map(|(ix, r)| {
                let gutters = [r.old_line, r.new_line];
                kit::code_line(("chg-row", ix), CodeLine { gutters: &gutters, text: &r.text, tone: line_tone(r.kind), marks: &[], current: None }, cx).into_any_element()
            })
            .collect()
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.state.phase {
            Phase::Loading => return kit::shimmer(6, cx).p(Space::XL).into_any_element(),
            Phase::Empty => return kit::empty_state(Icon::Done, t(cx, "changes.empty.title"), t(cx, "changes.empty.body"), cx).into_any_element(),
            Phase::Failed(e) => return kit::empty_state(Icon::Error, t(cx, "changes.err.title"), t(cx, error_key(e)), cx).into_any_element(),
            Phase::Ready => {}
        }
        let files = uniform_list("chg-files", self.state.files.len(), cx.processor(|this, r: Range<usize>, _, cx| this.file_rows(r, cx))).size_full();
        let diff: AnyElement = if self.state.diff_loading && self.state.rows.is_empty() {
            kit::shimmer(8, cx).p(Space::XL).into_any_element()
        } else {
            uniform_list("chg-diff", self.state.rows.len(), cx.processor(|this, r: Range<usize>, _, cx| this.diff_rows(r, cx))).size_full().into_any_element()
        };
        div().flex().size_full().child(kit::sidebar(cx).w(Size::TREE).child(files)).child(div().flex_1().min_w_0().h_full().py(Space::SM).child(diff)).into_any_element()
    }
}

impl Render for ChangesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.state;
        let summary = t_args(cx, "changes.summary", &[("files", s.files.len().to_string()), ("add", s.added.to_string()), ("del", s.removed.to_string())]);
        let bar = kit::pane_header(cx)
            .child(kit::icon(Icon::Folder, Tone::Tertiary, cx))
            .child(kit::truncate(SharedString::from(project_name(&self.repo))))
            .child(kit::caption(summary, cx))
            .child(kit::icon_button("chg-reload", Icon::Jump, cx).tooltip(kit::tip(t(cx, "changes.reload"))).on_click(cx.listener(|this, _, _, cx| this.load(cx))));
        div().id("changes").track_focus(&self.focus).size_full().flex().flex_col().child(bar).child(div().flex_1().min_h_0().child(self.body(cx)))
    }
}
