use super::view::FilesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::channels::{Load, request};
use crate::vm::check_problems::{CheckPhase, CheckPick, CheckState, options};
use crate::vm::status::Status;
use crate::vm::{problem_store, share};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, Stateful, div, prelude::*};
use serde_json::json;
use std::path::Path;

#[derive(Default)]
pub(super) struct CheckUi {
    picking: bool,
    list: Load<Vec<CheckPick>>,
    token: u64,
}

fn took(ms: u64) -> String {
    if ms < 60_000 { format!("{:.1}s", ms as f64 / 1000.0) } else { format!("{}m {}s", ms / 60_000, ms / 1000 % 60) }
}

fn strip() -> Stateful<Div> {
    div().id("files-check-strip").debug_selector(|| "files-check-strip".into()).flex_none().flex().flex_wrap().items_center().gap(Space::MD).px(Space::LG).py(Space::XS)
}

impl FilesView {
    pub fn check_state(&self, cx: &gpui::App) -> Option<CheckState> {
        problem_store::store(cx)?.read(cx).check(&self.tree.root).cloned()
    }

    pub fn check_options(&self) -> &[CheckPick] {
        self.check.list.ready().map_or(&[], Vec::as_slice)
    }

    pub fn open_checks(&mut self, cx: &mut Context<Self>) {
        self.check.picking = true;
        self.check.list = Load::Loading;
        self.check.token += 1;
        let (token, root) = (self.check.token, self.tree.root.clone());
        let pubspec = Path::new(&root).join("pubspec.yaml");
        let flutter = cx.background_spawn(async move { pubspec.is_file() });
        cx.spawn(async move |this, cx| {
            let flutter = flutter.await;
            let _ = this.update(cx, |_, cx| {
                request(cx, "ccm:scripts", vec![json!(root)], move |v: &mut FilesView, reply, cx| {
                    if v.check.token == token {
                        v.check.list = match reply {
                            Ok(list) => Load::Ready(options(&list, flutter)),
                            Err(e) => Load::Failed(e),
                        };
                        cx.notify();
                    }
                });
            });
        })
        .detach();
        cx.notify();
    }

    pub fn close_checks(&mut self, cx: &mut Context<Self>) {
        self.check.picking = false;
        self.check.token += 1;
        if let Some(store) = problem_store::store(cx) {
            let root = self.tree.root.clone();
            store.update(cx, |s, cx| s.dismiss_check(&root, cx));
        }
        cx.notify();
    }

    pub fn start_check(&mut self, pick: CheckPick, cx: &mut Context<Self>) {
        let Some(store) = problem_store::store(cx) else { return };
        self.check.picking = false;
        let root = self.tree.root.clone();
        store.update(cx, |s, cx| s.run_check(&root, pick, cx));
        cx.notify();
    }

    pub fn cancel_check(&mut self, cx: &mut Context<Self>) {
        let Some(store) = problem_store::store(cx) else { return };
        let root = self.tree.root.clone();
        store.update(cx, |s, cx| s.cancel_check(&root, cx));
    }

