use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, DialogSize, Dismiss, Timer, Tone};
use crate::ui::tokens::Space;
use crate::vm::channels;
use crate::vm::status::Status;
use core_vm::derive::cli_version::{CliRow, CliVersions, cli_rows, doctor_command, update_command};
use gpui::{App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton, Render, Subscription, Window, div, prelude::*};
use serde_json::Value;
use std::time::{Duration, Instant};

pub const ID: &str = "cli-versions";
pub const VERSIONS: &str = "ccm:cli-versions";
pub const EVERY: Duration = Duration::from_secs(600);
pub const TICK: Duration = Duration::from_secs(60);

pub fn due(since: Option<Duration>, force: bool) -> bool {
    force || since.is_none_or(|d| d >= EVERY)
}

pub fn rows_of(reply: &Value) -> Vec<CliRow> {
    cli_rows(serde_json::from_value::<CliVersions>(reply.clone()).ok().as_ref())
}

#[derive(Default)]
pub struct CliFeed {
    rows: Vec<CliRow>,
    checking: bool,
    last: Option<Instant>,
    poll: Timer,
}

impl CliFeed {
    pub fn start(&mut self, cx: &mut Context<Self>) {
        if self.poll.is_set() {
            return;
        }
        self.load(false, cx);
        self.tick(cx);
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        self.poll.set(cx, TICK, |f: &mut CliFeed, cx| {
            if f.last.is_none() || cx.active_window().is_some() {
                f.load(false, cx);
            }
            f.tick(cx);
        });
    }

    pub fn rows(&self) -> &[CliRow] {
        &self.rows
    }

    pub fn checking(&self) -> bool {
        self.checking
    }

    pub fn outdated(&self) -> bool {
        self.rows.iter().any(|r| r.outdated)
    }

    pub fn load(&mut self, force: bool, cx: &mut Context<Self>) {
        if self.checking || !due(self.last.map(|l| l.elapsed()), force) {
            return;
        }
        self.checking = true;
        channels::request(cx, VERSIONS, Vec::new(), |f: &mut CliFeed, reply, cx| {
            f.checking = false;
            if let Ok(v) = reply {
                f.last = Some(Instant::now());
                f.rows = rows_of(&v);
            }
            cx.notify();
        });
        cx.notify();
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CliEvent {
    Type(String),
}

pub struct CliDialog {
    feed: Entity<CliFeed>,
    focus: FocusHandle,
    _sub: Subscription,
}

impl EventEmitter<Dismiss> for CliDialog {}
impl EventEmitter<CliEvent> for CliDialog {}

impl Focusable for CliDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl CliDialog {
    pub fn new(feed: Entity<CliFeed>, cx: &mut Context<Self>) -> CliDialog {
        let sub = cx.observe(&feed, |_, _, cx| cx.notify());
        CliDialog { feed, focus: cx.focus_handle(), _sub: sub }
    }

    fn row_el(&self, ix: usize, r: &CliRow, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let status = if r.outdated { Status::Waiting } else { Status::Done };
        let state = if r.outdated {
            "x4.cli.older"
        } else if r.newer {
            "x4.cli.newer"
        } else {
            "x4.cli.match"
        };
        let (name_icon, name) = if r.id == "codex" { (Icon::Codex, "x4.cli.codex") } else { (Icon::Claude, "x4.cli.claude") };
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::icon(name_icon, Tone::Secondary, cx))
            .child(div().flex_1().min_w_0().child(t(cx, name)))
            .child(kit::status_label(status, t(cx, state), cx));
        let versions = kit::caption(t_args(cx, "x4.cli.versions", &[("installed", r.installed.clone()), ("verified", r.verified.clone())]), cx);
        let actions = r.outdated.then(|| {
            let (up, doc) = (update_command(&r.id), doctor_command(&r.id));
            div()
                .flex()
                .gap(Space::MD)
                .child(div().debug_selector(move || format!("cli.update.{ix}")).child(kit::button(("cli-update", ix), Some(Icon::Terminal), t(cx, "x4.cli.update"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |_, _, _, cx| cx.emit(CliEvent::Type(up.clone()))))))
                .child(div().debug_selector(move || format!("cli.doctor.{ix}")).child(kit::button(("cli-doctor", ix), Some(Icon::Terminal), t(cx, "x4.cli.doctor"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |_, _, _, cx| cx.emit(CliEvent::Type(doc.clone()))))))
        });
        div().flex().flex_col().gap(Space::XS).child(head).child(versions).children(actions)
    }
}

impl Render for CliDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (rows, checking) = {
            let f = self.feed.read(cx);
            (f.rows.clone(), f.checking)
        };
        let mut body = div().flex().flex_col().gap(Space::XL);
        for (ix, r) in rows.iter().enumerate() {
            body = body.child(self.row_el(ix, r, cx));
        }
        let body = body.child(kit::caption(t(cx, "x4.cli.note"), cx));
        let label = t(cx, if checking { "x4.cli.checking" } else { "x4.cli.refresh" });
        let refresh = kit::button("cli-refresh", Some(Icon::Refresh), label, ButtonKind::Secondary, !checking, cx).on_click(cx.listener(|this, _, _, cx| this.feed.update(cx, |f, cx| f.load(true, cx))));
        let close = kit::button("cli-close", None, t(cx, "x4.cli.close"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss)));
        let footer = div().flex().items_center().justify_between().gap(Space::MD).child(refresh).child(close);
        kit::dialog_sized(DialogSize::Md, Icon::Terminal, t(cx, "x4.cli.title"), body, footer, cx)
            .debug_selector(|| "cli-dialog".into())
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    cx.emit(Dismiss);
                }
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nothing_shows_without_data_and_only_older_counts() {
        assert!(rows_of(&Value::Null).is_empty());
        assert!(rows_of(&json!({"claude": null, "codex": "unknown"})).is_empty());
        assert!(!rows_of(&json!({"claude": "99.0.0"})).iter().any(|r| r.outdated));
        assert!(rows_of(&json!({"claude": "0.0.1"})).iter().any(|r| r.outdated));
    }

    #[test]
    fn checks_at_most_every_ten_minutes_unless_forced() {
        assert!(due(None, false));
        assert!(!due(Some(Duration::from_secs(599)), false));
        assert!(due(Some(EVERY), false));
        assert!(due(Some(Duration::ZERO), true));
    }
}
