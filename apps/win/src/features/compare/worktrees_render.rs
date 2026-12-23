use super::worktrees::{Role, WtCompareView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::fetch::Fetch;
use crate::vm::git_remote::OpError;
use crate::vm::status::Status;
use crate::vm::wt_compare::{DiffEntry, Outcome, Side, error_key, undo_error_key};
use gpui::{AnyElement, App, Context, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*, uniform_list};

fn failure(id: &'static str, e: &OpError, cx: &mut Context<WtCompareView>, retry: fn(&mut WtCompareView, &mut Context<WtCompareView>)) -> AnyElement {
    let text = SharedString::from(format!("{} {}", t(cx, error_key(&e.code)), e.detail.clone().unwrap_or_default()));
    div()
        .flex()
        .items_center()
        .gap(Space::SM)
        .child(kit::banner(Icon::Error, Status::Error, cx).flex_1().min_w_0().child(text))
        .child(kit::button(id, Some(Icon::Refresh), t(cx, "x5.wt.retry"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |this, _, _, cx| retry(this, cx))))
        .into_any_element()
}

fn outcome_line(o: &Outcome, gone: bool, cx: &App) -> gpui::Div {
    match o {
        Outcome::Taken => kit::status_label(Status::Done, t(cx, if gone { "x5.wt.deleted" } else { "x5.wt.taken" }), cx),
        Outcome::Cancelled => div(),
        Outcome::Failed(e) => kit::status_label(Status::Error, t(cx, error_key(&e.code)), cx),
        Outcome::Undone => kit::status_label(Status::Done, t(cx, "x5.wt.undone"), cx),
        Outcome::UndoFailed(e) => kit::status_label(Status::Error, t(cx, undo_error_key(&e.code)), cx),
    }
}

impl WtCompareView {
    fn side_row(&self, ix: usize, s: &Side, cx: &mut Context<Self>) -> AnyElement {
        let free = self.busy().is_none();
        let agents = self.agent_line(s).join(", ");
        let pick = |id: &'static str, role: Role, label: &'static str, cx: &mut Context<Self>| {
            let on = self.picked(role) == Some(s.path.as_str());
            let path = s.path.clone();
            kit::button((id, ix), on.then_some(Icon::Done), t(cx, label), if on { ButtonKind::Secondary } else { ButtonKind::Ghost }, free, cx)
                .debug_selector(move || format!("{id}-{ix}"))
                .when(free, |b| b.on_click(cx.listener(move |this, _, _, cx| this.pick(role, &path, cx))))
        };
        div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(kit::icon(Icon::Branch, Tone::Tertiary, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(kit::strong(SharedString::from(s.branch.clone()), Tone::Primary, cx).truncate())
                    .child(kit::caption(SharedString::from(if agents.is_empty() { s.path.clone() } else { format!("{}  {agents}", s.path) }), cx).truncate()),
            )
            .children(s.main.then(|| kit::tag(t(cx, "x5.wt.main"), cx)))
            .children((s.clean == Some(false)).then(|| kit::status_label(Status::Waiting, t(cx, "x5.wt.uncommitted"), cx)))
            .child(pick("x5-from", Role::From, "x5.wt.from", cx))
            .child(pick("x5-into", Role::Into, "x5.wt.into", cx))
            .into_any_element()
    }

    fn sides_block(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.sides.clone() {
            Fetch::Failed(e) => failure("x5-sides-retry", &e, cx, |v, cx| v.load_sides(cx)),
            Fetch::Ready(s) if s.len() < 2 => kit::empty_state(Icon::Branch, t(cx, "x5.wt.noneTitle"), t(cx, "x5.wt.noneBody"), cx).into_any_element(),
            Fetch::Ready(s) => {
                let rows: Vec<AnyElement> = s.iter().enumerate().map(|(i, s)| self.side_row(i, s, cx)).collect();
                div().id("x5-sides").flex().flex_col().flex_none().gap(Space::XS).max_h(Size::PALETTE_LIST * 0.4).overflow_y_scroll().children(rows).into_any_element()
            }
            _ => kit::shimmer(3, cx).into_any_element(),
        }
    }

    fn direction(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (from, into) = (self.head(Role::From, cx)?, self.head(Role::Into, cx)?);
        let free = self.busy().is_none();
        let lines = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(kit::body(from, cx))
            .child(div().flex().items_center().gap(Space::XS).child(kit::icon(Icon::Edit, Tone::Status(Status::Waiting), cx)).child(kit::strong(into, Tone::Primary, cx).min_w_0()));
        let swap = kit::button("x5-swap", Some(Icon::Refresh), t(cx, "x5.wt.swap"), ButtonKind::Secondary, free, cx).when(free, |b| b.on_click(cx.listener(|this, _, _, cx| this.swap(cx))));
        Some(div().flex().flex_col().flex_none().gap(Space::XS).child(div().flex().items_center().gap(Space::MD).child(lines).child(swap)).child(kit::caption(t(cx, "x5.wt.committedOnly"), cx)).into_any_element())
    }

    fn file_row(&self, ix: usize, f: &DiffEntry, cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx).clone();
        let on = self.selected() == Some(f.path.as_str());
        let path = f.path.clone();
        let note = match self.result(&f.path) {
            Some(o) => outcome_line(o, f.only_in_target(), cx),
            None => kit::caption(SharedString::from(format!("+{} -{}", f.added, f.removed)), cx),
        };
        let hover = th.hover;
        div()
            .id(("x5-file", ix))
            .relative()
            .debug_selector(move || format!("x5-file-{ix}"))
            .flex()
            .flex_col()
            .justify_center()
            .h(Size::RAIL_ICONS + Space::SM)
            .px(Space::SM)
            .cursor_pointer()
            .when(on, |d| d.bg(th.fill))
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| this.select(&path, cx)))
            .children(kit::mark(kit::e2e_part("row", "x5-file", &ix.to_string()), "option").label(f.path.clone()))
            .child(div().flex().items_center().gap(Space::XS).child(kit::tag(f.status.clone(), cx)).child(kit::body(SharedString::from(f.path.clone()), cx).min_w_0().truncate()))
            .child(div().flex().items_center().min_w_0().overflow_hidden().child(note))
            .into_any_element()
    }

    fn files_block(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.files {
            Fetch::Idle => kit::caption(t(cx, "x5.wt.pickBoth"), cx).p(Space::SM).into_any_element(),
            Fetch::Loading => kit::shimmer(5, cx).into_any_element(),
            Fetch::Failed(e) => failure("x5-files-retry", &e.clone(), cx, |v, cx| v.load_files(cx)),
            Fetch::Ready(l) if l.files.is_empty() => kit::empty_state(Icon::Done, t(cx, "x5.wt.sameTitle"), t(cx, "x5.wt.sameBody"), cx).into_any_element(),
            Fetch::Ready(l) => {
                let (count, truncated) = (l.files.len(), l.truncated);
                let rows = uniform_list(
                    "x5-files",
                    count,
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        let files = this.files().get(range.clone()).map(<[DiffEntry]>::to_vec).unwrap_or_default();
                        range.zip(files).map(|(i, f)| this.file_row(i, &f, cx)).collect::<Vec<_>>()
                    }),
                )
                .track_scroll(&self.scroll)
                .flex_1()
                .min_h_0();
                let head = t_args(cx, if truncated { "x5.wt.countCut" } else { "x5.wt.count" }, &[("count", count.to_string())]);
                div().flex().flex_col().size_full().child(kit::caption(head, cx)).child(rows).into_any_element()
            }
        }
    }

    fn preview(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(path) = self.selected().map(str::to_owned) else { return kit::caption(t(cx, "x5.wt.pickFile"), cx).p(Space::SM).into_any_element() };
        let target = self.pair().map(|p| p.into.branch).unwrap_or_default();
        let gone = self.files().iter().any(|f| f.path == path && f.only_in_target());
        let can = self.can_take();
        let label = if gone { "x5.wt.takeDelete" } else { "x5.wt.take" };
        let take = kit::button("x5-take", Some(if gone { Icon::Trash } else { Icon::Download }), t_args(cx, label, &[("branch", target)]), ButtonKind::Danger, can, cx)
            .debug_selector(|| "x5-take".to_owned())
            .when(can, |b| b.on_click(cx.listener(|this, _, _, cx| this.take(cx))));
        let deletes = self.undo_for(&path).is_some_and(|u| u.deletes);
        let undo = self.undo_for(&path).is_some().then(|| {
            let hint = if deletes { "x5.wt.undoHintDeletes" } else { "x5.wt.undoHint" };
            let free = self.can_undo();
            let button = kit::button("x5-undo", Some(Icon::Undo), t(cx, "x5.wt.undo"), ButtonKind::Secondary, free, cx)
                .debug_selector(|| "x5-undo".to_owned())
                .when(free, |b| b.on_click(cx.listener(|this, _, _, cx| this.undo(cx))));
            div().flex().items_center().gap(Space::SM).child(button).child(kit::caption(t(cx, hint), cx).flex_1().min_w_0())
        });
        let body: AnyElement = match &self.patch {
            Fetch::Failed(e) => failure("x5-patch-retry", &e.clone(), cx, |v, cx| {
                if let Some(p) = v.selected().map(str::to_owned) {
                    v.select(&p, cx);
                }
            }),
            Fetch::Ready(p) if p.too_large => kit::banner(Icon::Error, Status::Error, cx).child(t(cx, "x5.wt.tooLarge")).into_any_element(),
            Fetch::Ready(_) => self.diff.element(cx),
            _ => kit::shimmer(5, cx).into_any_element(),
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .gap(Space::XS)
            .child(div().flex().items_center().gap(Space::SM).child(kit::strong(SharedString::from(path.clone()), Tone::Primary, cx).flex_1().min_w_0().truncate()).child(take))
            .child(kit::caption(t(cx, if gone { "x5.wt.onlyTarget" } else { "x5.wt.legend" }), cx))
            .children(self.result(&path).map(|o| outcome_line(o, gone, cx)))
            .children(undo)
            .child(div().flex_1().min_h_0().overflow_hidden().child(body))
            .into_any_element()
    }
}

