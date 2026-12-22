use super::agentdata::AgentDataView;
use super::common::{column, failed_box, line, note_box, warn_box};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, ButtonSize, Dismiss, Tone};
use crate::ui::tokens::parts::Dialog;
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::Load;
use crate::vm::disk_agent::{self as ad, Op, Place, Root, Standing, State};
use crate::vm::disk_fmt::{count_text, format_size};
use crate::vm::status::Status;
use gpui::{Context, Div, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};

fn standing_look(s: Standing) -> (Status, &'static str) {
    match s {
        Standing::Missing => (Status::Unknown, "disk.agent.standing.missing"),
        Standing::InPlace => (Status::Idle, "disk.agent.standing.inPlace"),
        Standing::Moved => (Status::Done, "disk.agent.standing.moved"),
        Standing::LinkedByHand => (Status::Idle, "disk.agent.standing.linked"),
        Standing::Interrupted => (Status::Waiting, "disk.agent.standing.interrupted"),
        Standing::Unfinished => (Status::Working, "disk.agent.standing.unfinished"),
    }
}

fn path_line(key: &str, path: &str, cx: &gpui::App) -> Div {
    kit::caption(t_args(cx, key, &[("path", path.to_owned())]), cx)
}

impl AgentDataView {
    fn action(&self, id: (&'static str, usize), target: (Op, &str), label: SharedString, kind: ButtonKind, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let (op, agent) = target;
        let owner = agent.to_owned();
        kit::button_sized(id, None, label, kind, ButtonSize::Xs, self.can(op, agent), cx).on_click(cx.listener(move |this, _, _, cx| this.act(op, &owner, cx)))
    }

    fn activity(&self, state: Option<&State>, cx: &mut Context<Self>) -> Option<Div> {
        if !self.busy() {
            return None;
        }
        let label = match (&self.progress, self.running) {
            (Some(p), _) => t(cx, p.phase_key()),
            (None, Some(op)) => t(cx, op.label_key()),
            (None, None) => t(cx, ad::phase_key(state.and_then(|s| s.busy.as_deref()).unwrap_or(""))),
        };
        let amount = self.progress.as_ref().map(|p| match p.total {
            Some(total) => t_args(cx, "disk.agent.of", &[("done", format_size(Some(p.bytes))), ("total", format_size(Some(total)))]),
            None => SharedString::from(format_size(Some(p.bytes))),
        });
        let stop = kit::button_sized("ad-cancel", Some(Icon::Stop), t(cx, if self.stopping { "disk.agent.stopping" } else { "set.cancel" }), ButtonKind::Secondary, ButtonSize::Xs, !self.stopping, cx)
            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)));
        let mut col = column().gap(Space::XS).child(line().child(kit::status_label(Status::Working, label, cx)).children(amount.map(|a| kit::caption(a, cx))).child(div().flex_1()).child(stop));
        if let Some(f) = self.progress.as_ref().and_then(|p| p.fraction()) {
            col = col.child(kit::progress(f, Tone::Primary, cx));
        }
        Some(col)
    }

    fn groups(&self, ix: usize, place: &Place, root: &Root, cx: &mut Context<Self>) -> Div {
        let mut col = column().gap(Space::XXS);
        for (j, g) in root.groups.iter().enumerate() {
            let pickable = g.cleanable && place.allows(Op::Clean);
            let on = self.picked.contains(&(root.agent.clone(), g.id.clone()));
            let (agent, group) = (root.agent.clone(), g.id.clone());
            let mut row = div().flex().items_center().gap(Space::SM).min_h(Size::ROW);
            row = if pickable {
                row.child(kit::checkbox(("ad-pick", ix * 100 + j), on, !self.busy(), cx).on_click(cx.listener(move |this, _, _, cx| this.toggle(&agent, &group, cx))))
            } else {
                row.child(kit::icon(Icon::Shield, Tone::Tertiary, cx))
            };
            col = col.child(
                row.child(kit::truncate(t(cx, &ad::group_key(&g.id))))
                    .children(g.idle_only.then(|| kit::tag(t(cx, "disk.agent.idleOnly"), cx)))
                    .child(kit::tag(t(cx, ad::kind_key(&g.kind)), cx))
                    .child(kit::caption(t_args(cx, "disk.agent.files", &[("files", count_text(g.files))]), cx).flex_none())
                    .child(kit::caption(SharedString::from(format_size(Some(g.bytes))), cx).flex_none()),
            );
        }
        col
    }

    fn place(&self, ix: usize, place: &Place, cx: &mut Context<Self>) -> Div {
        let agent = place.agent.as_str();
        let root = self.roots().and_then(|r| r.iter().find(|r| r.agent == agent));
        let standing = place.standing();
        let (status, key) = standing_look(standing);
        let size = match (&self.roots, root) {
            (_, Some(r)) if r.exists => Some(t_args(cx, "disk.agent.total", &[("size", format_size(Some(r.bytes))), ("files", count_text(r.files))])),
            _ => None,
        };
        let mut col = column()
            .gap(Space::SM)
            .child(line().child(kit::body(t(cx, ad::agent_key(agent)), cx)).child(kit::status_label(status, t(cx, key), cx)).child(div().flex_1()).children(size.map(|s| kit::caption(s, cx))))
            .child(kit::caption(SharedString::from(place.root.clone()), cx));
        if self.roots.is_loading() {
            col = col.child(kit::shimmer(3, cx).w_full());
        }
        if let Some(r) = root {
            col = col.child(self.groups(ix, place, r, cx));
        }
        if place.allows(Op::Clean) && root.is_some_and(|r| r.groups.iter().any(|g| g.cleanable)) {
            let count = self.groups_of(agent).len();
            col = col.child(line().child(self.action(("ad-clean", ix), (Op::Clean, agent), t_args(cx, "disk.agent.clean", &[("count", count.to_string())]), ButtonKind::Danger, cx)));
        }
        match (&place.moved, standing) {
            (Some(m), Standing::Moved) => {
                col = col.child(path_line("disk.agent.movedTo", &m.target, cx)).child(if m.original_deleted { kit::caption(t(cx, "disk.agent.originalDeleted"), cx) } else { path_line("disk.agent.original", &m.backup, cx) });
                let mut buttons = line().child(self.action(("ad-undo", ix), (Op::Undo, agent), t(cx, "disk.agent.undo"), ButtonKind::Secondary, cx));
                if !m.original_deleted {
                    buttons = buttons.child(self.action(("ad-delete", ix), (Op::Delete, agent), t(cx, "disk.agent.deleteOriginal"), ButtonKind::Danger, cx));
                }
                col = col.child(buttons);
            }
            (Some(m), Standing::Interrupted) => {
                col = col
                    .child(warn_box(t_args(cx, "disk.agent.interrupted", &[("path", m.target.clone())]), cx))
                    .child(line().child(self.action(("ad-discard", ix), (Op::Discard, agent), t(cx, "disk.agent.discard"), ButtonKind::Danger, cx)));
            }
            (_, Standing::LinkedByHand) => col = col.child(path_line("disk.agent.linkedByHand", place.link_target.as_deref().unwrap_or(""), cx)),
            (_, Standing::InPlace) => {
                col = col.child(line().child(self.action(("ad-move", ix), (Op::Move, agent), t(cx, "disk.agent.move"), ButtonKind::Secondary, cx)).child(kit::caption(t(cx, "disk.agent.moveHint"), cx)));
            }
            _ => {}
        }
        if place.allows(Op::Strip) {
            let mut days = kit::segmented(cx);
            for d in ad::STRIP_AGES {
                days = days.child(kit::segment(("ad-strip-days", d as usize), t_args(cx, "disk.agent.days", &[("days", d.to_string())]), d == self.strip_days, cx).on_click(cx.listener(move |this, _, _, cx| this.set_strip_days(d, cx))));
            }
            col = col
                .child(kit::caption(t(cx, "disk.agent.stripHint"), cx))
                .child(line().child(days).child(self.action(("ad-strip", ix), (Op::Strip, agent), t(cx, "disk.agent.stripRun"), ButtonKind::Secondary, cx)));
        }
        col
    }

    fn places(&self, state: &State, cx: &mut Context<Self>) -> Div {
        let mut ages = kit::segmented(cx);
        for d in ad::AGES {
            let label = if d == 0 { t(cx, "disk.agent.anyAge") } else { t_args(cx, "disk.agent.days", &[("days", d.to_string())]) };
            ages = ages.child(kit::segment(("ad-age", d as usize), label, d == self.age, cx).on_click(cx.listener(move |this, _, _, cx| this.set_age(d, cx))));
        }
        let mut col = column().gap(Space::XL).child(column().gap(Space::XS).child(kit::caption(t(cx, "disk.agent.olderThan"), cx)).child(div().flex().child(ages)));
        for agent in &state.recovered {
            col = col.child(warn_box(t_args(cx, "disk.agent.recovered", &[("agent", t(cx, ad::agent_key(agent)).to_string())]), cx));
        }
        for (i, p) in state.places.iter().enumerate() {
            col = col.child(self.place(i, p, cx));
        }
        if let Some(path) = &state.claude_app {
            let size = self.roots().and_then(|r| r.iter().find(|r| r.agent == "claudeApp")).map(|r| SharedString::from(format_size(Some(r.bytes))));
            col = col.child(
                column()
                    .gap(Space::XXS)
                    .child(line().child(kit::body(t(cx, "disk.agent.name.claudeApp"), cx)).child(kit::tag(t(cx, "disk.agent.viewOnly"), cx)).child(div().flex_1()).children(size.map(|s| kit::caption(s, cx))))
                    .child(kit::caption(SharedString::from(path.clone()), cx)),
            );
        }
        col
    }

    fn body(&self, cx: &mut Context<Self>) -> Div {
        let retry = |id: &'static str, text: SharedString, cx: &mut Context<Self>| {
            let view = cx.entity().downgrade();
            failed_box(id, text, move |_, _, cx| {
                let _ = view.update(cx, |v, cx| v.refresh(cx));
            }, cx)
        };
        let mut col = column().children(self.activity(self.state(), cx)).children(self.note.as_ref().map(|n| note_box(n, cx)));
        if let Load::Failed(e) = &self.roots {
            let text = t_args(cx, e.key(), &[("detail", e.detail())]);
            col = col.child(retry("ad-scan-retry", text, cx));
        }
        match &self.state {
            Load::Idle | Load::Loading => col.child(kit::shimmer(8, cx).w_full()),
            Load::Failed(e) => {
                let text = t_args(cx, e.key(), &[("detail", e.detail())]);
                col.child(retry("ad-retry", text, cx))
            }
            Load::Ready(s) if s.places.is_empty() => col.child(kit::empty_state(Icon::Agent, t(cx, "disk.agent.emptyTitle"), t(cx, "disk.agent.emptyBody"), cx)),
            Load::Ready(s) => col.child(self.places(s, cx)),
        }
    }
}

impl Render for AgentDataView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let foot = kit::modal_foot(cx)
            .child(kit::button("ad-close", None, t(cx, "disk.x3.close"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))))
            .child(div().flex_1())
            .child(kit::button("ad-scan", Some(Icon::Refresh), t(cx, "disk.agent.scan"), ButtonKind::Secondary, self.running.is_none(), cx).on_click(cx.listener(|this, _, _, cx| this.refresh(cx))));
        kit::modal(cx)
            .id("agentdata-dialog")
            .debug_selector(|| "agentdata.dialog".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.emit(Dismiss);
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Dialog::W_XL)
            .max_h(Size::MODAL_H)
            .child(kit::modal_head(Icon::Agent, t(cx, "disk.agent.title"), cx))
            .child(div().id("agentdata-body").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).px(Dialog::PAD).py(Space::SM).child(self.body(cx)))
            .child(foot)
    }
}
