use super::model::{Note, is_code, side_number};
use super::view::{ChangesView, Menu};
use crate::vm::comments::{COMMENTS_MAX, CommentTarget, DiffComment, build_prompt, snippet};
use crate::vm::pane_input::AnswerOutcome;
use crate::vm::tree::project_name;
use gpui::{AppContext, Context, Focusable, Window};

impl ChangesView {
    pub(super) fn load_notes(&mut self, cx: &mut Context<Self>) {
        let (notes, repo) = (self.deps.notes.clone(), self.repo.clone());
        let task = cx.background_spawn(async move { notes.load(&repo) });
        cx.spawn(async move |this, cx| {
            let saved = task.await;
            let _ = this.update(cx, |v, cx| {
                if saved.is_empty() {
                    return;
                }
                v.state.restore_comments(saved);
                cx.notify();
            });
        })
        .detach();
    }

    fn persist_notes(&self, cx: &mut Context<Self>) {
        let (notes, repo, list) = (self.deps.notes.clone(), self.repo.clone(), self.state.comments.clone());
        cx.background_spawn(async move { notes.save(&repo, &list) }).detach();
    }

    pub fn click_row(&mut self, ix: usize, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.state.select_row(ix, extend);
        if self.state.sel.is_some() {
            let h = self.comment_input.focus_handle(cx);
            window.focus(&h, cx);
        }
        cx.notify();
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.state.sel = None;
        self.comment_input.update(cx, |i, cx| i.set_text("", cx));
        cx.notify();
    }

    pub fn draft_for_selection(&self) -> Option<DiffComment> {
        let (a, b) = self.state.sel_range()?;
        let path = self.state.selected.clone()?;
        let rows = &self.state.diff.rows;
        let side = self.state.sel_side;
        let picked: Vec<_> = rows.get(a..=b)?.iter().filter(|r| is_code(r.kind) && side.is_none_or(|s| side_number(r, s).is_some())).collect();
        let line = |r: &crate::vm::diff::DiffRow| side.map_or_else(|| r.new_line.or(r.old_line), |s| side_number(r, s));
        Some(DiffComment {
            id: self.state.next_id,
            path,
            start_line: picked.first().and_then(|r| line(r)),
            end_line: picked.last().and_then(|r| line(r)),
            snippet: snippet(picked.iter().map(|r| r.text.as_str())),
            text: String::new(),
            side,
            stale: false,
        })
    }

    pub fn save_comment(&mut self, cx: &mut Context<Self>) {
        let text = self.comment_input.read(cx).text().trim().to_owned();
        if text.is_empty() || self.state.comments.len() >= COMMENTS_MAX {
            return;
        }
        let Some(mut c) = self.draft_for_selection() else { return };
        c.text = text;
        self.state.next_id += 1;
        self.state.comments.push(c);
        self.persist_notes(cx);
        self.clear_selection(cx);
    }

    pub fn remove_comment(&mut self, id: u64, cx: &mut Context<Self>) {
        self.state.comments.retain(|c| c.id != id);
        self.persist_notes(cx);
        cx.notify();
    }

    pub fn clear_comments(&mut self, cx: &mut Context<Self>) {
        self.state.comments.clear();
        self.menu = None;
        self.persist_notes(cx);
        cx.notify();
    }

    pub fn comment_targets(&self, cx: &Context<Self>) -> Vec<CommentTarget> {
        (self.deps.targets)(cx)
    }

    pub fn request_send(&mut self, cx: &mut Context<Self>) {
        if self.state.comments.is_empty() {
            return;
        }
        let targets = self.comment_targets(cx);
        match targets.len() {
            0 => {
                self.state.note = Some(Note::Key("changes.comment.noTarget"));
                cx.notify();
            }
            1 => self.send_to(&targets[0], cx),
            _ => self.toggle_menu(Menu::Targets(targets), cx),
        }
    }

    pub fn send_to(&mut self, target: &CommentTarget, cx: &mut Context<Self>) {
        self.menu = None;
        let (prompt, included) = build_prompt(&self.state.comments, &project_name(&self.repo));
        if self.state.note == Some(Note::Sending) {
            return;
        }
        self.state.note = Some(Note::Sending);
        let (input, session, sent_ids) = (self.deps.input.clone(), target.session.clone(), self.state.comments.iter().take(included).map(|c| c.id).collect::<Vec<_>>());
        cx.spawn(async move |this, cx| {
            let out = cx.background_spawn(async move { input.insert(&session, &prompt) }).await;
            let _ = this.update(cx, |v, cx| {
                v.state.note = Some(match out {
                    AnswerOutcome::Sent => {
                        v.state.comments.retain(|c| !sent_ids.contains(&c.id));
                        v.persist_notes(cx);
                        Note::Sent(sent_ids.len())
                    }
                    AnswerOutcome::Unavailable | AnswerOutcome::TextOnly | AnswerOutcome::Changed | AnswerOutcome::Busy | AnswerOutcome::Draft => {
                        Note::Key("changes.comment.unavailable")
                    }
                    AnswerOutcome::Refused => Note::Key("changes.comment.refused"),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl ChangesView {
    pub fn set_comment_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.comment_input.update(cx, |i, cx| i.set_text(text, cx));
    }

    pub fn set_commit_message(&mut self, text: &str, cx: &mut Context<Self>) {
        self.commit_input.update(cx, |i, cx| i.set_text(text, cx));
    }

    pub fn commit_message<'a>(&self, cx: &'a gpui::App) -> &'a str {
        self.commit_input.read(cx).text()
    }

    pub fn menu(&self) -> Option<&Menu> {
        self.menu.as_ref()
    }
}
