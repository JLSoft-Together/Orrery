use crate::vm::prefs_store;
use core_vm::motion::{Ease, Mode, MotionPrefs, SPINNER_PERIOD_MS, SpinnerFrame, Token, spinner_frame};
use gpui::{Animation, App, Global};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const PREF_KEY: &str = "ccm.next.motion";

static VISIBLE: AtomicBool = AtomicBool::new(true);

pub struct MotionState(pub MotionPrefs);

impl Global for MotionState {}

pub fn set_visible(visible: bool) {
    VISIBLE.store(visible, Ordering::Relaxed);
}

pub fn visible() -> bool {
    VISIBLE.load(Ordering::Relaxed)
}

#[cfg(windows)]
pub fn os_reduced() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW};
    let mut on: windows::core::BOOL = true.into();
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&mut on as *mut windows::core::BOOL).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    read.is_ok() && !on.as_bool()
}

#[cfg(not(windows))]
pub fn os_reduced() -> bool {
    std::env::var("ORRERY_WIN_OS_REDUCE_MOTION").is_ok_and(|v| v == "1")
}

pub fn install(stored: Option<&str>, os_reduced: bool, cx: &mut App) {
    cx.set_global(MotionState(MotionPrefs::from_stored(stored, os_reduced)));
}

pub fn install_from_prefs(cx: &mut App) {
    let stored = prefs_store::try_get(cx).and_then(|p| p.motion.clone());
    install(stored.as_deref(), os_reduced(), cx);
}

pub fn prefs(cx: &App) -> MotionPrefs {
    cx.try_global::<MotionState>().map(|s| s.0).unwrap_or_default()
}

pub fn mode(cx: &App) -> Mode {
    prefs(cx).effective()
}

pub fn refresh_os(cx: &mut App) {
    let now = os_reduced();
    if prefs(cx).os_reduced == now {
        return;
    }
    let mut p = prefs(cx);
    p.os_reduced = now;
    cx.set_global(MotionState(p));
    cx.refresh_windows();
}

pub fn set_pref(mode: Option<Mode>, cx: &mut App) {
    prefs_store::update(cx, |p| p.motion = mode.map(|m| m.as_str().to_owned()));
    let mut p = prefs(cx);
    p.mode = mode;
    cx.set_global(MotionState(p));
    cx.refresh_windows();
}

pub fn duration(prefs: &MotionPrefs, token: Token) -> Option<Duration> {
    (prefs.dur_ms(token) > 0).then(|| prefs.dur(token))
}

pub fn animation(token: Token, ease: Ease, cx: &App) -> Option<Animation> {
    duration(&prefs(cx), token).map(|d| Animation::new(d).with_easing(ease.curve()))
}

pub fn animation_for(prefs: &MotionPrefs, token: Token, ease: Ease) -> Option<Animation> {
    duration(prefs, token).map(|d| Animation::new(d).with_easing(ease.curve()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpinnerPlan {
    Static,
    Rotating,
}

pub fn spinner_plan(prefs: &MotionPrefs, visible: bool) -> SpinnerPlan {
    match (visible, spinner_frame(prefs, 0)) {
        (true, SpinnerFrame::Rotating { .. }) => SpinnerPlan::Rotating,
        _ => SpinnerPlan::Static,
    }
}

pub fn spinner_angle_deg(prefs: &MotionPrefs, phase: f32) -> Option<f32> {
    let elapsed = (phase.clamp(0.0, 1.0) * SPINNER_PERIOD_MS as f32) as u64;
    match spinner_frame(prefs, elapsed) {
        SpinnerFrame::Rotating { angle_deg, .. } => Some(angle_deg),
        SpinnerFrame::Static => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(mode: Mode) -> MotionPrefs {
        MotionPrefs::new(Some(mode), false)
    }

    #[test]
    fn off_has_no_duration_and_no_animation() {
        for t in Token::ALL {
            assert!(duration(&p(Mode::Off), t).is_none());
            assert!(animation_for(&p(Mode::Off), t, Ease::Standard).is_none());
        }
    }

    #[test]
    fn full_animates_tokens_with_duration() {
        assert_eq!(duration(&p(Mode::Full), Token::Base), Some(Duration::from_millis(220)));
        assert!(duration(&p(Mode::Full), Token::Instant).is_some());
        assert!(duration(&p(Mode::Reduced), Token::Press).is_none());
        assert!(duration(&p(Mode::Reduced), Token::Base).is_some());
    }

    #[test]
    fn os_reduce_applies_only_without_stored_pref() {
        assert_eq!(MotionPrefs::from_stored(None, true).effective(), Mode::Reduced);
        assert_eq!(MotionPrefs::from_stored(Some("full"), true).effective(), Mode::Full);
        assert_eq!(MotionPrefs::from_stored(Some("bogus"), true).effective(), Mode::Reduced);
        assert_eq!(MotionPrefs::from_stored(None, false).effective(), Mode::Full);
    }

    #[test]
    fn spinner_rotates_only_in_full_and_visible() {
        assert_eq!(spinner_plan(&p(Mode::Full), true), SpinnerPlan::Rotating);
        assert_eq!(spinner_plan(&p(Mode::Full), false), SpinnerPlan::Static);
        assert_eq!(spinner_plan(&p(Mode::Reduced), true), SpinnerPlan::Static);
        assert_eq!(spinner_plan(&p(Mode::Off), true), SpinnerPlan::Static);
    }

    #[test]
    fn spinner_angle_follows_phase() {
        assert_eq!(spinner_angle_deg(&p(Mode::Full), 0.0), Some(0.0));
        let half = spinner_angle_deg(&p(Mode::Full), 0.5).unwrap();
        assert!((half - 180.0).abs() < 1.0);
        assert_eq!(spinner_angle_deg(&p(Mode::Off), 0.5), None);
    }

    #[test]
    fn pref_key_matches_web() {
        assert_eq!(PREF_KEY, "ccm.next.motion");
    }
}
