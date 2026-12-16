use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use crate::vm::orbit::OrbitSession;
use crate::vm::status::Status;
use gpui::{Context, Div, IntoElement, SharedString, div, prelude::*};
use crate::vm::dto::Terminal;
use crate::vm::state::MonitorState;
use core_vm::derive::compact::LONG_WAIT_MS;
use core_vm::derive::provider::quiet_for;

pub const QUIET_MIN: f64 = LONG_WAIT_MS / 60_000.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Signal {
    Quiet { minutes: u64 },
    Denied { count: u32, tools: Vec<String> },
    LimitHit { auto_resume: bool },
    Mode(String),
}

pub fn signals_of(t: &Terminal, now_ms: f64) -> Vec<Signal> {
    let mut out = Vec::new();
    if let Some(q) = quiet_for(t.status == "working", t.last_activity_at.as_deref(), now_ms, QUIET_MIN) {
        out.push(Signal::Quiet { minutes: (q / 60_000.0).floor() as u64 });
    }
    if let Some(n) = t.denied_count.filter(|n| *n > 0) {
        out.push(Signal::Denied { count: n, tools: t.denied_tools.clone() });
    }
    if let Some(l) = &t.limit_hit {
        out.push(Signal::LimitHit { auto_resume: l.auto_resume });
    }
    if let Some(m) = t.permission_mode.clone().filter(|m| !m.is_empty()) {
        out.push(Signal::Mode(m));
    }
    out
}

pub fn signals_in(state: &MonitorState, id: &str, now_ms: f64) -> Vec<Signal> {
    state.terminal(id).map(|t| signals_of(t, now_ms)).unwrap_or_default()
}

impl OrbitView {
    pub(super) fn signals_row(&self, s: &OrbitSession, cx: &mut Context<Self>) -> Option<Div> {
        if !s.is_local() {
            return None;
        }
        let now = jiff::Timestamp::now().as_millisecond() as f64;
        let list = signals_in(&self.vm.read(cx).state, &s.id, now);
        if list.is_empty() {
            return None;
        }
        let mut row = div().flex().flex_wrap().items_center().gap(Space::SM);
        for sig in list {
            row = row.child(match sig {
                Signal::Quiet { minutes } => kit::tone_chip(Some(Icon::Clock), t_args(cx, "card.signal.quiet", &[("min", minutes.to_string())]), Tone::Status(Status::Waiting), cx).into_any_element(),
                Signal::Denied { count, tools } => {
                    let label = t_args(cx, "card.signal.denied", &[("count", count.to_string())]);
                    let chip = kit::tone_chip(Some(Icon::Shield), label, Tone::Status(Status::Error), cx);
                    if tools.is_empty() { chip.into_any_element() } else { chip.id("sig-denied").tooltip(kit::tip(SharedString::from(tools.join(", ")))).into_any_element() }
                }
                Signal::LimitHit { auto_resume } => {
                    kit::tone_chip(Some(Icon::Clock), t(cx, if auto_resume { "card.signal.limitAuto" } else { "card.signal.limit" }), Tone::Status(Status::Error), cx).into_any_element()
                }
                Signal::Mode(m) => kit::tag(SharedString::from(m), cx).into_any_element(),
            });
        }
        Some(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto_marks::LimitHit;

    fn term() -> Terminal {
        Terminal { id: "a".into(), status: "working".into(), ..Default::default() }
    }

    #[test]
    fn quiet_only_for_working_sessions_past_threshold() {
        let now = jiff::Timestamp::now();
        let old = now.checked_sub(jiff::SignedDuration::from_secs(9 * 60)).unwrap().to_string();
        let mut t = Terminal { last_activity_at: Some(old.clone()), ..term() };
        assert_eq!(signals_of(&t, now.as_millisecond() as f64), vec![Signal::Quiet { minutes: 9 }]);
        t.status = "idle".into();
        assert!(signals_of(&t, now.as_millisecond() as f64).is_empty());
        t.status = "working".into();
        t.last_activity_at = Some(now.to_string());
        assert!(signals_of(&t, now.as_millisecond() as f64).is_empty());
    }

    #[test]
    fn denied_limit_and_mode_show_and_zero_denied_hides() {
        let mut t = Terminal { denied_count: Some(2), denied_tools: vec!["Bash".into()], permission_mode: Some("plan".into()), ..term() };
        t.limit_hit = Some(LimitHit { at: "x".into(), resets_at: None, window: None, auto_resume: true });
        let s = signals_of(&t, 0.0);
        assert_eq!(s.len(), 3);
        assert!(matches!(s[0], Signal::Denied { count: 2, .. }));
        t.denied_count = Some(0);
        assert_eq!(signals_of(&t, 0.0).len(), 2);
    }
}
