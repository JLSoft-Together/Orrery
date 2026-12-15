use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::plan_board::{PlanFile, PlanItem, PlanState, plan_counts, scan, write_toggle};
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use std::collections::BTreeSet;
use std::path::PathBuf;

pub struct PlanBoardView {
    focus: FocusHandle,
    dir: Option<PathBuf>,
    files: Option<Vec<PlanFile>>,
    folded: BTreeSet<String>,
    busy: Option<(String, usize)>,
    error: Option<&'static str>,
}

impl EventEmitter<Dismiss> for PlanBoardView {}

impl Focusable for PlanBoardView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl PlanBoardView {
    pub fn new(dir: Option<String>, cx: &mut Context<Self>) -> PlanBoardView {
        let mut v = PlanBoardView { focus: cx.focus_handle(), dir: dir.map(PathBuf::from), files: None, folded: BTreeSet::new(), busy: None, error: None };
        v.reload(cx);
        v
    }

    pub fn files(&self) -> Option<&[PlanFile]> {
        self.files.as_deref()
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.dir.clone() else {
            self.files = Some(Vec::new());
            return;
        };
        self.files = None;
        let task = cx.background_spawn(async move { scan(&dir) });
        cx.spawn(async move |this, cx| {
            let files = task.await;
            let _ = this.update(cx, |v, cx| {
                v.files = Some(files);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn toggle(&mut self, path: PathBuf, item: &PlanItem, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        let key = path.to_string_lossy().into_owned();
        self.busy = Some((key, item.line));
        self.error = None;
        let (line, checked) = (item.line, item.state == PlanState::Done);
        let task = cx.background_spawn(async move { write_toggle(&path, line, checked) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                v.busy = None;
                if res.is_err() {
                    v.error = Some("plan.stale");
                }
                v.reload(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn file_block(&self, fi: usize, f: &PlanFile, cx: &mut Context<Self>) -> gpui::Div {
        let key = f.path.to_string_lossy().into_owned();
        let folded = self.folded.contains(&key);
        let (done, total) = plan_counts(&f.items);
        let k2 = key.clone();
        let head = kit::list_row(("plan-file", fi), false, cx)
            .child(kit::icon(if folded { Icon::ChevronRight } else { Icon::ChevronDown }, Tone::Tertiary, cx))
            .child(kit::icon(Icon::File, Tone::Secondary, cx))
            .child(kit::truncate(SharedString::from(f.name.clone())).flex_1())
            .child(kit::tag(t_args(cx, "plan.count", &[("done", done.to_string()), ("total", total.to_string())]), cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.folded.remove(&k2) {
                    this.folded.insert(k2.clone());
                }
                cx.notify();
            }));
        let mut col = div().flex().flex_col().child(head);
        if folded {
            return col;
        }
        for (ii, it) in f.items.iter().enumerate() {
            let busy = self.busy.as_ref().is_some_and(|(p, l)| *p == key && *l == it.line);
            let (path, item) = (f.path.clone(), it.clone());
            col = col.child(
                div()
                    .id(SharedString::from(format!("plan-item-{fi}-{ii}")))
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .min_h(Size::OPTION_COMPACT)
                    .pl(Space::X4L + Space::TREE_INDENT * it.depth as f32)
                    .child(
                        kit::checkbox(SharedString::from(format!("plan-check-{fi}-{ii}")), it.state == PlanState::Done, self.busy.is_none(), cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.toggle(path.clone(), &item, cx))),
                    )
                    .child(kit::body(SharedString::from(it.text.clone()), cx).flex_1().min_w_0())
                    .when(busy, |d| d.child(kit::caption(t(cx, "plan.saving"), cx)))
                    .child(kit::caption(SharedString::from(format!(":{}", it.line)), cx)),
            );
        }
        col
    }
}

impl Render for PlanBoardView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let files = self.files.clone();
        let mut body = div().flex().flex_col().gap(Space::MD);
        match files {
            None => body = body.child(kit::shimmer(5, cx)),
            Some(fs) if fs.is_empty() => body = body.child(kit::empty_state(Icon::Checklist, t(cx, "plan.emptyTitle"), t(cx, "plan.emptyBody"), cx)),
            Some(fs) => {
                for (i, f) in fs.iter().enumerate() {
                    body = body.child(self.file_block(i, f, cx));
                }
            }
        }
        if let Some(e) = self.error {
            body = body.child(kit::banner(Icon::Error, crate::vm::status::Status::Error, cx).child(t(cx, e)));
        }
        let where_ = self.dir.as_ref().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let foot = kit::modal_foot(cx)
            .child(kit::caption(SharedString::from(where_), cx).flex_1().min_w_0())
            .child(kit::button("plan-reload", Some(Icon::Refresh), t(cx, "plan.reload"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.reload(cx))))
            .child(kit::button("plan-close", None, t(cx, "res.close"), ButtonKind::Primary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))));
        kit::modal(cx)
            .id("plan-board")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.emit(Dismiss);
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_W)
            .h(Size::MODAL_H)
            .child(kit::modal_head(Icon::Checklist, t(cx, "plan.title"), cx))
            .child(div().id("plan-body").flex_1().min_h_0().overflow_y_scroll().p(Space::XL).child(body))
            .child(foot)
    }
}
