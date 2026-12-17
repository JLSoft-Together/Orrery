use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::dto::PlanLimits;
use crate::vm::host_usage::merge;
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::Provider;
use crate::vm::usage::{LimitRow, Tokens, UsageView as UsageData, compact, derive, duration_label};
use gpui::{AnyElement, App, Context, Div, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*};
use jiff::tz::TimeZone;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub const STALE_AFTER: Duration = Duration::from_secs(30);
pub const WARN_PCT: u32 = 80;

type Stamp = (u64, Option<PlanLimits>, Option<PlanLimits>, u64);

pub struct UsageView {
    vm: Entity<VmModel>,
    data: Rc<UsageData>,
    stamp: Option<(Stamp, Instant)>,
    tz: TimeZone,
    _obs: Subscription,
}

pub fn limit_tone(pct: u32) -> Status {
    if pct >= WARN_PCT {
        Status::Error
    } else if pct >= WARN_PCT / 2 {
        Status::Waiting
    } else {
        Status::Done
    }
}

impl UsageView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> UsageView {
        let obs = cx.observe(&vm, |this, _, cx| this.refresh(cx));
        let mut v = UsageView { vm, data: Rc::new(UsageData::default()), stamp: None, tz: TimeZone::system(), _obs: obs };
        v.refresh(cx);
        v
    }

    pub fn data(&self) -> &UsageData {
        &self.data
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let s = &vm.state;
        let stamp: Stamp = (s.usage.rev, s.limits.clone(), s.codex_limits.clone(), vm.host.usage_rev);
        if let Some((old, at)) = &self.stamp
            && *old == stamp
            && at.elapsed() < STALE_AFTER
        {
            return;
        }
        let now = jiff::Timestamp::now();
        let local = derive(s, now, &self.tz);
        self.data = Rc::new(match &vm.host.usage {
            Some(u) => merge(local, u, now, &self.tz),
            None => local,
        });
        self.stamp = Some((stamp, Instant::now()));
        cx.notify();
    }

    fn stat(label: SharedString, tok: &Tokens, cx: &App) -> Div {
        kit::card(None, cx)
            .w(Size::STAT_W)
            .flex_none()
            .gap(Space::XS)
            .child(kit::caption(label, cx))
            .child(kit::text(SharedString::from(compact(tok.total())), Type::LG, Tone::Primary, cx))
            .child(kit::caption(t_args(cx, "usage.stat.sub", &[("messages", compact(tok.messages)), ("output", compact(tok.output))]), cx))
    }

    fn limit_row(l: &LimitRow, cx: &App) -> Div {
        let name = t(cx, if l.provider == Provider::Codex { "sbar.codex" } else { "sbar.claude" });
        let st = limit_tone(l.used_pct);
        let reset = l.resets_in.map_or_else(|| t(cx, "usage.resetUnknown"), |s| t_args(cx, "usage.resetsIn", &[("time", duration_label(s))]));
        div()
            .h(Size::ROW)
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::icon(if l.provider == Provider::Codex { Icon::Codex } else { Icon::Claude }, Tone::Secondary, cx))
            .child(kit::body(SharedString::from(format!("{name} {}", l.window)), cx).w(Size::BAR_LABEL_W).flex_none())
            .child(kit::meter(f64::from(l.used_pct), Tone::Status(st), cx))
            .child(kit::status_label(st, SharedString::from(format!("{}%", l.used_pct)), cx))
            .child(kit::caption(reset, cx).flex_1().min_w_0())
            .when_some(l.plan.clone(), |d, p| d.child(kit::tag(p, cx)))
    }

    fn bars(rows: &[(String, Tokens)], cx: &App) -> Div {
        let max = rows.iter().map(|(_, t)| t.total()).max().unwrap_or(0).max(1) as f64;
        let mut col = div().flex().flex_col();
        for (name, tok) in rows {
            col = col.child(
                div()
                    .h(Size::ROW)
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .child(kit::truncate(SharedString::from(name.clone())).w(Size::BAR_LABEL_W).flex_none().text_size(Type::SM))
                    .child(div().flex_1().min_w_0().child(kit::meter(tok.total() as f64 * 100.0 / max, Tone::Accent, cx).w_full()))
                    .child(kit::mono(SharedString::from(compact(tok.total())), Tone::Secondary, cx).w(Size::STEP * 2.0).flex_none().text_right()),
            );
        }
        col
    }

    fn body(&self, cx: &App) -> AnyElement {
        let d = &self.data;
        let mut limits = div().flex().flex_col();
        for l in &d.limits {
            limits = limits.child(Self::limit_row(l, cx));
        }
        if d.limits.is_empty() {
            limits = limits.child(kit::caption(t(cx, "usage.noLimits"), cx));
        }
        let mut col = div().flex().flex_col().gap(Space::XXL).max_w(Size::INBOX_MAX).child(kit::field_group(t(cx, "usage.limits"), kit::card(None, cx).child(limits), cx));
        if !d.received {
            let empty = kit::empty_state(Icon::Chart, t(cx, "usage.empty.title"), t(cx, "usage.empty.body"), cx);
            return col.child(empty).into_any_element();
        }
        let stats =
            div().flex().flex_wrap().gap(Space::MD).child(Self::stat(t(cx, "usage.today"), &d.today, cx)).child(Self::stat(t(cx, "usage.week"), &d.week, cx)).child(Self::stat(
                t(cx, "usage.month"),
                &d.month,
                cx,
            ));
        let days: Vec<(String, Tokens)> = d.days.iter().rev().map(|(k, v)| (k.get(5..).unwrap_or(k).to_owned(), *v)).collect();
        col = col
            .child(kit::field_group(t(cx, "usage.totals"), stats, cx))
            .child(kit::field_group(t(cx, "usage.daily"), kit::card(None, cx).child(Self::bars(&days, cx)), cx))
            .child(kit::field_group(t(cx, "usage.models"), kit::card(None, cx).child(Self::bars(&d.models, cx)), cx))
            .child(kit::field_group(t(cx, "usage.projects"), kit::card(None, cx).child(Self::bars(&d.projects, cx)), cx))
            .child(kit::caption(t(cx, "usage.note"), cx));
        col.into_any_element()
    }
}

impl Render for UsageView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scan = self.data.scan.clone().filter(|s| s.state != "done" && s.files_total > 0);
        let header = kit::page_header(Icon::Chart, t(cx, "usage.title"), cx).debug_selector(|| "page.usage.head".into()).child(div().flex_1()).when_some(scan, |h, s| {
            h.child(kit::status_label(Status::Working, t_args(cx, "usage.scanning", &[("done", s.files_done.to_string()), ("total", s.files_total.to_string())]), cx))
        });
        kit::canvas_fill(cx)
            .id("usage")
            .debug_selector(|| "page.usage".into())
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(header)
            .child(div().id("usage-body").flex_1().min_h_0().overflow_y_scroll().p(Space::X3L).child(self.body(cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_tone_steps() {
        assert_eq!(limit_tone(10), Status::Done);
        assert_eq!(limit_tone(45), Status::Waiting);
        assert_eq!(limit_tone(80), Status::Error);
    }
}
