use super::common::{column, failed_box, line, note_box};
use super::organize::{OrganizeView, Tab};
use super::snap::when;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, ButtonSize, Dismiss};
use crate::ui::tokens::parts::Dialog;
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::Load;
use crate::vm::disk_fmt::{count_text, format_size};
use crate::vm::disk_organize::{self as org, State};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Div, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};

const TABS: [(Tab, &str, &str); 5] = [
    (Tab::Sources, "org-tab-sources", "disk.organize.sources"),
    (Tab::Rules, "org-tab-rules", "disk.organize.rules.title"),
    (Tab::Plan, "org-tab-plan", "disk.organize.plan"),
    (Tab::Runs, "org-tab-runs", "disk.organize.runs"),
    (Tab::Junk, "org-tab-junk", "disk.organize.junk.title"),
];

fn kind_label(kind: &str) -> String {
    format!("disk.organize.kind.{kind}")
}

impl OrganizeView {
    fn sources(&self, s: &State, cx: &mut Context<Self>) -> Div {
        let free = !self.busy;
        let mut col = column().child(kit::caption(
            t_args(cx, "disk.organize.sourcesHint", &[("mode", t(cx, if s.mode == "month" { "disk.organize.modeMonth" } else { "disk.organize.modeType" }).to_string())]),
            cx,
        ));
        if s.sources.is_empty() {
            col = col.child(kit::empty_state(Icon::Folder, t(cx, "disk.organize.emptyTitle"), t(cx, "disk.organize.noSource"), cx));
        }
        for (i, src) in s.sources.iter().enumerate() {
            let current = src.path == s.source;
            let (status, label) = if !src.ok {
                (Status::Error, t_args(cx, "disk.organize.sourceBad", &[("reason", t(cx, org::error_key(src.reason.as_deref().unwrap_or(""))).to_string())]))
            } else if current {
                (Status::Working, t(cx, "disk.organize.current"))
            } else {
                (Status::Idle, t(cx, "disk.organize.available"))
            };
            let (use_path, drop_path) = (src.path.clone(), src.path.clone());
            col = col.child(
                column()
                    .gap(Space::XXS)
                    .child(kit::caption(SharedString::from(src.path.clone()), cx))
                    .child(
                        line()
                            .child(kit::status_label(status, label, cx))
                            .child(div().flex_1())
                            .child(kit::button_sized(("org-use", i), None, t(cx, "disk.organize.use"), ButtonKind::Ghost, ButtonSize::Xs, free && src.ok && !current, cx).on_click(cx.listener(move |this, _, _, cx| this.patch(serde_json::json!({ "source": use_path }), cx))))
                            .child(kit::button_sized(("org-remove", i), Some(Icon::Close), t(cx, "disk.organize.removeSource"), ButtonKind::Ghost, ButtonSize::Xs, free, cx).on_click(cx.listener(move |this, _, _, cx| this.remove_source(&drop_path, cx)))),
                    ),
            );
        }
        let mut add = line();
        for (label, id, kind, key) in [("downloads", "org-add-downloads", "downloads", "disk.organize.addDownloads"), ("desktop", "org-add-desktop", "desktop", "disk.organize.addDesktop"), ("", "org-add-pick", "pick", "disk.organize.addFolder")] {
            if label.is_empty() || !s.sources.iter().any(|x| x.label == label) {
                add = add.child(kit::button(id, Some(Icon::Plus), t(cx, key), ButtonKind::Secondary, free, cx).on_click(cx.listener(move |this, _, _, cx| this.add_source(kind, cx))));
            }
        }
        col = col.child(add);
        let mut modes = kit::segmented(cx);
        for m in org::MODES {
            let key = if m == "month" { "disk.organize.modeMonth" } else { "disk.organize.modeType" };
            modes = modes.child(kit::segment(if m == "month" { "org-mode-month" } else { "org-mode-type" }, t(cx, key), s.mode == m, cx).on_click(cx.listener(move |this, _, _, cx| this.patch(serde_json::json!({ "mode": m }), cx))));
        }
        col = col.child(line().child(modes));
        if s.mode == "type" {
            let mut kinds = line();
            for (i, k) in org::KINDS.into_iter().enumerate() {
                let on = s.kinds.iter().any(|x| x == k);
                let next = org::toggle_kind(&s.kinds, k);
                kinds = kinds.child(
                    kit::button_sized(("org-kind", i), on.then_some(Icon::Check), t(cx, &kind_label(k)), if on { ButtonKind::Secondary } else { ButtonKind::Ghost }, ButtonSize::Xs, free, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.patch(serde_json::json!({ "kinds": next }), cx))),
                );
            }
            col = col.child(kinds);
        }
        let auto = kit::switch("org-auto", s.auto, free, cx).on_click(cx.listener(|this, _, window, cx| this.toggle_auto(window, cx)));
        col.child(kit::setting_row(t(cx, "disk.organize.autoLabel"), Some(t(cx, if s.auto { "disk.organize.autoIsOn" } else { "disk.organize.autoBody" })), auto, cx))
    }

    fn rules(&self, cx: &mut Context<Self>) -> Div {
        let free = !self.busy;
        let mut col = column().child(kit::caption(t(cx, "disk.organize.rules.hint"), cx));
        for (i, d) in self.drafts.iter().enumerate() {
            let kind = match d.kind.as_str() {
                "name" => "disk.organize.rules.name",
                "size" => "disk.organize.rules.size",
                _ => "disk.organize.rules.ext",
            };
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .child(kit::button_sized(("org-rule-kind", i), Some(Icon::Refresh), t(cx, kind), ButtonKind::Secondary, ButtonSize::Xs, free, cx).on_click(cx.listener(move |this, _, _, cx| this.cycle_rule_kind(i, cx))))
                    .child(div().flex_1().min_w_0().child(kit::field_box(cx).child(div().flex_1().child(d.value.clone()))))
                    .child(div().flex_1().min_w_0().child(kit::field_box(cx).child(div().flex_1().child(d.folder.clone()))))
                    .child(kit::button_sized(("org-rule-remove", i), Some(Icon::Close), t(cx, "disk.organize.rules.remove"), ButtonKind::Ghost, ButtonSize::Xs, free, cx).on_click(cx.listener(move |this, _, _, cx| this.remove_rule(i, cx)))),
            );
        }
        let valid = self.draft_rules(cx).iter().all(org::rule_valid);
        col = col.child(
            line()
                .child(kit::button("org-rule-add", Some(Icon::Plus), t(cx, "disk.organize.rules.add"), ButtonKind::Secondary, free && self.drafts.len() < org::MAX_RULES, cx).on_click(cx.listener(|this, _, _, cx| this.add_rule(cx))))
                .child(kit::button("org-rule-save", Some(Icon::Check), t(cx, "disk.organize.rules.save"), ButtonKind::Primary, free && valid && self.rules_dirty(cx), cx).on_click(cx.listener(|this, _, _, cx| this.save_rules(cx)))),
        );
        col.children((!valid).then(|| kit::field_error(t(cx, "disk.organize.rules.invalid"), cx)))
    }

    fn runs(&self, s: &State, cx: &mut Context<Self>) -> Div {
        if s.runs.is_empty() {
            return column().child(kit::empty_state(Icon::History, t(cx, "disk.organize.emptyRunsTitle"), t(cx, "disk.organize.emptyRunsBody"), cx));
        }
        let mut col = column().child(kit::caption(t(cx, "disk.organize.runsHint"), cx));
        for (i, r) in s.runs.iter().enumerate() {
            let (status, label) = if r.undone { (Status::Idle, t(cx, "disk.organize.undone")) } else { (Status::Done, t(cx, "disk.organize.done")) };
            let id = r.id.clone();
            col = col.child(
                column()
                    .gap(Space::XXS)
                    .child(
                        line()
                            .child(kit::status_label(status, label, cx))
                            .child(kit::body(t_args(cx, "disk.organize.runTitle", &[("count", count_text(r.moved)), ("size", format_size(Some(r.bytes)))]), cx))
                            .children(r.auto.then(|| kit::tag(t(cx, "disk.organize.auto"), cx)))
                            .child(div().flex_1())
                            .child(kit::button_sized(("org-undo", i), Some(Icon::Undo), t(cx, "disk.organize.undo"), ButtonKind::Secondary, ButtonSize::Xs, !r.undone && !self.busy, cx).on_click(cx.listener(move |this, _, window, cx| this.ask_undo(&id, window, cx)))),
                    )
                    .child(kit::caption(SharedString::from(format!("{} {}", when(r.at), r.source)), cx)),
            );
        }
        col
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.state {
            Load::Idle | Load::Loading => kit::shimmer(6, cx).w_full().into_any_element(),
            Load::Failed(e) => {
                let text = t_args(cx, e.key(), &[("detail", e.detail())]);
                let view = cx.entity().downgrade();
                failed_box("org-retry", text, move |_, _, cx| {
                    let _ = view.update(cx, |v, cx| v.load(cx));
                }, cx)
                .into_any_element()
            }
            Load::Ready(s) => match self.tab {
                Tab::Sources => self.sources(s, cx).into_any_element(),
                Tab::Rules => self.rules(cx).into_any_element(),
                Tab::Plan => self.plan_tab(cx).into_any_element(),
                Tab::Runs => self.runs(s, cx).into_any_element(),
                Tab::Junk => self.junk_tab(cx).into_any_element(),
            },
        }
    }

    fn foot(&self, cx: &mut Context<Self>) -> Div {
        let free = !self.busy && !self.asking;
        let mut foot = kit::modal_foot(cx).child(kit::button("org-close", None, t(cx, "disk.x3.close"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss)))).child(div().flex_1());
        match self.tab {
            Tab::Sources => {
                let ok = self.state().is_some_and(|s| s.sources.iter().any(|x| x.path == s.source && x.ok));
                foot = foot.child(kit::button("org-preview", Some(Icon::List), t(cx, "disk.organize.preview"), ButtonKind::Primary, free && ok, cx).on_click(cx.listener(|this, _, _, cx| this.preview(cx))));
            }
            Tab::Plan => {
                let count = self.plan().map_or(0, |p| p.kept(&self.excluded).0);
                foot = foot
                    .child(kit::button("org-rescan", Some(Icon::Refresh), t(cx, "disk.organize.rescan"), ButtonKind::Ghost, free && !self.plan.is_loading(), cx).on_click(cx.listener(|this, _, _, cx| this.preview(cx))))
                    .child(kit::button("org-run", Some(Icon::Check), t_args(cx, "disk.organize.run", &[("count", count.to_string())]), ButtonKind::Primary, free && count > 0, cx).on_click(cx.listener(|this, _, window, cx| this.ask_run(window, cx))));
            }
            Tab::Junk => {
                let count = self.junk().map_or(0, |j| j.items.iter().filter(|i| self.picked.contains(&i.path)).count());
                foot = foot
                    .child(kit::button("org-junk-scan", Some(Icon::Search), t(cx, "disk.organize.junk.scan"), ButtonKind::Secondary, free && !self.junk.is_loading(), cx).on_click(cx.listener(|this, _, _, cx| this.scan_junk(cx))))
                    .child(kit::button("org-junk-remove", Some(Icon::Trash), t_args(cx, "disk.organize.junk.remove", &[("count", count.to_string())]), ButtonKind::Danger, free && count > 0, cx).on_click(cx.listener(|this, _, _, cx| this.remove_junk(cx))));
            }
            Tab::Rules | Tab::Runs => {}
        }
        foot
    }
}

impl Render for OrganizeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tabs = kit::segmented(cx);
        for (tab, id, key) in TABS {
            tabs = tabs.child(kit::segment(id, t(cx, key), tab == self.tab, cx).on_click(cx.listener(move |this, _, _, cx| this.set_tab(tab, cx))));
        }
        kit::modal(cx)
            .id("organize-dialog")
            .debug_selector(|| "organize.dialog".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.emit(Dismiss);
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Dialog::W_XL)
            .max_h(Size::MODAL_H)
            .child(kit::modal_head(Icon::Folder, t(cx, "disk.organize.title"), cx))
            .child(
                div()
                    .id("organize-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(Dialog::PAD)
                    .py(Space::SM)
                    .flex()
                    .flex_col()
                    .gap(Space::MD)
                    .child(div().flex().child(tabs))
                    .children(self.note.as_ref().map(|n| note_box(n, cx)))
                    .child(self.body(cx)),
            )
            .child(self.foot(cx))
    }
}
