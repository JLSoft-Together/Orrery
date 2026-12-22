use super::model::{is_code, line_tone};
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, CodeLine, Tone};
use crate::ui::syntax::{Lang, START, tokenize};
use crate::ui::tokens::parts::{CodeView, NoteCard};
use crate::ui::tokens::{Size, Space};
use crate::vm::diff::DiffRowKind;
use crate::vm::git::{GitDiffSide, GitPatchAction};
use crate::vm::status::Status;
use gpui::{AnyElement, ClickEvent, Context, KeyDownEvent, SharedString, Window, div, prelude::*};

impl ChangesView {
    pub(super) fn hunk_buttons(&self, ix: usize, hunk: usize, cx: &mut Context<Self>) -> AnyElement {
        let staged = self.state.side == GitDiffSide::Staged;
        let (key, action) = if staged { ("changes.unstageHunk", GitPatchAction::Unstage) } else { ("changes.stageHunk", GitPatchAction::Stage) };
        let mut row = kit::button_row().flex_none().px(Space::MD).child(
            kit::button_sized(("chg-hk", ix), Some(if staged { Icon::Minus } else { Icon::Plus }), t(cx, key), ButtonKind::Ghost, kit::ButtonSize::Xs, !self.state.busy, cx)
                .h(CodeView::ROW)
                .on_click(cx.listener(move |this, _, _, cx| this.hunk_action(hunk, action, cx))),
        );
        if !staged {
            row = row.child(
                kit::button_sized(("chg-hd", ix), Some(Icon::Undo), t(cx, "changes.discardHunk"), ButtonKind::Ghost, kit::ButtonSize::Xs, !self.state.busy, cx)
                    .h(CodeView::ROW)
                    .on_click(cx.listener(move |this, _, _, cx| this.hunk_action(hunk, GitPatchAction::Discard, cx))),
            );
        }
        row.into_any_element()
    }

