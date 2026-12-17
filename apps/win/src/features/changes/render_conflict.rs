use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::git_flow::{MARKERS, MIXED_EOL};
use crate::vm::status::Status;
use core_vm::merge::{ConflictBlock, Pick, Segment};
use gpui::{AnyElement, Context, SharedString, div, prelude::*};

const MAX_CARDS: usize = 40;
const MAX_LINES: usize = 200;

impl ChangesView {
    fn conflict_col(&self, title: SharedString, lines: &[String], cx: &mut Context<Self>) -> AnyElement {
        let shown = lines.iter().take(MAX_LINES).map(String::as_str).collect::<Vec<_>>().join("\n");
        let mut col = div().flex().flex_col().flex_1().min_w(Size::COL_LG).gap(Space::XXS).child(kit::caption(title, cx));
        col = if lines.is_empty() { col.child(kit::caption(t(cx, "changes.conflict.emptySide"), cx)) } else { col.child(kit::code_block(SharedString::from(shown), cx)) };
        if lines.len() > MAX_LINES {
            col = col.child(kit::caption(t_args(cx, "changes.conflict.moreLines", &[("count", (lines.len() - MAX_LINES).to_string())]), cx));
        }
        col.into_any_element()
    }

    fn side_title(&self, key: &str, label: &str, cx: &mut Context<Self>) -> SharedString {
        let name = t(cx, key);
        if label.is_empty() { name } else { SharedString::from(format!("{name} ({label})")) }
    }

    fn conflict_card(&self, ix: usize, b: &ConflictBlock, rev: u64, enabled: bool, cx: &mut Context<Self>) -> AnyElement {
        let title = t_args(cx, "changes.conflict.block", &[("line", b.line.to_string())]);
        let mut head = kit::button_row().child(kit::strong(title, Tone::Primary, cx).flex_1());
        for (slot, key, pick) in [(0usize, "changes.conflict.takeOurs", Pick::Ours), (1, "changes.conflict.takeTheirs", Pick::Theirs), (2, "changes.conflict.takeBoth", Pick::Both)] {
            let button = kit::button(("chg-take", ix * 3 + slot), None, t(cx, key), ButtonKind::Secondary, enabled, cx);
            head = head.child(if enabled { button.on_click(cx.listener(move |this, _, _, cx| this.take(ix, pick, rev, cx))) } else { button });
        }
        if self.open_source.is_some() {
            let line = b.line;
            head = head.child(
                kit::button(("chg-conflict-edit", ix), Some(Icon::Edit), t(cx, "changes.conflict.edit"), ButtonKind::Ghost, true, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.edit_conflict(line, cx))),
            );
        }
        let ours = self.side_title("changes.conflict.ours", &b.ours_label, cx);
        let theirs = self.side_title("changes.conflict.theirs", &b.theirs_label, cx);
        let mut cols = div().flex().flex_wrap().items_start().gap(Space::MD).child(self.conflict_col(ours, &b.ours, cx));
        if let Some(base) = &b.base {
            let title = t(cx, "changes.conflict.base");
            cols = cols.child(self.conflict_col(title, base, cx));
        }
        cols = cols.child(self.conflict_col(theirs, &b.theirs, cx));
        kit::card(None, cx).gap(Space::SM).child(head).child(cols).into_any_element()
    }

    fn conflict_bar(&self, path: &str, title: SharedString, done: bool, cx: &mut Context<Self>) -> AnyElement {
        let (ic, status) = if done { (Icon::Done, Status::Done) } else { (Icon::Error, Status::Waiting) };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .min_h(Size::GROUP_HEAD)
            .child(kit::icon(ic, Tone::Status(status), cx))
            .child(kit::truncate(SharedString::from(path.to_owned())))
            .child(kit::strong(title, Tone::Status(status), cx).flex_none())
            .into_any_element()
    }

    pub(super) fn conflict_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = self.state.flow.conflict.as_ref()?;
        let frame = div().size_full().flex().flex_col();
        if let Some(key) = c.failed {
            return Some(frame.child(kit::empty_state(Icon::Error, t(cx, "changes.conflict.readFailed"), t(cx, key), cx)).into_any_element());
        }
        let Some(doc) = c.doc.clone() else {
            return Some(frame.child(kit::shimmer(8, cx).p(Space::XL)).into_any_element());
        };
        let (left, rev) = (doc.parsed.count, c.rev);
        if left == 0 {
            let ok = !doc.markers && !self.state.busy;
            let button = kit::button("chg-resolved", Some(Icon::Check), t(cx, "changes.conflict.markResolved"), ButtonKind::Primary, ok, cx);
            let button = if ok { button.on_click(cx.listener(move |this, _, _, cx| this.mark_resolved(rev, cx))) } else { button };
            let (hint, title, ic) = if doc.markers { (MARKERS, "changes.conflict.broken", Icon::Error) } else { ("changes.conflict.doneHint", "changes.conflict.none", Icon::Done) };
            let body = kit::empty_state(ic, t(cx, title), t(cx, hint), cx).child(button);
            let bar = self.conflict_bar(&c.path, t(cx, title), !doc.markers, cx);
            return Some(frame.child(bar).child(div().flex_1().min_h_0().child(body)).into_any_element());
        }
        let enabled = !self.state.busy && !doc.mixed;
        let blocks = doc.parsed.segments.iter().filter_map(|s| if let Segment::Conflict { block } = s { Some(block) } else { None });
        let mut list = div().id("chg-conflicts").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(Space::MD).p(Space::MD);
        if doc.mixed {
            list = list.child(kit::notice(t(cx, MIXED_EOL), cx));
        }
        for (ix, block) in blocks.take(MAX_CARDS).enumerate() {
            list = list.child(self.conflict_card(ix, block, rev, enabled, cx));
        }
        if left > MAX_CARDS {
            list = list.child(kit::caption(t_args(cx, "changes.conflict.moreBlocks", &[("count", (left - MAX_CARDS).to_string())]), cx));
        }
        let title = t_args(cx, "changes.conflict.left", &[("count", left.to_string())]);
        let bar = self.conflict_bar(&c.path, title, false, cx);
        Some(frame.child(bar).child(list).into_any_element())
    }
}