impl Render for WtCompareView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let two = self.diff.two();
        let sides = self.sides_block(cx);
        let direction = self.direction(cx);
        let split = div()
            .flex()
            .flex_1()
            .min_h_0()
            .gap(Space::MD)
            .child(div().w(Size::TOAST_W * 0.8).flex_none().h_full().overflow_hidden().child(self.files_block(cx)))
            .child(div().flex_1().min_w_0().h_full().overflow_hidden().child(self.preview(cx)));
        let body = div().flex().flex_col().flex_1().min_h_0().gap(Space::MD).p(Space::XL).child(sides).children(direction).child(split);
        let foot = kit::modal_foot(cx)
            .child(kit::button("x5-wt-one", None, t(cx, "x5.diff.one"), if two { ButtonKind::Ghost } else { ButtonKind::Secondary }, true, cx).on_click(cx.listener(|this, _, _, cx| this.set_two(false, cx))))
            .child(kit::button("x5-wt-two", None, t(cx, "x5.diff.two"), if two { ButtonKind::Secondary } else { ButtonKind::Ghost }, true, cx).on_click(cx.listener(|this, _, _, cx| this.set_two(true, cx))))
            .child(div().flex_1())
            .child(kit::button("x5-wt-reload", Some(Icon::Refresh), t(cx, "x5.wt.reload"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| {
                this.load_sides(cx);
                this.load_files(cx);
            })))
            .child(kit::button("x5-wt-close", None, t(cx, "res.close"), ButtonKind::Primary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))));
        kit::modal(cx)
            .id("x5-wt")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.emit(Dismiss);
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_W * 1.3)
            .max_w_full()
            .h(Size::MODAL_H * 1.25)
            .max_h_full()
            .child(kit::modal_head(Icon::Branch, t(cx, "x5.wt.title"), cx))
            .child(body)
            .child(foot)
    }
}