    fn meta_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let diff = self.state.diff.clone();
        let Some(r) = diff.rows.get(ix) else { return div().into_any_element() };
        let gutters = [r.old_line, r.new_line];
        let lang = self.state.selected.as_deref().and_then(Lang::detect);
        let spans = match lang {
            Some(l) if is_code(r.kind) => tokenize(l, &r.text, diff.states.get(ix).copied().unwrap_or(START)).0,
            _ => Vec::new(),
        };
        let line = CodeLine {
            gutters: &gutters,
            text: &r.text,
            tone: line_tone(r.kind),
            marks: &[],
            current: None,
            spans: &spans,
            wrap: self.wrap(cx),
            selected: self.state.is_selected(ix),
        };
        let mut el = kit::diff_code_line(("chg-row", ix), line, kit::LineExt::default(), cx);
        if is_code(r.kind) {
            el = el.cursor_pointer().on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| this.click_row(ix, ev.modifiers().shift, window, cx)));
        }
        if let (DiffRowKind::Hunk, Some(Some(h)), true) = (r.kind, diff.hunk_of_row.get(ix), self.state.can_apply_hunks()) {
            el = el.child(self.hunk_buttons(ix, *h, cx));
        }
        el.into_any_element()
    }

    fn file_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.state.current()?.clone();
        let (p1, p2) = (f.path.clone(), f.path.clone());
        let stage_label = if f.staged && !f.unstaged { "changes.unstage" } else { "changes.stage" };
        let mut bar = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .h(Size::GROUP_HEAD)
            .child(kit::icon(Icon::File, Tone::Tertiary, cx))
            .child(kit::truncate(SharedString::from(f.path.clone())).flex_1())
            .child(
                kit::button_sized("chg-file-stage", None, t(cx, stage_label), ButtonKind::Secondary, kit::ButtonSize::Xs, !self.state.busy, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_stage(&p1, cx))),
            );
        if f.unstaged {
            bar = bar.child(
                kit::button_sized("chg-file-discard", Some(Icon::Undo), t(cx, "changes.discard"), ButtonKind::Ghost, kit::ButtonSize::Xs, !self.state.busy, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.request_discard(&p2, cx))),
            );
        }
        Some(bar.into_any_element())
    }

    fn composer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let draft = self.draft_for_selection()?;
        let label = t_args(cx, "changes.comment.on", &[("where", draft.location())]);
        Some(
            kit::card(None, cx)
                .debug_selector(|| "chg-composer".into())
                .m(Space::MD).max_w(NoteCard::MAX_W)
                .gap(Space::SM)
                .child(kit::caption(label, cx))
                .child(div().id("chg-comment-input").on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_comment_key(ev, cx))).child(self.comment_input.clone()))
                .child(
                    kit::button_row()
                        .child(
                            kit::button("chg-cmt-cancel", None, t(cx, "changes.cancel"), ButtonKind::Ghost, true, cx)
                                .on_click(cx.listener(|this, _, _, cx| this.clear_selection(cx))),
                        )
                        .child(
                            kit::button("chg-cmt-save", Some(Icon::Comment), t(cx, "changes.comment.save"), ButtonKind::Primary, true, cx)
                                .on_click(cx.listener(|this, _, _, cx| this.save_comment(cx))),
                        ),
                )
                .into_any_element(),
        )
    }

    fn on_comment_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "enter" => self.save_comment(cx),
            "escape" => self.clear_selection(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn comment_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.state.comments.is_empty() {
            return None;
        }
        let mut list = div().flex().flex_col().gap(Space::XS);
        for c in &self.state.comments {
            let id = c.id;
            let mut row = div().flex().items_start().gap(Space::SM).child(kit::mono(SharedString::from(c.location()), Tone::Secondary, cx).flex_none());
            if c.stale {
                row = row.child(kit::tone_chip(None, t(cx, "changes.comment.stale"), Tone::Status(Status::Waiting), cx));
            }
            row = row
                .child(kit::body(SharedString::from(c.text.clone()), cx).flex_1().min_w_0())
                .child(kit::icon_button(SharedString::from(format!("chg-cmt-x-{id}")), Icon::Close, cx).on_click(cx.listener(move |this, _, _, cx| this.remove_comment(id, cx))));
            list = list.child(row);
        }
        let head = kit::button_row()
            .child(kit::strong(t_args(cx, "changes.comment.count", &[("count", self.state.comments.len().to_string())]), Tone::Primary, cx).flex_1())
            .child(kit::button("chg-cmt-clear", None, t(cx, "changes.comment.clear"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.clear_comments(cx))))
            .child(
                kit::button("chg-cmt-send", Some(Icon::Send), t(cx, "changes.comment.send"), ButtonKind::Primary, true, cx)
                    .tooltip(kit::tip(t(cx, "changes.comment.sendHint")))
                    .on_click(cx.listener(|this, _, _, cx| this.request_send(cx))),
            );
        Some(kit::card(None, cx).debug_selector(|| "chg-notes".into()).m(Space::MD).max_w(NoteCard::MAX_W).gap(Space::SM).child(head).child(list).into_any_element())
    }

    pub fn empty_keys(&self) -> (&'static str, &'static str) {
        match (self.state.side, self.state.current()) {
            (GitDiffSide::Staged, Some(c)) if !c.staged => ("changes.noStaged.title", "changes.noStaged.body"),
            (GitDiffSide::Unstaged, Some(c)) if !c.unstaged => ("changes.noUnstaged.title", "changes.noUnstaged.body"),
            _ => ("changes.noDiff.title", "changes.noDiff.body"),
        }
    }

    pub fn image_diff(&self) -> Option<&gpui::Entity<crate::features::changes::pics::ImageDiff>> {
        self.pics.view()
    }

    pub(super) fn diff_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let note = if self.side_panel(cx).collapsed { self.note_line(cx) } else { None };
        if let Some(panel) = self.conflict_panel(cx) {
            return div().size_full().flex().flex_col().children(note).child(div().flex_1().min_h_0().child(panel)).into_any_element();
        }
        let file = self.state.current().cloned();
        let body: AnyElement = if let Some(pictures) = self.pics.show(&self.repo, file.as_ref(), self.refreshes, cx) {
            pictures
        } else if self.state.diff_loading && self.state.diff.rows.is_empty() {
            kit::shimmer(8, cx).p(Space::XL).into_any_element()
        } else if let Some(key) = self.state.diff.failed {
            kit::empty_state(Icon::Error, t(cx, "changes.diffFailed"), t(cx, key), cx).into_any_element()
        } else if self.state.diff.inline.binary {
            kit::empty_state(Icon::File, t(cx, "changes.binary.title"), t(cx, "changes.binary.body"), cx).into_any_element()
        } else if self.state.diff.rows.is_empty() || (self.state.diff.hidden_imports > 0 && self.state.diff.inline.items.is_empty()) {
            let (title, body) = self.empty_keys();
            kit::empty_state(Icon::Diff, t(cx, title), t(cx, body), cx).id("chg-nodiff").into_any_element()
        } else if self.split_active() {
            self.split_view(cx)
        } else {
            let (widest, wrap) = (self.state.diff.widest, self.wrap(cx));
            let mut scroll = std::mem::take(&mut self.code);
            let view = if self.state.diff.inline.items.is_empty() {
                kit::code_view("chg-diff", widest, wrap, &mut scroll, cx, |this, ix, _: &mut Window, cx| this.meta_row(ix, cx))
            } else {
                kit::code_view("chg-diff", widest, wrap, &mut scroll, cx, |this, ix, _: &mut Window, cx| this.item_row(ix, cx))
            };
            self.code = scroll;
            view
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(note)
            .children(self.file_bar(cx))
            .children(self.opts_note(cx))
            .child(div().flex_1().min_h_0().py(Space::SM).child(self.text_stage(body, cx)))
            .children(self.composer(cx))
            .children(self.comment_bar(cx))
            .into_any_element()
    }
}
