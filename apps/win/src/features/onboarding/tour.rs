use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels;
use crate::vm::onboarding::{self as ob, Line};
use crate::vm::prefs_store;
use crate::vm::status::Status;
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TourStep {
    Intro(usize),
    Setup,
}

pub struct OnboardingView {
    focus: FocusHandle,
    steps: Vec<&'static str>,
    at: usize,
    status_line: Line,
    hooks: Line,
    busy: Option<&'static str>,
    failed: bool,
}

impl EventEmitter<Dismiss> for OnboardingView {}

impl Focusable for OnboardingView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn line_from(reply: Result<Value, channels::ChannelError>) -> Line {
    ob::line_of(reply.ok().as_ref().and_then(Value::as_str))
}

impl OnboardingView {
    pub fn new(cx: &mut Context<Self>) -> OnboardingView {
        let mut v = OnboardingView { focus: cx.focus_handle(), steps: ob::tour_steps(), at: 0, status_line: Line::Unavailable, hooks: Line::Unavailable, busy: None, failed: false };
        v.refresh(cx);
        v
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        channels::request(cx, ob::STATUS_LINE, Vec::new(), |this, r, cx| {
            this.status_line = line_from(r);
            crate::vm::setup_chip::publish_lines(this.status_line, this.hooks, cx);
            cx.notify();
        });
        channels::request(cx, ob::HOOKS, Vec::new(), |this, r, cx| {
            this.hooks = line_from(r);
            crate::vm::setup_chip::publish_lines(this.status_line, this.hooks, cx);
            cx.notify();
        });
    }

    pub fn step(&self) -> TourStep {
        if self.at < self.steps.len() { TourStep::Intro(self.at) } else { TourStep::Setup }
    }

    pub fn total(&self) -> usize {
        self.steps.len() + 1
    }

    pub fn go(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.at = self.at.saturating_add_signed(delta).min(self.steps.len());
        cx.notify();
    }

    pub fn pending(&self, cx: &App) -> Vec<String> {
        prefs_store::try_get(cx).map(|p| ob::pending(p, self.status_line, self.hooks)).unwrap_or_default()
    }

    pub fn finish(&mut self, cx: &mut Context<Self>) {
        let left = self.pending(cx);
        let version = crate::boot::single::version().to_owned();
        prefs_store::update(cx, |p| {
            ob::finish_tour(p, &version);
            p.onboarding.setup_done = left.is_empty();
        });
        cx.emit(Dismiss);
    }

    pub fn setup_failed(&self) -> bool {
        self.failed
    }

    pub fn enable(&mut self, id: &str, cx: &mut Context<Self>) {
        match id {
            "notify" | "toast" => {
                let flag = if id == "notify" { "notifyEnable" } else { "toast" };
                prefs_store::update(cx, |p| p.set_flag(flag, true));
                crate::vm::setup_chip::publish_lines(self.status_line, self.hooks, cx);
                cx.notify();
            }
            "statusLine" => self.write(ob::STATUS_LINE_ENABLE, Vec::new(), "statusLine", cx),
            "hooks" => self.write(ob::HOOKS_SET, vec![json!(true)], "hooks", cx),
            _ => {}
        }
    }

    fn write(&mut self, channel: &'static str, args: Vec<Value>, id: &'static str, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(id);
        self.failed = false;
        cx.notify();
        channels::request(cx, channel, args, |this, r, cx| {
            this.busy = None;
            this.failed = !matches!(r.as_ref().ok().and_then(Value::as_str), Some("ok" | "ours" | "cancelled"));
            this.refresh(cx);
            cx.notify();
        });
    }

    fn setup_rows(&self, cx: &mut Context<Self>) -> Vec<gpui::Div> {
        let Some(prefs) = prefs_store::try_get(cx).cloned() else { return Vec::new() };
        let mut rows = Vec::new();
        for item in ob::items(&prefs, self.status_line, self.hooks) {
            let id = item.id.clone();
            let control = if item.on {
                div().flex().items_center().gap(Space::SM).child(kit::icon(Icon::Check, Tone::Status(Status::Done), cx)).child(kit::caption(t(cx, "w6.setup.on"), cx))
            } else if item.available {
                let busy = self.busy == Some(if id == "hooks" { "hooks" } else { "statusLine" }) && matches!(id.as_str(), "hooks" | "statusLine");
                let go = id.clone();
                div().child(
                    kit::button(SharedString::from(format!("setup-{id}")), None, t(cx, "w6.setup.enable"), ButtonKind::Secondary, !busy, cx).on_click(cx.listener(move |this, _, _, cx| this.enable(&go, cx))),
                )
            } else {
                div().flex().items_center().gap(Space::SM).child(kit::icon(Icon::Info, Tone::Tertiary, cx)).child(kit::caption(t(cx, "w6.setup.unavailable"), cx))
            };
            rows.push(kit::setting_row(t(cx, &format!("w6.setup.{id}")), Some(t(cx, &format!("w6.setup.{id}.hint"))), control, cx));
        }
        rows
    }
}

impl Render for OnboardingView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let step = self.step();
        let last = step == TourStep::Setup;
        let (title, body) = match step {
            TourStep::Intro(i) => {
                let id = self.steps[i];
                (t(cx, &format!("w6.tour.{id}.title")), div().flex().flex_col().gap(Space::XL).child(kit::body(t(cx, &format!("w6.tour.{id}.body")), cx)))
            }
            TourStep::Setup => {
                let mut col = div().flex().flex_col().gap(Space::MD).child(kit::body(t(cx, "w6.setup.body"), cx));
                col = col.children(self.setup_rows(cx));
                if self.failed {
                    col = col.child(kit::notice(t(cx, "w6.setup.failed"), cx));
                }
                (t(cx, "w6.setup.title"), col)
            }
        };
        let progress = t_args(cx, "w6.tour.progress", &[("n", (self.at + 1).to_string()), ("total", self.total().to_string())]);
        let back = kit::button("onboarding-back", None, t(cx, "w6.tour.back"), ButtonKind::Secondary, self.at > 0, cx).on_click(cx.listener(|this, _, _, cx| this.go(-1, cx)));
        let next = if last {
            kit::button("onboarding-done", None, t(cx, "w6.tour.done"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.finish(cx)))
        } else {
            kit::button("onboarding-next", None, t(cx, "w6.tour.next"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.go(1, cx)))
        };
        let skip = kit::button("onboarding-skip", None, t(cx, "w6.tour.skip"), ButtonKind::Secondary, !last, cx).on_click(cx.listener(|this, _, _, cx| this.finish(cx)));
        let foot = kit::modal_foot(cx).child(kit::caption(progress, cx).flex_1()).child(skip).child(back).child(next);
        kit::modal(cx)
            .id(super::TOUR_ID)
            .debug_selector(|| "onboarding-modal".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
                "escape" => this.finish(cx),
                "left" => this.go(-1, cx),
                "right" => this.go(1, cx),
                _ => {}
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_W)
            .max_h(Size::MODAL_H)
            .child(kit::modal_head(Icon::Help, title, cx))
            .child(div().id("onboarding-body").flex_1().min_h_0().overflow_y_scroll().p(Space::X3L).child(body))
            .child(foot)
    }
}
