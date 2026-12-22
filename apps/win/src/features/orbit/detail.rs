use super::render::{provider_icon, status_text};
use super::view::OrbitView;
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::orbit::OrbitSession;
use crate::vm::orbit_detail::{ActivityTone, AgentLane, FileTouch, SessionDetail};
use crate::vm::status::Status;
use crate::vm::tree::age_label;
use gpui::{AnyElement, App, Context, Div, IntoElement, SharedString, div, prelude::*};

pub fn relative_path(path: &str, root: &str) -> String {
    let root = root.trim_end_matches(['/', '\\']);
    match path.strip_prefix(root) {
        Some(rest) if !root.is_empty() && rest.starts_with(['/', '\\']) => rest[1..].to_owned(),
        _ => path.to_owned(),
    }
}

fn activity_tone(t: ActivityTone) -> Tone {
    match t {
        ActivityTone::Tool => Tone::Secondary,
        ActivityTone::Agent => Tone::Accent,
        ActivityTone::Status => Tone::Status(Status::Waiting),
        ActivityTone::Failure => Tone::Status(Status::Error),
        ActivityTone::Other => Tone::Tertiary,
    }
}

fn section(title: SharedString, body: impl IntoElement, cx: &App) -> Div {
    kit::field_group(title, body, cx)
}