    pub(super) fn check_button(&self, cx: &mut Context<Self>) -> AnyElement {
        kit::toggle_button("files-check", Icon::Checklist, self.check.picking, cx)
            .debug_selector(|| "files-check".into())
            .flex_none()
            .tooltip(kit::tip(t(cx, "files.check.open")))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.check.picking {
                    this.check.picking = false;
                    cx.notify();
                } else {
                    this.open_checks(cx);
                }
            }))
            .into_any_element()
    }

    fn close_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        kit::icon_button("files-check-close", Icon::Close, cx)
            .debug_selector(|| "files-check-close".into())
            .flex_none()
            .tooltip(kit::tip(t(cx, "files.check.close")))
            .on_click(cx.listener(|this, _, _, cx| this.close_checks(cx)))
    }

    fn check_picker(&self, cx: &mut Context<Self>) -> AnyElement {
        let body: AnyElement = match &self.check.list {
            Load::Idle | Load::Loading => div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(kit::caption(t(cx, "files.check.loading"), cx))
                .child(kit::shimmer(2, cx))
                .into_any_element(),
            Load::Failed(_) => div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(Space::MD)
                .child(kit::notice(t(cx, "files.check.loadFailed"), cx))
                .child(kit::button("files-check-retry", Some(Icon::Refresh), t(cx, "files.check.retry"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.open_checks(cx))))
                .into_any_element(),
            Load::Ready(list) if list.is_empty() => div().flex_1().min_w_0().child(kit::caption(t(cx, "files.check.empty"), cx)).into_any_element(),
            Load::Ready(list) => {
                let buttons: Vec<AnyElement> = list
                    .iter()
                    .enumerate()
                    .map(|(ix, p)| {
                        let pick = p.clone();
                        kit::button(("files-check-opt", ix), Some(Icon::Play), SharedString::from(share::shown(cx, &p.name)), ButtonKind::Secondary, true, cx)
                            .debug_selector(move || format!("files-check-opt-{ix}"))
                            .max_w(Size::PEEK_W)
                            .overflow_hidden()
                            .tooltip(kit::tip(SharedString::from(share::shown(cx, &p.run))))
                            .on_click(cx.listener(move |this, _, _, cx| this.start_check(pick.clone(), cx)))
                            .into_any_element()
                    })
                    .collect();
                div()
                    .id("files-check-list")
                    .flex_1()
                    .min_w_0()
                    .max_h(Size::PEEK_W / 2.0)
                    .overflow_y_scroll()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Space::XS)
                    .child(kit::caption(t(cx, "files.check.pick"), cx))
                    .children(buttons)
                    .into_any_element()
            }
        };
        strip().child(body).child(self.close_button(cx)).into_any_element()
    }

    fn check_result(&self, state: CheckState, cx: &mut Context<Self>) -> AnyElement {
        let name = share::shown(cx, &state.pick.name);
        let (errors, warnings) = state.counts();
        let counts = [("name", name.clone()), ("errors", errors.to_string()), ("warnings", warnings.to_string()), ("time", took(state.ms))];
        let (icon, status, text) = match state.phase {
            CheckPhase::Running => (Icon::Working, Status::Working, t_args(cx, if state.cancelling { "files.check.cancelling" } else { "files.check.running" }, &counts)),
            CheckPhase::Passed => (Icon::Done, Status::Done, t_args(cx, "files.check.passed", &counts)),
            CheckPhase::Failed(code) => {
                let mut args = counts.to_vec();
                args.push(("code", code.map_or_else(|| "?".to_owned(), |c| c.to_string())));
                (Icon::Error, Status::Error, t_args(cx, "files.check.failed", &args))
            }
            CheckPhase::TimedOut => (Icon::Waiting, Status::Waiting, t_args(cx, "files.check.timeout", &counts)),
            CheckPhase::Cancelled => (Icon::Stop, Status::Stale, t_args(cx, "files.check.cancelled", &counts)),
            CheckPhase::Refused(key) => (Icon::Error, Status::Error, t(cx, key)),
        };
        let note = match state.phase {
            CheckPhase::Failed(_) if state.errors.is_empty() => Some("files.check.noLocations"),
            _ if state.truncated => Some("files.check.truncated"),
            _ => None,
        };
        let mut row = strip()
            .child(kit::icon(icon, Tone::Status(status), cx).flex_none())
            .child(div().flex_1().min_w_0().child(kit::text(text, Type::SM, Tone::Status(status), cx)))
            .children(note.map(|k| kit::caption(t(cx, k), cx)));
        if state.phase == CheckPhase::Running {
            row = row.child(
                kit::button("files-check-cancel", Some(Icon::Stop), t(cx, "files.check.cancel"), ButtonKind::Secondary, !state.cancelling, cx)
                    .debug_selector(|| "files-check-cancel".into())
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_check(cx))),
            );
        } else {
            let pick = state.pick;
            row = row
                .child(
                    kit::button("files-check-again", Some(Icon::Refresh), t(cx, "files.check.again"), ButtonKind::Secondary, true, cx)
                        .debug_selector(|| "files-check-again".into())
                        .on_click(cx.listener(move |this, _, _, cx| this.start_check(pick.clone(), cx))),
                )
                .child(kit::button("files-check-other", None, t(cx, "files.check.other"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.open_checks(cx))))
                .child(self.close_button(cx));
        }
        row.into_any_element()
    }

    pub(super) fn check_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.check.picking {
            return Some(self.check_picker(cx));
        }
        let state = self.check_state(cx)?;
        Some(self.check_result(state, cx))
    }
}
