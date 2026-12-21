use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::dto::PlanLimits;
use crate::vm::host_usage::merge;
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::Provider;
use crate::vm::usage::{LimitRow, ProjectRow, Tokens, UsageView as UsageData, compact, derive_for, duration_label};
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
    project: Option<String>,
    sort: (SortKey, bool),
    _obs: Subscription,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Tokens,
    Messages,
    Days,
    Last,
}

pub fn sorted_rows(rows: &[ProjectRow], key: SortKey, asc: bool) -> Vec<&ProjectRow> {
    let mut v: Vec<&ProjectRow> = rows.iter().collect();
    v.sort_by(|a, b| {
        let o = match key {
            SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortKey::Tokens => a.tokens.total().cmp(&b.tokens.total()),
            SortKey::Messages => a.tokens.messages.cmp(&b.tokens.messages),
            SortKey::Days => a.days.cmp(&b.days),
            SortKey::Last => a.last_day.cmp(&b.last_day),
        };
        (if asc { o } else { o.reverse() }).then_with(|| a.name.cmp(&b.name))
    });
    v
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
        let mut v = UsageView { vm, data: Rc::new(UsageData::default()), stamp: None, tz: TimeZone::system(), project: None, sort: (SortKey::Tokens, false), _obs: obs };
        v.refresh(cx);
        v
    }

    pub fn data(&self) -> &UsageData {
        &self.data
    }

    pub fn project(&self) -> Option<&str> {
        self.project.as_deref()
    }

    pub fn set_project(&mut self, project: Option<String>, cx: &mut Context<Self>) {
        self.project = project;
        self.stamp = None;
        self.refresh(cx);
    }

    pub fn sort_by(&mut self, key: SortKey, cx: &mut Context<Self>) {
        self.sort = if self.sort.0 == key { (key, !self.sort.1) } else { (key, key == SortKey::Name) };
        cx.notify();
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
        let local = derive_for(s, now, &self.tz, self.project.as_deref());
        self.data = Rc::new(match (&vm.host.usage, &self.project) {
            (Some(u), None) => merge(local, u, now, &self.tz),
            _ => local,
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

    fn chips(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().gap(Space::SM).child(kit::filter_chip("usage-proj-all", None, t(cx, "usage.allProjects"), None, self.project.is_none(), cx).on_click(cx.listener(|this, _, _, cx| this.set_project(None, cx))));
        for (i, r) in self.data.project_rows.iter().take(8).enumerate() {
            let name = r.name.clone();
            let on = self.project.as_deref() == Some(r.name.as_str());
            row = row.child(kit::filter_chip(("usage-proj", i), None, SharedString::from(r.name.clone()), None, on, cx).on_click(cx.listener(move |this, _, _, cx| this.set_project(Some(name.clone()), cx))));
        }
        if let Some(p) = &self.project {
            row = row.child(kit::caption(t_args(cx, "usage.scoped", &[("project", p.clone())]), cx));
        }
        row
    }

    fn head_cell(&self, key: SortKey, label: &'static str, w: gpui::Pixels, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let arrow = if self.sort.0 == key { if self.sort.1 { " +" } else { " -" } } else { "" };
        kit::cell(w).id(("usage-sort", key as usize)).cursor_pointer().child(SharedString::from(format!("{}{arrow}", t(cx, label)))).on_click(cx.listener(move |this, _, _, cx| this.sort_by(key, cx)))
    }

    fn table(&self, cx: &mut Context<Self>) -> Div {
        let head = kit::table_head(cx)
            .child(self.head_cell(SortKey::Name, "usage.col.project", Size::COL_LG, cx))
            .child(self.head_cell(SortKey::Tokens, "usage.col.tokens", Size::COL_SM, cx))
            .child(self.head_cell(SortKey::Messages, "usage.col.messages", Size::COL_SM, cx))
            .child(self.head_cell(SortKey::Days, "usage.col.days", Size::COL_SM, cx))
            .child(self.head_cell(SortKey::Last, "usage.col.last", Size::COL_MD, cx));
        let mut col = div().flex().flex_col().child(head);
        for (i, r) in sorted_rows(&self.data.project_rows, self.sort.0, self.sort.1).into_iter().enumerate() {
            let on = self.project.as_deref() == Some(r.name.as_str());
            col = col.child(
                kit::table_row(("usage-prow", i), on, cx)
                    .child(kit::cell(Size::COL_LG).child(SharedString::from(r.name.clone())))
                    .child(kit::cell(Size::COL_SM).child(SharedString::from(compact(r.tokens.total()))))
                    .child(kit::cell(Size::COL_SM).child(SharedString::from(r.tokens.messages.to_string())))
                    .child(kit::cell(Size::COL_SM).child(SharedString::from(r.days.to_string())))
                    .child(kit::cell(Size::COL_MD).child(SharedString::from(r.last_day.clone()))),
            );
        }
        if self.data.project_rows.is_empty() {
            col = col.child(kit::caption(t(cx, "usage.noProjects"), cx));
        }
        col
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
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
            .child(kit::field_group(t(cx, "usage.projects"), div().flex().flex_col().gap(Space::MD).child(self.chips(cx)).child(kit::card(None, cx).child(self.table(cx))), cx))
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
