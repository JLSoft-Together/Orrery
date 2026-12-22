use super::compact_model::{build, clip_detail};
use super::render::provider_icon;
use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::marks::SNOOZE_SHORT_MIN;
use crate::vm::status::Status;
use crate::vm::tree::Provider;
use core_vm::derive::compact::{CompactRow, CompactView};
use core_vm::derive::status::WaitReason;
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Waiting,
    Working,
    Others,
}

impl Group {
    fn key(self) -> &'static str {
        match self {
            Group::Waiting => "compact.waiting",
            Group::Working => "compact.working",
            Group::Others => "compact.others",
        }
    }

    fn status(self) -> Status {
        match self {
            Group::Waiting => Status::Waiting,
            Group::Working => Status::Working,
            Group::Others => Status::Idle,
        }
    }
}

fn status_of(row: &CompactRow) -> Status {
    match row.status.as_str() {
        "waiting" => Status::Waiting,
        "working" => Status::Working,
        "error" | "failed" => Status::Error,
        "done" | "ended" => Status::Done,
        _ => Status::Idle,
    }
}

impl OrbitView {
    pub fn compact_view(&self, cx: &gpui::App) -> CompactView {
        let vm = self.vm.read(cx);
        build(&vm.state, &|id| vm.snoozed_until(id), jiff::Timestamp::now().as_millisecond())
    }

    fn wait_text(row: &CompactRow, cx: &gpui::App) -> Option<SharedString> {
        if let Some(key) = row.detail_key {
            let key = format!("compact.{key}");
            let tool = row.detail_tool.clone().unwrap_or_default();
            return Some(t_args(cx, &key, &[("tool", tool)]));
        }
        row.detail.as_deref().map(|d| SharedString::from(crate::vm::share::name(cx, &clip_detail(d))))
    }

    fn until_label(&self, ms: f64) -> String {
        jiff::Timestamp::from_millisecond(ms as i64).map(|t| t.to_zoned(self.tz.clone()).strftime("%H:%M").to_string()).unwrap_or_default()
    }

    fn compact_row(&self, g: Group, i: usize, row: &CompactRow, cx: &mut Context<Self>) -> AnyElement {
        let status = status_of(row);
        let local_ref = SessionRef::new(LOCAL_ID, &row.id);
        let snoozed = row.snoozed_until.is_some();
        let big = g == Group::Waiting;
        let provider = self.vm.read(cx).state.terminal(&row.id).map_or(Provider::Claude, |t| Provider::of(t.provider.as_deref()));
        let th = crate::ui::theme::theme(cx);
        let lead: AnyElement = match row.reason {
            Some(WaitReason::Permission) => kit::icon(Icon::Shield, Tone::Status(Status::Waiting), cx).into_any_element(),
            _ => kit::status_icon(status, cx).into_any_element(),
        };
        let detail: Option<SharedString> = if g == Group::Waiting { Self::wait_text(row, cx) } else { row.detail.as_deref().map(|d| SharedString::from(crate::vm::share::name(cx, &clip_detail(d)))) };
        let title_size = if big { Type::LG } else { Type::BASE };
        let title = kit::truncate(SharedString::from(crate::vm::share::name(cx, &row.title))).text_size(title_size).text_color(th.ink);
        let name = div()
            .flex_1()
            .min_w(Size::STATUS_W)
            .flex()
            .flex_col()
            .child(title)
            .when_some(detail.filter(|_| big), |d, text| d.child(kit::truncate(text).text_size(Type::SM).text_color(th.ink_muted)));
        let elapsed = row.elapsed.clone().unwrap_or_default();
        let elapsed_tone = if row.long && !snoozed { Tone::Status(Status::Error) } else { Tone::Secondary };
        let time = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XS)
            .when(row.long && !snoozed, |d| d.child(kit::icon(Icon::Clock, elapsed_tone, cx)))
            .child(kit::text(SharedString::from(elapsed), if big { Type::LG } else { Type::SM }, elapsed_tone, cx));
        let id = row.id.clone();
        let open_ref = local_ref.clone();
        let mut base = kit::status_row(SharedString::from(format!("compact-{}-{i}", row.id)), status, false, cx)
            .h(if big { Size::ROW * 1.7 } else { Size::ROW })
            .on_click(cx.listener(move |this, _, _, cx| this.open_pane(&open_ref, cx)))
            .child(lead)
            .child(name)
            .child(kit::icon(provider_icon(provider), Tone::Tertiary, cx));
        if !big {
            let extras = div()
                .flex()
                .min_w_0()
                .overflow_hidden()
                .items_center()
                .gap(Space::SM)
                .when_some(row.detail.as_deref().map(|x| crate::vm::share::name(cx, &clip_detail(x))), |d, x| d.child(kit::tag(SharedString::from(x), cx)))
                .child(kit::caption(t(cx, status.key()), cx));
            base = base.child(extras);
        }
        base = base.child(time);
        if snoozed {
            let label = t_args(cx, "compact.snoozedUntil", &[("time", self.until_label(row.snoozed_until.unwrap_or_default()))]);
            base = base.child(kit::caption(label, cx));
        }
        if g == Group::Waiting {
            let tip = t(cx, if snoozed { "rail.menu.unsnooze" } else { "rail.menu.snooze15" });
            let mut bell = kit::toggle_button(SharedString::from(format!("compact-snooze-{}", row.id)), Icon::Snooze, snoozed, cx).tooltip(kit::tip(tip));
            bell = bell.on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                let min = if snoozed { None } else { Some(SNOOZE_SHORT_MIN) };
                let id = id.clone();
                this.vm.update(cx, |m, cx| m.snooze(&id, min, cx));
            }));
            base = base.child(bell);
        }
        base.into_any_element()
    }

    fn compact_group(&self, g: Group, rows: &[CompactRow], cx: &mut Context<Self>) -> Option<AnyElement> {
        if rows.is_empty() {
            return None;
        }
        let head = div()
            .h(Size::GROUP_HEAD)
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .child(kit::status_label(g.status(), t(cx, g.key()), cx))
            .child(div().flex_1())
            .child(kit::count(rows.len(), cx));
        let mut col = div().flex().flex_col().flex_none().child(head);
        for (i, r) in rows.iter().enumerate() {
            col = col.child(self.compact_row(g, i, r, cx));
        }
        Some(col.into_any_element())
    }

    pub(super) fn compact_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let v = self.compact_view(cx);
        if v.waiting.is_empty() && v.working.is_empty() && v.others.is_empty() {
            return div().flex_1().min_h_0().child(kit::empty_state(Icon::Check, t(cx, "compact.quiet.title"), t(cx, "compact.quiet.body"), cx)).into_any_element();
        }
        let groups = [self.compact_group(Group::Waiting, &v.waiting, cx), self.compact_group(Group::Working, &v.working, cx), self.compact_group(Group::Others, &v.others, cx)];
        div()
            .id("compact-list")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_x_hidden()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(Space::MD)
            .px(Space::MD)
            .py(Space::XS)
            .children(groups.into_iter().flatten())
            .into_any_element()
    }
}
