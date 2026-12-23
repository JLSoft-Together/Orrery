use super::prefs::Prefs;
use core_vm::settings::setup::{SETUP_COUNTED, SetupItemState, chip_visible, pending_setup};
use core_vm::settings::{WhatsNewGate, can_offer_whats_new, tour};
use core_vm::update::changelog::{Release, changelog, compare_semver, is_fresh_install, should_show_whats_new};
use serde::{Deserialize, Serialize};

pub const STATUS_LINE: &str = "ccm:statusline-state";
pub const HOOKS: &str = "ccm:hooks-state";
pub const STATUS_LINE_ENABLE: &str = "ccm:statusline-enable";
pub const HOOKS_SET: &str = "ccm:hooks-set";
pub const RELEASES_SHOWN: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnboardingPrefs {
    pub whats_new_seen: Option<String>,
    pub tour_done: bool,
    pub setup_done: bool,
    pub setup_hidden: bool,
}

impl OnboardingPrefs {
    pub fn sanitized(mut self) -> OnboardingPrefs {
        self.whats_new_seen = self.whats_new_seen.filter(|v| !v.is_empty() && v.len() <= 64);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intro {
    Tour,
    WhatsNew,
    Nothing,
}

pub fn decide(p: &OnboardingPrefs, version: &str) -> Intro {
    let stored = |k: &str| match k {
        "ccm.setupDone" => p.setup_done,
        "ccm.tourDone" | "ccm.tourWorkspaceDone" => p.tour_done,
        _ => false,
    };
    if is_fresh_install(stored) && p.whats_new_seen.is_none() {
        return Intro::Tour;
    }
    let due = should_show_whats_new(p.whats_new_seen.as_deref(), version) && !unseen(p.whats_new_seen.as_deref()).is_empty();
    let gate = WhatsNewGate { due, ..WhatsNewGate::default() };
    if can_offer_whats_new(&gate) { Intro::WhatsNew } else { Intro::Nothing }
}

fn unseen(seen: Option<&str>) -> Vec<Release> {
    changelog().into_iter().filter(|r| seen.is_none_or(|s| compare_semver(r.version, s) > 0.0)).collect()
}

pub fn unseen_releases(seen: Option<&str>, limit: usize) -> Vec<ReleaseView> {
    let fresh = unseen(seen);
    if fresh.is_empty() { releases(limit) } else { fresh.iter().take(limit).map(view_of).collect() }
}

pub fn finish_tour(p: &mut Prefs, version: &str) {
    p.onboarding.tour_done = true;
    p.onboarding.whats_new_seen = Some(version.to_owned());
}

pub fn mark_seen(p: &mut Prefs, version: &str) {
    p.onboarding.whats_new_seen = Some(version.to_owned());
}

pub fn tour_steps() -> Vec<&'static str> {
    tour("monitor").map(|t| t.steps.iter().map(|s| s.id).collect()).unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    On,
    Off,
    Unavailable,
}

pub fn line_of(raw: Option<&str>) -> Line {
    match raw {
        Some("ours") => Line::On,
        Some("none" | "partial") => Line::Off,
        _ => Line::Unavailable,
    }
}

pub fn items(p: &Prefs, status_line: Line, hooks: Line) -> Vec<SetupItemState> {
    let line = |id: &str, l: Line| SetupItemState { id: id.to_owned(), available: l != Line::Unavailable, on: l == Line::On };
    vec![
        SetupItemState { id: "notify".to_owned(), available: true, on: p.flag("notifyEnable") },
        SetupItemState { id: "toast".to_owned(), available: true, on: p.flag("toast") },
        line("statusLine", status_line),
        line("hooks", hooks),
    ]
}

pub fn pending(p: &Prefs, status_line: Line, hooks: Line) -> Vec<String> {
    pending_setup(&items(p, status_line, hooks))
}

pub fn chip_shown(p: &Prefs, pending: &[String]) -> bool {
    let flag = |b: bool| b.then_some("1");
    chip_visible(pending, core_vm::settings::setup::chip_hidden(flag(p.onboarding.setup_hidden), flag(p.onboarding.setup_done)))
}

pub fn counted() -> &'static [&'static str] {
    &SETUP_COUNTED
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseView {
    pub version: String,
    pub date: String,
    pub items: Vec<(String, String)>,
}

pub fn releases(limit: usize) -> Vec<ReleaseView> {
    changelog().iter().take(limit).map(view_of).collect()
}

fn view_of(r: &Release) -> ReleaseView {
    ReleaseView { version: r.version.to_owned(), date: r.date.to_owned(), items: r.items.iter().map(|i| (i.en.to_owned(), i.vi.to_owned())).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_install_gets_the_tour_and_never_the_whats_new() {
        let p = OnboardingPrefs::default();
        assert_eq!(decide(&p, "5.0.0"), Intro::Tour);
        let mut prefs = Prefs::default();
        finish_tour(&mut prefs, "5.0.0");
        assert!(prefs.onboarding.tour_done);
        assert_eq!(decide(&prefs.onboarding, "5.0.0"), Intro::Nothing);
    }

    #[test]
    fn upgrade_shows_whats_new_once() {
        let mut prefs = Prefs::default();
        prefs.onboarding.tour_done = true;
        prefs.onboarding.whats_new_seen = Some("4.1.0".into());
        assert_eq!(decide(&prefs.onboarding, "4.1.1"), Intro::WhatsNew);
        mark_seen(&mut prefs, "4.1.1");
        assert_eq!(decide(&prefs.onboarding, "4.1.1"), Intro::Nothing);
        assert_eq!(decide(&prefs.onboarding, ""), Intro::Nothing);
    }

    #[test]
    fn whats_new_skips_releases_already_seen() {
        let newest = changelog()[0].version;
        let mut prefs = Prefs::default();
        prefs.onboarding.tour_done = true;
        prefs.onboarding.whats_new_seen = Some(newest.into());
        assert_eq!(decide(&prefs.onboarding, "9.0.0-preview.1"), Intro::Nothing);
        prefs.onboarding.whats_new_seen = Some("4.1.0".into());
        let list = unseen_releases(Some("4.1.0"), RELEASES_SHOWN);
        assert!(!list.is_empty() && list.iter().all(|r| compare_semver(&r.version, "4.1.0") > 0.0));
        assert_eq!(decide(&prefs.onboarding, "9.0.0"), Intro::WhatsNew);
    }

    #[test]
    fn tour_steps_come_from_core() {
        assert_eq!(tour_steps(), ["welcome", "tabs", "palette"]);
    }

    #[test]
    fn setup_items_follow_prefs_and_bridge_state() {
        let mut p = Prefs::default();
        assert_eq!(line_of(Some("ours")), Line::On);
        assert_eq!(line_of(Some("partial")), Line::Off);
        assert_eq!(line_of(Some("other")), Line::Unavailable);
        assert_eq!(line_of(None), Line::Unavailable);
        assert!(pending(&p, Line::On, Line::On).is_empty());
        assert_eq!(pending(&p, Line::Off, Line::Off), ["statusLine", "hooks"]);
        assert!(pending(&p, Line::Unavailable, Line::Unavailable).is_empty());
        p.set_flag("toast", false);
        assert_eq!(pending(&p, Line::On, Line::On), ["toast"]);
    }

    #[test]
    fn chip_hides_when_dismissed_or_done() {
        let mut p = Prefs::default();
        let left = vec!["hooks".to_owned()];
        assert!(chip_shown(&p, &left));
        p.onboarding.setup_hidden = true;
        assert!(!chip_shown(&p, &left));
        p.onboarding.setup_hidden = false;
        assert!(!chip_shown(&p, &[]));
        p.onboarding.setup_done = true;
        assert!(!chip_shown(&p, &left));
    }

    #[test]
    fn releases_are_newest_first_and_capped() {
        let list = releases(RELEASES_SHOWN);
        assert_eq!(list.len(), RELEASES_SHOWN);
        assert!(list.iter().all(|r| !r.items.is_empty()));
        assert!(counted().contains(&"hooks"));
    }
}
