use super::accounts_setup::Section;
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use crate::vm::pref_defs::shift_time;
use crate::vm::setup_telegram::{self as tele, BRIEF_HOURS, Brief, Quiet, Summary, TIME_STEP, Tele};
use gpui::{App, Context, Div, SharedString, Stateful, div, prelude::*};

const BUSY_OPACITY: f32 = 0.45;

fn hours_key(h: u64) -> &'static str {
    match h {
        1 => "w9.tele.brief.h1",
        2 => "w9.tele.brief.h2",
        4 => "w9.tele.brief.h4",
        _ => "w9.tele.brief.off",
    }
}

impl SettingsView {
    fn tele_switch(&self, id: &'static str, on: bool, args: Vec<serde_json::Value>, cx: &mut Context<Self>) -> Stateful<Div> {
        let idle = self.idle(Section::Telegram);
        kit::switch(id, on, idle, cx).debug_selector(move || id.to_owned()).on_click(cx.listener(move |this, _, _, cx| this.set_tele_patch(args.clone(), cx)))
    }

    fn tele_time(&self, id: &'static str, at: &str, skip: Option<&str>, args: impl Fn(String) -> Vec<serde_json::Value> + 'static, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Telegram);
        let args = std::rc::Rc::new(args);
        let step = |suffix: &'static str, ic: Icon, delta: i32, cx: &mut Context<Self>| {
            let next = skip.map_or_else(|| shift_time(at, delta), |other| tele::step_quiet(at, delta, other));
            let args = args.clone();
            kit::icon_button(SharedString::from(format!("{id}-{suffix}")), ic, cx)
                .debug_selector(move || format!("{id}-{suffix}"))
                .on_click(cx.listener(move |this, _, _, cx| this.set_tele_patch(args(next.clone()), cx)))
        };
        let down = step("down", Icon::Minus, -TIME_STEP, cx);
        let up = step("up", Icon::Plus, TIME_STEP, cx);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::SM)
            .when(!idle, |d| d.opacity(BUSY_OPACITY))
            .child(down)
            .child(kit::mono(SharedString::from(at.to_owned()), Tone::Primary, cx).px(Space::SM))
            .child(up)
    }

    fn option_row(label: &str, hint: Option<&str>, control: impl IntoElement, cx: &App) -> Div {
        kit::setting_row(t(cx, label), hint.map(|k| t(cx, k)), control, cx)
    }

    fn quiet_rows(&self, q: &Quiet, cx: &mut Context<Self>) -> Vec<Div> {
        let flipped = tele::quiet_args(&Quiet { enabled: !q.enabled, ..q.clone() });
        let switch = self.tele_switch("w9-tele-quiet", q.enabled, flipped, cx);
        let mut rows = vec![self.flash_row("tgQuiet", Self::option_row("w9.tele.quiet", Some("w9.tele.quietHint"), switch, cx), cx)];
        if q.enabled {
            let base = q.clone();
            let from = self.tele_time("w9-tele-quiet-from", &q.from, Some(&q.to), move |from| tele::quiet_args(&Quiet { from, ..base.clone() }), cx);
            let base = q.clone();
            let to = self.tele_time("w9-tele-quiet-to", &q.to, Some(&q.from), move |to| tele::quiet_args(&Quiet { to, ..base.clone() }), cx);
            rows.push(Self::option_row("w9.tele.quietFrom", None, from, cx));
            rows.push(Self::option_row("w9.tele.quietTo", None, to, cx));
        }
        rows
    }

    fn summary_rows(&self, s: &Summary, cx: &mut Context<Self>) -> Vec<Div> {
        let flipped = tele::summary_args(&Summary { enabled: !s.enabled, ..s.clone() });
        let switch = self.tele_switch("w9-tele-summary", s.enabled, flipped, cx);
        let mut rows = vec![self.flash_row("tgSummary", Self::option_row("w9.tele.summary", Some("w9.tele.summaryHint"), switch, cx), cx)];
        if s.enabled {
            let base = s.clone();
            let at = self.tele_time("w9-tele-summary-at", &s.at, None, move |at| tele::summary_args(&Summary { at, ..base.clone() }), cx);
            rows.push(Self::option_row("w9.tele.summaryAt", None, at, cx));
        }
        rows
    }

    fn brief_rows(&self, b: Brief, cx: &mut Context<Self>) -> Vec<Div> {
        let morning = self.tele_switch("w9-tele-brief-morning", b.morning, tele::brief_args(Brief { morning: !b.morning, ..b }), cx);
        let idle = self.idle(Section::Telegram);
        let mut seg = kit::segmented(cx).when(!idle, |d| d.opacity(BUSY_OPACITY));
        for h in BRIEF_HOURS {
            let args = tele::brief_args(Brief { hours: h, ..b });
            seg = seg.child(
                kit::segment(SharedString::from(format!("w9-tele-brief-{h}")), t(cx, hours_key(h)), h == b.hours, cx)
                    .debug_selector(move || format!("w9-tele-brief-{h}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if h != b.hours {
                            this.set_tele_patch(args.clone(), cx);
                        }
                    })),
            );
        }
        vec![
            self.flash_row("tgBrief", Self::option_row("w9.tele.brief.morning", Some("w9.tele.brief.morningHint"), morning, cx), cx),
            Self::option_row("w9.tele.brief.every", Some("w9.tele.brief.everyHint"), seg, cx),
        ]
    }

    pub(super) fn telegram_times(&self, tv: &Tele, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = Vec::new();
        if !tv.configured {
            return rows;
        }
        if let Some(q) = &tv.quiet {
            rows.extend(self.quiet_rows(q, cx));
        }
        if let Some(s) = &tv.summary {
            rows.extend(self.summary_rows(s, cx));
        }
        if let Some(b) = tv.brief {
            rows.extend(self.brief_rows(b, cx));
        }
        rows
    }
}