impl OrbitView {
    fn head(&self, s: &OrbitSession, cx: &mut Context<Self>) -> Div {
        let place = match &s.machine_name {
            Some(m) => crate::vm::share::name(cx, m),
            None => t_args(cx, "pane.local", &[("os", os_name().into())]).to_string(),
        };
        let sub = match &s.branch {
            Some(b) => format!("{} / {}, {place}", crate::vm::share::name(cx, &s.project), crate::vm::share::name(cx, b)),
            None => format!("{}, {place}", crate::vm::share::name(cx, &s.project)),
        };
        let r = crate::vm::machines::SessionRef::new(&s.machine, &s.id);
        let (id1, id2, id3) = (r.clone(), r.clone(), r.clone());
        let mut buttons = kit::button_row().child(
            kit::button("orbit-d-open", Some(Icon::Terminal), t(cx, "orbit.openPane"), ButtonKind::Primary, true, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.open_pane(&id1, cx))),
        );
        if s.is_local() && s.diff_files > 0 {
            buttons = buttons.child(
                kit::button("orbit-d-diff", Some(Icon::Diff), t_args(cx, "orbit.viewChanges", &[("count", s.diff_files.to_string())]), ButtonKind::Secondary, true, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.view_diff(&id2, cx))),
            );
        }
        buttons = buttons.child(
            kit::toggle_button("orbit-d-pin", Icon::Pin, s.pinned, cx)
                .tooltip(kit::tip(t(cx, if s.pinned { "orbit.unpin" } else { "orbit.pin" })))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_pin_of(&id3, cx))),
        );
        let mut tags = div().flex().flex_wrap().items_center().gap(Space::SM).child(kit::status_label(s.status, status_text(s, cx), cx)).child(kit::icon(
            provider_icon(s.provider),
            Tone::Tertiary,
            cx,
        ));
        if let Some(m) = &s.model {
            tags = tags.child(kit::tag(m.clone(), cx));
        }
        if let Some(a) = s.idle_secs {
            tags = tags.child(kit::caption(t_args(cx, "orbit.lastActive", &[("age", age_label(a))]), cx));
        }
        let title_el = self.detail_title(&r, &s.title, cx);
        let mut col = div().flex().flex_col().gap(Space::MD).child(tags).child(title_el).child(kit::caption(SharedString::from(sub), cx));
        if let Some(n) = s.note.clone() {
            let line = div().flex().items_start().gap(Space::SM).child(kit::icon(Icon::Comment, Tone::Tertiary, cx)).child(kit::body(SharedString::from(crate::vm::share::name(cx, &n)), cx).flex_1().min_w_0());
            col = col.child(kit::card(None, cx).child(line));
        }
        if let Some(signals) = self.signals_row(s, cx) {
            col = col.child(signals);
        }
        if s.status == Status::Waiting {
            let why = s.waiting_for.as_deref().map_or_else(|| t(cx, "status.waiting").to_string(), |w| crate::vm::share::name(cx, w));
            col = col.child(kit::card(Some(Tone::Status(Status::Waiting)), cx).child(kit::status_label(Status::Waiting, t_args(cx, "orbit.waitingFor", &[("what", why)]), cx)));
        }
        col.child(buttons)
    }

    fn agents_section(&self, s: &OrbitSession, cx: &App) -> Div {
        let mut col = div().flex().flex_col();
        if s.agents.is_empty() {
            col = col.child(kit::caption(t(cx, "orbit.noAgents"), cx));
        }
        for a in &s.agents {
            col = col.child(
                div()
                    .h(Size::ROW)
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .pl(kit::indent(a.depth))
                    .child(kit::status_label(a.status, t(cx, a.status.key()), cx).w(Size::STATUS_W))
                    .child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &a.label))).flex_1().min_w_0().text_size(Type::SM))
                    .when_some(a.tool.clone(), |d, tool| d.child(kit::tag(tool, cx))),
            );
        }
        let c = s.counts;
        let title = t_args(cx, "orbit.agents", &[("count", c.total().to_string()), ("running", c.working.to_string()), ("done", c.done.to_string())]);
        section(title, col, cx)
    }

    fn lane_label(l: &AgentLane, cx: &App) -> SharedString {
        l.label.as_deref().map_or_else(|| t(cx, "orbit.mainAgent"), |v| SharedString::from(crate::vm::share::name(cx, v)))
    }

    fn timeline_section(&self, d: &SessionDetail, cx: &App) -> Div {
        let mut col = div().flex().flex_col().gap(Space::SM);
        for l in &d.lanes {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .child(
                        div()
                            .w(Size::LANE_LABEL_W)
                            .flex_none()
                            .pl(kit::indent(l.depth))
                            .flex()
                            .items_center()
                            .gap(Space::XS)
                            .child(kit::status_icon(l.status, cx))
                            .child(kit::truncate(Self::lane_label(l, cx)).text_size(Type::SM)),
                    )
                    .child(div().flex_1().min_w_0().child(kit::timeline_strip(&l.segments, true, cx)))
                    .child(kit::caption(SharedString::from(l.calls.to_string()), cx).w(Size::AGE).text_right()),
            );
        }
        let legend = div()
            .flex()
            .gap(Space::MD)
            .child(kit::status_label(Status::Working, t(cx, "orbit.span.running"), cx))
            .child(kit::status_label(Status::Done, t(cx, "orbit.span.ok"), cx))
            .child(kit::status_label(Status::Error, t(cx, "orbit.span.failed"), cx));
        let title = t_args(cx, "orbit.timeline", &[("window", age_label(d.window_secs))]);
        if d.span_count == 0 {
            return section(title, kit::caption(t(cx, "orbit.noSpans"), cx), cx);
        }
        section(title, col.child(legend), cx)
    }

    fn file_row(f: &FileTouch, root: &str, cx: &App) -> Div {
        let icon = if f.edits > 0 { Icon::Edit } else { Icon::Read };
        let tone = if f.edits > 0 { Tone::Accent } else { Tone::Tertiary };
        let rel = relative_path(&f.path, root);
        div()
            .h(Size::ROW)
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::icon(icon, tone, cx))
            .child(div().flex_1().min_w_0().child(kit::path_label(&rel, kit::path_chars(Size::DETAIL_W, Size::STAT_W), cx)))
            .child(kit::caption(t_args(cx, "orbit.fileCounts", &[("edits", f.edits.to_string()), ("reads", f.reads.to_string())]), cx).flex_none())
    }

    fn files_section(&self, s: &OrbitSession, d: &SessionDetail, cx: &App) -> Div {
        let title = t_args(cx, "orbit.files", &[("count", d.file_total.to_string())]);
        if d.files.is_empty() {
            return section(title, kit::caption(t(cx, "orbit.noFiles"), cx), cx);
        }
        let mut col = div().flex().flex_col();
        for f in &d.files {
            col = col.child(Self::file_row(f, &s.project_path, cx));
        }
        section(title, col, cx)
    }

    fn activity_section(&self, d: &SessionDetail, cx: &App) -> Div {
        let mut col = div().flex().flex_col().gap(Space::XXS);
        if d.activity.is_empty() {
            col = col.child(kit::caption(t(cx, "orbit.noActivity"), cx));
        }
        for a in &d.activity {
            col = col.child(
                div()
                    .flex()
                    .items_start()
                    .gap(Space::MD)
                    .text_size(Type::SM)
                    .child(kit::mono(SharedString::from(a.at.clone()), Tone::Tertiary, cx).flex_none())
                    .child(kit::text(SharedString::from(a.kind.clone()), Type::SM, activity_tone(a.tone), cx).flex_none())
                    .child(kit::text(SharedString::from(a.text.clone()), Type::SM, Tone::Secondary, cx).flex_1().min_w_0()),
            );
        }
        section(t(cx, "orbit.activity"), col, cx)
    }

    pub(super) fn detail_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.selected_session()?.clone();
        let d = self.detail.clone().unwrap_or_default();
        let (bg, line) = {
            let th = crate::ui::theme::theme(cx);
            (th.surface, th.line)
        };
        let close = kit::icon_button("orbit-d-close", Icon::Close, cx).tooltip(kit::tip(t(cx, "orbit.closeDetail"))).on_click(cx.listener(|this, _, _, cx| this.select(None, cx)));
        let body = div()
            .id("orbit-detail-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(Space::XL)
            .flex()
            .flex_col()
            .gap(Space::XXL)
            .child(self.head(&s, cx))
            .child(self.agents_section(&s, cx))
            .child(self.timeline_section(&d, cx))
            .child(self.files_section(&s, &d, cx))
            .child(self.activity_section(&d, cx));
        Some(
            div()
                .id("orbit-detail")
                .w(Size::DETAIL_W)
                .flex_none()
                .h_full()
                .flex()
                .flex_col()
                .bg(bg)
                .border_l_1()
                .border_color(line)
                .child(kit::pane_header(cx).child(kit::icon(Icon::Info, Tone::Secondary, cx)).child(kit::strong(t(cx, "orbit.detail"), Tone::Primary, cx).flex_1()).child(close))
                .child(body)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_relative_to_project() {
        assert_eq!(relative_path("/w/app/src/a.rs", "/w/app"), "src/a.rs");
        assert_eq!(relative_path("/w/app2/a.rs", "/w/app"), "/w/app2/a.rs");
        assert_eq!(relative_path("/w/a.rs", ""), "/w/a.rs");
    }
}
