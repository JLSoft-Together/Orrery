use super::search::{Hit, Phase, RANGES, excerpt};
use super::view::{HistoryEvent, HistoryView};
use super::view_panels::{box_height, link, resume_slot};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, RowFn, Tone, VirtualList};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, ClipboardItem, Context, Div, FontWeight, HighlightStyle, KeyDownEvent, SharedString, StyledText, WeakEntity, div, prelude::*};
use std::collections::HashMap;
use std::rc::Rc;

const HIT_LINES: f32 = 4.0;
const HITS_SHOWN: usize = 4;

struct Ctx {
    hits: Vec<Hit>,
    terms: Vec<String>,
    live: HashMap<String, String>,
    copied: Option<String>,
    view: WeakEntity<HistoryView>,
}

fn snippet(text: &str, terms: &[String], cx: &App) -> Div {
    let line = div().h(Type::SM_LINE).min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(Type::SM).pl(Space::MD);
    if crate::vm::share::is_on(cx) {
        return line.child(SharedString::from(crate::vm::share::HIDDEN));
    }
    let (shown, marks) = excerpt(text, terms);
    let style = HighlightStyle { color: Some(theme(cx).accent), font_weight: Some(FontWeight::BOLD), ..Default::default() };
    line.child(StyledText::new(SharedString::from(shown)).with_highlights(marks.into_iter().map(|r| (r, style)).collect::<Vec<_>>()))
}

fn hit_row(ix: usize, c: &Ctx, cx: &App) -> Div {
    let Some(h) = c.hits.get(ix) else { return div() };
    let folder = crate::vm::tree::project_name(&h.cwd);
    let title = h.title.clone().unwrap_or(folder);
    let age = h.last_at.get(..10).unwrap_or_default().to_owned();
    let mut meta = vec![crate::vm::share::name(cx, &h.cwd)];
    meta.extend(h.branch.as_deref().map(|b| crate::vm::share::name(cx, b)));
    meta.push(age);
    meta.push(t_args(cx, "x2.ps.matches", &[("n", h.matches.to_string())]).to_string());
    let actions = div().flex().flex_none().items_center().gap(Space::XS);
    let actions = match c.live.get(&h.session_id) {
        Some(id) => {
            let (view, id) = (c.view.clone(), id.clone());
            actions.child(link(("hist-hit-open", ix), t(cx, "history.open"), true, cx).on_click(move |_, _, cx| {
                let _ = view.update(cx, |_, cx| cx.emit(HistoryEvent::OpenSession(id.clone())));
            }))
        }
        None => actions.child(resume_slot(ix, &h.session_id, h.cwd_exists.then_some(h.cwd.as_str()), Some("claude"), false, c.view.clone(), cx)),
    };
    let (view, sid) = (c.view.clone(), h.session_id.clone());
    let done = c.copied.as_deref() == Some(h.session_id.as_str());
    let copy = link(("hist-hit-copy", ix), t(cx, if done { "x2.ps.copied" } else { "x2.ps.copyId" }), true, cx).on_click(move |_, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(sid.clone()));
        let _ = view.update(cx, |v, cx| {
            v.copied = Some(sid.clone());
            cx.notify();
        });
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .gap(Space::MD)
                .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &title)))))
                .child(actions.child(copy)),
        )
        .child(kit::caption(SharedString::from(meta.join(", ")), cx).overflow_hidden().whitespace_nowrap().text_ellipsis())
        .children(h.snippets.iter().take(3).map(|s| snippet(s, &c.terms, cx)))
}

impl HistoryView {
    fn status_text(&self, cx: &App) -> Option<(Icon, Tone, SharedString)> {
        let s = &self.search;
        let n = s.hits.len().to_string();
        let error = Tone::Status(crate::vm::status::Status::Error);
        Some(match s.phase {
            Phase::Idle => return None,
            Phase::Running if s.files_total > 0 => (Icon::Refresh, Tone::Tertiary, t_args(cx, "x2.ps.scanning", &[("done", s.files_done.to_string()), ("total", s.files_total.to_string())])),
            Phase::Running => (Icon::Refresh, Tone::Tertiary, t(cx, "x2.ps.listing")),
            Phase::Done => (Icon::Done, Tone::Tertiary, t_args(cx, if s.hits.len() == 1 { "x2.ps.found.one" } else { "x2.ps.found" }, &[("n", n), ("total", s.files_total.to_string())])),
            Phase::Capped => (Icon::Done, Tone::Tertiary, t_args(cx, "x2.ps.capped", &[("n", n)])),
            Phase::Cancelled => (Icon::Stop, Tone::Tertiary, t(cx, "x2.ps.cancelled")),
            Phase::Failed => (Icon::Error, error, t(cx, "x2.ps.failed")),
        })
    }

    pub(super) fn search_card(&self, cx: &mut Context<Self>) -> Div {
        let mut ranges = kit::segmented(cx);
        for days in RANGES {
            let label = if days == 0 { t(cx, "x2.ps.allTime") } else { t_args(cx, "x2.ps.days", &[("n", days.to_string())]) };
            ranges = ranges.child(kit::segment(("hist-range", days as usize), label, self.search.days == days, cx).on_click(cx.listener(move |this, _, _, cx| this.set_days(days, cx))));
        }
        let go = if self.search.running() {
            kit::button("hist-ps-cancel", Some(Icon::Close), t(cx, "x2.ps.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_search(cx)))
        } else {
            let can = self.search.can_run();
            kit::button("hist-ps-go", Some(Icon::Search), t(cx, "x2.ps.search"), ButtonKind::Secondary, can, cx).on_click(cx.listener(|this, _, _, cx| this.run_search(cx)))
        };
        let controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::MD)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
                "enter" if this.search.can_run() => this.run_search(cx),
                "escape" if this.search.running() => this.cancel_search(cx),
                _ => {}
            }))
            .child(div().flex_1().min_w(Size::COL_LG).child(self.prompt.clone()))
            .child(ranges)
            .child(go);
        let mut col = kit::section(t(cx, "x2.ps.title"), cx).debug_selector(|| "page.history.prompts".into()).child(controls);
        if let Some((ic, tone, text)) = self.status_text(cx) {
            col = col.child(div().flex().items_center().gap(Space::SM).child(kit::icon(ic, tone, cx)).child(kit::caption(text, cx)));
        }
        if self.search.running() {
            col = col.child(div().flex().w(Size::COL_LG).child(kit::bar(self.search.progress(), Tone::Accent, cx)));
        }
        let count = self.search.hits.len();
        if count == 0 {
            return match self.search.phase {
                Phase::Done | Phase::Capped => col.child(kit::caption(t(cx, "x2.ps.none"), cx)),
                Phase::Running => col.child(kit::shimmer(3, cx)),
                _ => col,
            };
        }
        let live = self.data.all.iter().filter(|r| r.live).filter_map(|r| Some((r.session_id.clone()?, r.id.clone()))).collect();
        let c = Rc::new(Ctx { hits: self.search.hits.clone(), terms: self.search.terms(), live, copied: self.copied.clone(), view: cx.entity().downgrade() });
        let row_h = Size::ROW * HIT_LINES;
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| hit_row(ix, &c, cx).into_any_element());
        let list = VirtualList::new("history-hits", count, row_h, self.scrolls.hits.clone(), row);
        col.child(div().h(box_height(count, row_h, HITS_SHOWN)).child(list))
    }
}
