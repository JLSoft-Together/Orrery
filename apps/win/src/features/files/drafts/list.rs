use super::offer::{DraftRow, mark_shown, parse_rows, stamp, text_of};
use super::queue;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::request;
use crate::vm::status::Status;
use gpui::{AnyElement, App, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, IntoElement, Render, SharedString, Window, div, prelude::*};
use serde_json::json;

#[derive(Clone, Debug, PartialEq)]
pub struct OpenDraft {
    pub root: String,
    pub path: String,
}

pub struct DraftList {
    rows: Option<Vec<DraftRow>>,
    failed: bool,
    confirm: Option<String>,
    copied: Option<(String, bool)>,
    focus: FocusHandle,
}

impl EventEmitter<Dismiss> for DraftList {}
impl EventEmitter<OpenDraft> for DraftList {}

impl Focusable for DraftList {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn split(path: &str) -> (&str, &str) {
    path.rsplit_once(['/', '\\']).map_or(("", path), |(d, n)| (d, n))
}

impl DraftList {
    pub fn new(cx: &mut Context<Self>) -> DraftList {
        let mut v = DraftList { rows: None, failed: false, confirm: None, copied: None, focus: cx.focus_handle() };
        v.load(cx);
        v
    }

    pub fn rows(&self) -> &[DraftRow] {
        self.rows.as_deref().unwrap_or_default()
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.rows = None;
        self.failed = false;
        request(cx, "ccm:draft-list", vec![json!({"live": queue::live_owners(cx)})], |v: &mut DraftList, reply, cx| {
            let rows = parse_rows(&reply);
            v.failed = rows.is_none();
            let rows: Vec<DraftRow> = rows.unwrap_or_default().into_iter().filter(|r| queue::offerable(&r.owner, cx)).collect();
            if !rows.is_empty() {
                mark_shown(None, rows.iter().map(|r| r.owner.clone()).collect(), cx);
            }
            v.rows = Some(rows);
            cx.notify();
        });
    }

    pub fn open(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(r) = self.rows().get(ix) {
            cx.emit(OpenDraft { root: r.root.clone(), path: r.path.clone() });
        }
    }

    fn current(&mut self, ix: usize, cx: &mut Context<Self>) -> Option<DraftRow> {
        let r = self.rows().get(ix).cloned()?;
        if queue::offerable(&r.owner, cx) {
            return Some(r);
        }
        self.load(cx);
        cx.notify();
        None
    }

    pub fn copy(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(r) = self.current(ix, cx) else { return };
        request(cx, "ccm:draft-read", vec![json!({"path": r.path, "owner": r.owner})], move |v: &mut DraftList, reply, cx| {
            let text = text_of(&reply);
            v.copied = Some((r.owner.clone(), text.is_some()));
            if let Some(text) = text {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
            cx.notify();
        });
    }

    pub fn discard(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(r) = self.current(ix, cx) else { return };
        if self.confirm.as_deref() != Some(r.owner.as_str()) {
            self.confirm = Some(r.owner);
            cx.notify();
            return;
        }
        queue::claim(&r.owner, cx);
        queue::push(queue::drop_job(&r.path, &r.owner, r.seq), cx);
        if let Some(rows) = self.rows.as_mut() {
            rows.retain(|x| x.owner != r.owner);
        }
        cx.notify();
    }

    fn row(&self, ix: usize, r: &DraftRow, cx: &mut Context<Self>) -> AnyElement {
        let (folder, name) = split(&r.path);
        let (name, folder) = (crate::vm::share::name(cx, name), crate::vm::share::name(cx, folder));
        let note = match &self.copied {
            Some((o, true)) if *o == r.owner => Some((Icon::Check, Status::Done, "files.draft.copied")),
            Some((o, false)) if *o == r.owner => Some((Icon::Error, Status::Error, "files.draft.failed.short")),
            _ => None,
        };
        let discard = if self.confirm.as_deref() == Some(r.owner.as_str()) { "files.draft.discardConfirm" } else { "files.draft.discard" };
        let mut actions = div().flex().flex_wrap().items_center().gap(Space::SM).child(kit::caption(stamp(r.time, cx), cx));
        if let Some((icon, status, key)) = note {
            actions = actions.child(kit::icon(icon, Tone::Status(status), cx)).child(kit::caption(t(cx, key), cx));
        }
        actions = actions
            .child(div().flex_1())
            .child(kit::button(("drafts-open", ix), Some(Icon::Jump), t(cx, "files.draft.open"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |this, _, _, cx| this.open(ix, cx))))
            .child(kit::button(("drafts-copy", ix), Some(Icon::File), t(cx, "files.draft.copy"), ButtonKind::Ghost, true, cx).on_click(cx.listener(move |this, _, _, cx| this.copy(ix, cx))))
            .child(kit::button(("drafts-discard", ix), Some(Icon::Close), t(cx, discard), ButtonKind::Danger, true, cx).on_click(cx.listener(move |this, _, _, cx| this.discard(ix, cx))));
        div()
            .debug_selector(move || format!("drafts-row-{ix}"))
            .flex()
            .flex_col()
            .min_w_0()
            .gap(Space::XS)
            .py(Space::SM)
            .child(kit::truncate(SharedString::from(name)))
            .child(kit::caption(SharedString::from(folder), cx).truncate())
            .child(actions)
            .into_any_element()
    }
}

impl Render for DraftList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.rows.clone() {
            None => kit::shimmer(4, cx).into_any_element(),
            Some(_) if self.failed => div()
                .flex()
                .flex_col()
                .items_start()
                .gap(Space::MD)
                .child(kit::notice(t(cx, "files.draft.failed.short"), cx))
                .child(kit::button("drafts-retry", Some(Icon::Refresh), t(cx, "files.retry"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.load(cx))))
                .into_any_element(),
            Some(rows) if rows.is_empty() => kit::caption(t(cx, "files.draft.none"), cx).into_any_element(),
            Some(rows) => {
                let list: Vec<AnyElement> = rows.iter().enumerate().map(|(i, r)| self.row(i, r, cx)).collect();
                div().id("drafts-list").max_h(Size::SHOT_H).overflow_y_scroll().flex().flex_col().children(list).into_any_element()
            }
        };
        let count = self.rows().len().to_string();
        let close = kit::button("drafts-close", None, t(cx, "files.draft.close"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss)));
        kit::dialog(Icon::History, t_args(cx, "files.draft.title", &[("count", count)]), body, div().flex().justify_end().child(close), cx)
            .debug_selector(|| "drafts-dialog".into())
            .track_focus(&self.focus)
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}
