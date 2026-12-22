use super::history::{DiffPane, HistoryView};
use super::history_model::{Slot, Version};
use crate::ui::i18n::{I18n, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, ButtonSize, CodeLine, LineTone, Tone};
use crate::ui::syntax::{Lang, START, tokenize};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::diff::DiffRowKind;
use crate::vm::git_log::local_offset_min;
use core_vm::git_view::long_date_time;
use gpui::{AnyElement, App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;

fn stamp(ms: i64, cx: &App) -> String {
    let locale = cx.global::<I18n>().locale();
    let code = if locale == ui_base::i18n::Locale::Vi { "vi" } else { "en" };
    long_date_time(ms, code, &local_offset_min)
}

fn size_text(n: u64) -> String {
    if n >= 1 << 20 { format!("{:.1} MB", n as f64 / f64::from(1u32 << 20)) } else { format!("{} KB", n.div_ceil(1024)) }
}

pub(crate) fn tone_of(kind: DiffRowKind) -> LineTone {
    match kind {
        DiffRowKind::Added => LineTone::Added,
        DiffRowKind::Removed => LineTone::Removed,
        DiffRowKind::Hunk => LineTone::Hunk,
        DiffRowKind::Meta | DiffRowKind::Note => LineTone::Meta,
        DiffRowKind::Context => LineTone::Plain,
    }
}

impl HistoryView {
    fn version_rows(&self, list: &[Version], range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|ix| list.get(ix).map(|v| (ix, v.clone())))
            .map(|(ix, v)| {
                let picked = self.picks.picked.as_deref() == Some(v.id.as_str());
                let against = self.picks.against.as_deref() == Some(v.id.as_str());
                let (id, other) = (v.id.clone(), v.id.clone());
                let bg = theme(cx).well;
                div()
                    .id(("fh-ver", ix))
                    .debug_selector(move || format!("fh-ver-{ix}"))
                    .w_full()
                    .h(Size::GROUP_HEAD)
                    .flex()
                    .items_center()
                    .gap(Space::XS)
                    .px(Space::SM)
                    .cursor_pointer()
                    .when(picked || against, |d| d.bg(bg))
                    .child(kit::icon(if picked { Icon::Check } else if against { Icon::Diff } else { Icon::History }, Tone::Tertiary, cx))
                    .child(kit::truncate(SharedString::from(stamp(v.time, cx))).flex_1())
                    .child(kit::caption(SharedString::from(size_text(v.size)), cx).flex_none())
                    .child(
                        kit::icon_button(SharedString::from(format!("fh-cmp-{ix}")), Icon::Diff, cx)
                            .debug_selector(move || format!("fh-cmp-{ix}"))
                            .flex_none()
                            .tooltip(kit::tip(t(cx, "filehist.history.compare")))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.compare(&other, cx);
                            })),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.pick(&id, cx)))
                    .into_any_element()
            })
            .collect()
    }

    fn failed(&self, id: &'static str, key: &'static str, retry: fn(&mut Self, &mut Context<Self>), cx: &mut Context<Self>) -> AnyElement {
        kit::empty_state(Icon::Error, t(cx, "filehist.history.err.title"), t(cx, key), cx)
            .child(kit::button(id, Some(Icon::Refresh), t(cx, "filehist.retry"), ButtonKind::Secondary, true, cx).debug_selector(move || id.into()).on_click(cx.listener(move |this, _, _, cx| retry(this, cx))))
            .into_any_element()
    }

    fn list_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match &self.list {
            Slot::Loading => kit::shimmer(8, cx).into_any_element(),
            Slot::Failed(k) => self.failed("fh-retry", k, Self::load, cx),
            Slot::Ready(l) if l.is_empty() => kit::empty_state(Icon::History, t(cx, "filehist.history.empty.title"), t(cx, "filehist.history.empty.body"), cx).into_any_element(),
            Slot::Ready(l) => {
                let list = std::rc::Rc::new(l.clone());
                uniform_list("fh-list", list.len(), cx.processor(move |this: &mut Self, r: Range<usize>, _, cx| this.version_rows(&list, r, cx))).size_full().into_any_element()
            }
        }
    }

    fn diff_line(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let DiffPane::Ready(d) = &self.diff else { return div().into_any_element() };
        let Some(r) = d.rows.get(ix) else { return div().into_any_element() };
        let gutters = [r.old_line, r.new_line];
        let code = matches!(r.kind, DiffRowKind::Added | DiffRowKind::Removed | DiffRowKind::Context);
        let spans = match Lang::detect(&self.path).filter(|_| code) {
            Some(l) => tokenize(l, &r.text, d.states.get(ix).copied().unwrap_or(START)).0,
            None => Vec::new(),
        };
        let line = CodeLine { gutters: &gutters, text: &r.text, tone: tone_of(r.kind), marks: &[], current: None, spans: &spans, wrap: false, selected: false };
        kit::diff_code_line(("fh-line", ix), line, kit::LineExt::default(), cx).into_any_element()
    }

    fn diff_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match &self.diff {
            DiffPane::Idle => div().into_any_element(),
            DiffPane::Loading => kit::shimmer(8, cx).p(Space::XL).into_any_element(),
            DiffPane::Same => kit::empty_state(Icon::Diff, t(cx, "filehist.history.same.title"), t(cx, "filehist.history.same.body"), cx).into_any_element(),
            DiffPane::EolOnly => kit::empty_state(Icon::Diff, t(cx, "filehist.history.eol.title"), t(cx, "filehist.history.eol.body"), cx).into_any_element(),
            DiffPane::Failed(k) => self.failed("fh-diff-retry", k, |v, cx| if matches!(v.current, Slot::Failed(_)) { v.load(cx) } else { v.retry_diff(cx) }, cx),
            DiffPane::Ready(d) => {
                let widest = d.widest;
                let mut scroll = std::mem::take(&mut self.code);
                let view = kit::code_view("fh-diff", widest, false, &mut scroll, cx, |this: &mut Self, ix, _: &mut Window, cx| this.diff_line(ix, cx));
                self.code = scroll;
                view
            }
        }
    }

    fn confirm_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, _) = self.confirm.as_ref()?;
        let when = self.list.ready().and_then(|l| l.iter().find(|v| &v.id == id)).map(|v| stamp(v.time, cx)).unwrap_or_default();
        let text = t_args(cx, "filehist.history.restore.ask", &[("when", when)]);
        Some(
            kit::card(None, cx)
                .debug_selector(|| "fh-confirm".into())
                .m(Space::SM)
                .gap(Space::SM)
                .child(kit::body(text, cx))
                .child(
                    kit::button_row()
                        .child(kit::button("fh-confirm-no", None, t(cx, "filehist.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_restore(cx))))
                        .child(kit::button("fh-confirm-yes", Some(Icon::Undo), t(cx, "filehist.history.restore"), ButtonKind::Primary, true, cx).debug_selector(|| "fh-confirm-yes".into()).on_click(cx.listener(|this, _, _, cx| this.confirm_restore(cx)))),
                )
                .into_any_element(),
        )
    }
}

impl Render for HistoryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = if self.picks.against.is_some() { "filehist.history.diff.two" } else { "filehist.history.diff.now" };
        let head = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .h(Size::GROUP_HEAD)
            .child(kit::icon(Icon::History, Tone::Secondary, cx))
            .child(kit::truncate(t(cx, title)).flex_1())
            .child(kit::button_sized("fh-restore", Some(Icon::Undo), t(cx, "filehist.history.restore"), ButtonKind::Secondary, ButtonSize::Xs, self.restorable(), cx).debug_selector(|| "fh-restore".into()).on_click(cx.listener(|this, _, _, cx| this.ask_restore(cx))))
            .child(kit::icon_button("fh-close", Icon::Close, cx).debug_selector(|| "fh-close".into()).tooltip(kit::tip(t(cx, "filehist.history.close"))).on_click(cx.listener(|this, _, _, cx| this.close(cx))));
        let block = self.current.ready().and_then(|c| c.block);
        let notes: Vec<AnyElement> = [self.note, block].into_iter().flatten().map(|k| kit::notice(t(cx, k), cx).mx(Space::MD).into_any_element()).collect();
        let confirm = self.confirm_bar(cx);
        let list = self.list_panel(cx);
        let diff = self.diff_panel(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(head)
            .children(notes)
            .children(confirm)
            .child(div().h(Size::SHOT_H / 2.0).flex_none().overflow_hidden().child(list))
            .child(div().flex_1().min_h_0().py(Space::SM).child(diff))
    }
}
