use super::launch::LaunchAgent;
use super::layouts::{SavedLayout, sanitize_all};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const FILE: &str = "prefs-v1.json";
pub const FONT_MIN: u8 = 10;
pub const FONT_MAX: u8 = 22;
pub const FONT_DEFAULT: u8 = 14;
pub const PINNED_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: Option<String>,
    pub locale: Option<String>,
    pub term_font: u8,
    pub ui_font: Option<String>,
    pub code_font: Option<String>,
    pub default_agent: LaunchAgent,
    pub last_agent: Option<LaunchAgent>,
    pub models: BTreeMap<String, String>,
    pub group_weights: Vec<f32>,
    pub notifications: bool,
    pub changes_side: SidePanel,
    pub files_side: SidePanel,
    pub log_side: SidePanel,
    pub log_split: Option<f32>,
    #[serde(deserialize_with = "or_default")]
    pub log_favorites: Option<String>,
    #[serde(deserialize_with = "or_default")]
    pub log_refs_view: Option<String>,
    #[serde(deserialize_with = "or_default")]
    pub log_refs: SidePanel,
    pub code_wrap: bool,
    pub explorer_tab: Option<String>,
    pub quick_recent: Vec<core_vm::nav::RecentFile>,
    pub diff_opts: Option<String>,
    pub pinned: Vec<String>,
    pub notes: BTreeMap<String, String>,
    pub layouts: Vec<SavedLayout>,
    pub rail_mode: RailMode,
    pub orbit_board: bool,
    pub board_compact: bool,
    pub commands_open: bool,
    pub project_order: Vec<String>,
    pub start_layout: Option<String>,
    pub last_layout: Option<SavedLayout>,
    pub launch_templates: Vec<core_vm::workspace::templates::LaunchTemplate>,
    pub project_defaults: core_vm::workspace::templates::ProjectDefaults,
    pub project_mru: Vec<super::launch_prefs::MruEntry>,
    pub secret_guard: bool,
    pub queue_auto: bool,
    pub clash_toast: bool,
    pub clash_ignored: Vec<String>,
    pub queues: BTreeMap<String, super::prompt_queue::PaneQueue>,
    pub resume: Vec<super::resume::ResumeEntry>,
    pub resume_text: Option<String>,
    pub context_warn: u64,
    pub context_warned: Vec<String>,
    #[serde(rename = "ccm.next.motion")]
    pub motion: Option<String>,
    #[serde(rename = "ccm.native.forceWeb")]
    pub force_web: Vec<String>,
    #[serde(rename = "ccm.settings.page")]
    pub settings_page: Option<String>,
    pub ccm: BTreeMap<String, String>,
    pub onboarding: super::onboarding::OnboardingPrefs,
    pub custom_theme: Option<String>,
    #[serde(deserialize_with = "or_default")]
    pub side_right: RightSide,
    #[serde(rename = "ccm.shortcuts", deserialize_with = "or_default")]
    pub shortcuts: Option<String>,
    #[serde(rename = "ccm.tips", deserialize_with = "or_default")]
    pub tips_state: Option<String>,
    #[serde(rename = "ccm.cmdhist.removed", deserialize_with = "or_default")]
    pub cmd_removed: BTreeMap<String, Vec<u64>>,
    pub legacy_seeded: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RightSide {
    pub open: bool,
    pub width: Option<f32>,
    pub tab: Option<String>,
}

impl RightSide {
    pub fn sanitized(self) -> RightSide {
        let width = self.width.filter(|w| w.is_finite() && *w > 0.0 && *w < 10_000.0);
        let tab = self.tab.filter(|t| !t.is_empty() && t.len() <= 32);
        RightSide { open: self.open, width, tab }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RailMode {
    #[default]
    Full,
    Compact,
    Icons,
}

impl RailMode {
    pub fn next(self) -> RailMode {
        match self {
            RailMode::Full => RailMode::Compact,
            RailMode::Compact => RailMode::Icons,
            RailMode::Icons => RailMode::Full,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            RailMode::Full => "rail.mode.full",
            RailMode::Compact => "rail.mode.compact",
            RailMode::Icons => "rail.mode.icons",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidePanel {
    pub width: Option<f32>,
    pub collapsed: bool,
}

impl SidePanel {
    pub fn sanitized(self) -> SidePanel {
        SidePanel { width: self.width.filter(|w| w.is_finite() && *w > 0.0 && *w < 10_000.0), collapsed: self.collapsed }
    }
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            theme: None,
            locale: None,
            term_font: FONT_DEFAULT,
            ui_font: None,
            code_font: None,
            default_agent: LaunchAgent::Claude,
            last_agent: None,
            models: BTreeMap::new(),
            group_weights: Vec::new(),
            notifications: true,
            changes_side: SidePanel::default(),
            files_side: SidePanel::default(),
            log_side: SidePanel::default(),
            log_split: None,
            log_favorites: None,
            log_refs_view: None,
            log_refs: SidePanel::default(),
            code_wrap: false,
            explorer_tab: None,
            quick_recent: Vec::new(),
            diff_opts: None,
            pinned: Vec::new(),
            notes: BTreeMap::new(),
            layouts: Vec::new(),
            rail_mode: RailMode::Full,
            orbit_board: false,
            board_compact: false,
            commands_open: true,
            project_order: Vec::new(),
            start_layout: None,
            last_layout: None,
            launch_templates: Vec::new(),
            project_defaults: core_vm::workspace::templates::ProjectDefaults::default(),
            project_mru: Vec::new(),
            secret_guard: true,
            queue_auto: true,
            clash_toast: true,
            clash_ignored: Vec::new(),
            queues: BTreeMap::new(),
            resume: Vec::new(),
            resume_text: None,
            context_warn: super::ctx_meter::CONTEXT_WARN_DEFAULT,
            context_warned: Vec::new(),
            motion: None,
            force_web: Vec::new(),
            settings_page: None,
            ccm: BTreeMap::new(),
            onboarding: super::onboarding::OnboardingPrefs::default(),
            custom_theme: None,
            side_right: RightSide::default(),
            shortcuts: None,
            tips_state: None,
            cmd_removed: BTreeMap::new(),
            legacy_seeded: false,
        }
    }
}

impl Prefs {
    pub fn sanitized(mut self) -> Prefs {
        self.term_font = self.term_font.clamp(FONT_MIN, FONT_MAX);
        self.ui_font = self.ui_font.filter(|id| id != core_vm::fonts::SYSTEM_ID && core_vm::fonts::is_id(core_vm::fonts::Kind::Ui, id));
        self.code_font = self.code_font.filter(|id| id != core_vm::fonts::SYSTEM_ID && core_vm::fonts::is_id(core_vm::fonts::Kind::Code, id));
        self.group_weights.retain(|w| w.is_finite() && *w > 0.0);
        self.group_weights.truncate(8);
        self.changes_side = self.changes_side.sanitized();
        self.files_side = self.files_side.sanitized();
        self.log_side = self.log_side.sanitized();
        self.log_split = self.log_split.filter(|f| f.is_finite()).map(|f| f.clamp(0.2, 0.8));
        self.log_refs = self.log_refs.sanitized();
        self.side_right = self.side_right.sanitized();
        self.shortcuts = self.shortcuts.and_then(|s| core_vm::shortcuts::Bindings::load(Some(s.as_str())).stored());
        self.log_refs_view = self.log_refs_view.map(|s| core_vm::git_refs::write_refs_view(core_vm::git_refs::read_refs_view(Some(s.as_str()))));
        self.diff_opts = self.diff_opts.map(|s| core_vm::diff::write_diff_opts(&core_vm::diff::read_diff_opts(Some(s.as_str()), None)));
        self.clash_ignored.retain(|p| !p.is_empty() && p.len() <= 4096);
        let over = self.clash_ignored.len().saturating_sub(super::clash::IGNORE_MAX);
        self.clash_ignored.drain(..over);
        self.explorer_tab = self.explorer_tab.filter(|t| super::explorer_tabs::ExplorerTab::parse(t).is_some());
        self.quick_recent.retain(|f| !f.path.is_empty() && f.path.len() <= 1024 && f.cwd.as_deref().is_some_and(|c| !c.is_empty() && c.len() <= 1024));
        self.quick_recent.truncate(super::quick_open::RECENT_MAX * super::quick_open::RECENT_ROOTS);
        self.pinned.retain(|p| !p.is_empty() && p.len() <= 256);
        self.pinned.dedup();
        let extra = self.pinned.len().saturating_sub(PINNED_MAX);
        self.pinned.drain(..extra);
        self.notes.retain(|k, v| !k.is_empty() && k.len() <= 256 && !v.is_empty() && v.len() <= 4000);
        while self.notes.len() > super::marks::LOCAL_NOTES_MAX {
            let Some(k) = self.notes.keys().next().cloned() else { break };
            self.notes.remove(&k);
        }
        sanitize_all(&mut self.layouts);
        self.last_layout = self.last_layout.map(SavedLayout::sanitized).filter(|l| l.tab_count() > 0);
        self.launch_templates = super::launch_prefs::sanitize_templates(&self.launch_templates);
        self.project_defaults = super::launch_prefs::sanitize_defaults(&self.project_defaults, &self.launch_templates);
        self.project_mru = super::launch_prefs::sanitize_mru(std::mem::take(&mut self.project_mru));
        self.resume = super::resume::sanitize(&self.resume, jiff::Timestamp::now().as_millisecond());
        self.resume_text = self.resume_text.map(|t| super::resume::clean_text(&t)).filter(|t| !t.is_empty());
        self.context_warn = super::ctx_meter::clamp_warn(self.context_warn);
        self.context_warned = super::ctx_meter::keep_warned(std::mem::take(&mut self.context_warned).into_iter().collect());
        self.motion = self.motion.filter(|m| core_vm::motion::Mode::parse(m).is_some());
        self.force_web = super::route_gate::sanitize_force_web(&self.force_web);
        self.settings_page = self.settings_page.filter(|p| crate::vm::settings_reg::PAGES.contains(&p.as_str()));
        super::pref_defs::sanitize_bag(&mut self.ccm);
        self.onboarding = self.onboarding.sanitized();
        self.custom_theme = self.custom_theme.filter(|c| c.len() <= 2048);
        self.project_order.retain(|k| !k.is_empty() && k.len() <= 512);
        self.project_order.truncate(super::project_order::ORDER_MAX);
        if self.start_layout.as_ref().is_some_and(|n| !self.layouts.iter().any(|l| &l.name == n)) {
            self.start_layout = None;
        }
        self
    }

    pub fn launch_agent(&self) -> LaunchAgent {
        self.last_agent.unwrap_or(self.default_agent)
    }

    pub fn model_for(&self, agent: LaunchAgent) -> Option<&str> {
        self.models.get(agent.id()).map(String::as_str)
    }

    pub fn set_model(&mut self, agent: LaunchAgent, model: &str) {
        self.models.insert(agent.id().to_owned(), model.to_owned());
    }
}

fn or_default<'de, D: serde::Deserializer<'de>, T: Default + serde::de::DeserializeOwned>(d: D) -> Result<T, D::Error> {
    let raw = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(raw).unwrap_or_default())
}

pub fn dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("ORRERY_WIN_PREFS_DIR") {
        return Some(PathBuf::from(d));
    }
    dirs::config_dir().map(|d| dir_for(&d, super::core_env::current()))
}

pub fn folder_for(id: super::core_env::Identity) -> &'static str {
    match id {
        super::core_env::Identity::Dev => "orrery-win-dev",
        super::core_env::Identity::Real => "orrery-win",
    }
}

pub fn dir_for(base: &Path, id: super::core_env::Identity) -> PathBuf {
    base.join(folder_for(id))
}

pub fn load_from(dir: &Path) -> Prefs {
    std::fs::read_to_string(dir.join(FILE)).ok().and_then(|t| serde_json::from_str::<Prefs>(&t).ok()).unwrap_or_default().sanitized()
}

pub fn save_to(dir: &Path, prefs: &Prefs) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{FILE}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec_pretty(&prefs.clone().sanitized()).map_err(std::io::Error::other)?)?;
    std::fs::rename(tmp, dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::core_env::Identity;

    #[test]
    fn dev_and_real_use_separate_folders() {
        let base = Path::new("base");
        assert_eq!(dir_for(base, Identity::Dev), base.join("orrery-win-dev"));
        assert_eq!(dir_for(base, Identity::Real), base.join("orrery-win"));
    }

    #[test]
    fn round_trip_and_sanitize() {
        let dir = std::env::temp_dir().join(format!("orrery-win-prefs-{}", std::process::id()));
        assert_eq!(load_from(&dir), Prefs::default());
        let mut p = Prefs {
            term_font: 40,
            changes_side: SidePanel { width: Some(f32::INFINITY), collapsed: true },
            files_side: SidePanel { width: Some(300.0), collapsed: false },
            last_agent: Some(LaunchAgent::Codex),
            group_weights: vec![1.45, f32::NAN, 1.0],
            ..Default::default()
        };
        p.set_model(LaunchAgent::Codex, "gpt-5");
        save_to(&dir, &p).expect("save");
        let back = load_from(&dir);
        assert_eq!(back.term_font, FONT_MAX);
        assert_eq!(back.launch_agent(), LaunchAgent::Codex);
        assert_eq!(back.model_for(LaunchAgent::Codex), Some("gpt-5"));
        assert_eq!(back.model_for(LaunchAgent::Claude), None);
        assert_eq!(back.group_weights.len(), 2);
        assert_eq!(back.changes_side, SidePanel { width: None, collapsed: true });
        assert_eq!(back.files_side.width, Some(300.0));
        p.diff_opts = Some("{\"layout\":\"split\",\"context\":10,\"whitespace\":\"nope\",\"highlight\":\"chars\"}".into());
        save_to(&dir, &p).expect("save");
        let opts = core_vm::diff::read_diff_opts(load_from(&dir).diff_opts.as_deref(), None);
        assert_eq!((opts.layout, opts.context, opts.whitespace, opts.highlight), (core_vm::diff::DiffLayout::Split, 10, core_vm::diff::DiffWhitespace::None, core_vm::diff::DiffHighlight::Chars));
        p.diff_opts = Some("garbage".into());
        save_to(&dir, &p).expect("save");
        assert_eq!(core_vm::diff::read_diff_opts(load_from(&dir).diff_opts.as_deref(), None), core_vm::diff::read_diff_opts(None, None));
        std::fs::write(dir.join(FILE), "{\"term_font\": 15, \"unknown\": 1}").expect("write");
        assert_eq!(load_from(&dir).term_font, 15);
        std::fs::write(dir.join(FILE), "{\"ui_font\": \"inter\", \"code_font\": \"nope\"}").expect("write");
        let fonts = load_from(&dir);
        assert_eq!((fonts.ui_font.as_deref(), fonts.code_font.as_deref()), (Some("inter"), None));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn right_sidebar_round_trips_and_bad_values_fall_back() {
        let dir = std::env::temp_dir().join(format!("orrery-win-prefs-side-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(dir.join(FILE), "{\"term_font\": 15}").expect("write");
        assert_eq!(load_from(&dir).side_right, RightSide::default());
        let p = Prefs { side_right: RightSide { open: true, width: Some(420.0), tab: Some("log".into()) }, ..Default::default() };
        save_to(&dir, &p).expect("save");
        assert_eq!(load_from(&dir).side_right, p.side_right);
        std::fs::write(dir.join(FILE), "{\"term_font\": 15, \"side_right\": {\"open\": true, \"width\": -3, \"tab\": \"\"}}").expect("write");
        assert_eq!(load_from(&dir).side_right, RightSide { open: true, width: None, tab: None });
        std::fs::write(dir.join(FILE), "{\"term_font\": 15, \"side_right\": \"wide\"}").expect("write");
        let bad = load_from(&dir);
        assert_eq!((bad.term_font, bad.side_right), (15, RightSide::default()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn log_fields_round_trip_and_bad_values_keep_the_rest() {
        use core_vm::git_refs::{RefsView, read_favorites, read_refs_view, write_favorites, write_refs_view};
        let dir = std::env::temp_dir().join(format!("orrery-win-prefs-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(dir.join(FILE), "{\"term_font\": 15, \"log_split\": 0.3}").expect("write");
        let mut p = load_from(&dir);
        assert_eq!((p.term_font, p.log_split, p.log_favorites.clone(), p.log_refs), (15, Some(0.3), None, SidePanel::default()));
        p.log_favorites = Some(write_favorites(None, "C:/r/app", &["refs/heads/a".to_owned()], false));
        p.log_refs_view = Some(write_refs_view(RefsView { group: false, tags: true }));
        p.log_refs = SidePanel { width: Some(260.0), collapsed: true };
        save_to(&dir, &p).expect("save");
        let back = load_from(&dir);
        assert!(read_favorites(back.log_favorites.as_deref(), "C:/r/app", &[], false).contains("refs/heads/a"));
        assert_eq!(read_refs_view(back.log_refs_view.as_deref()), RefsView { group: false, tags: true });
        assert_eq!(back.log_refs, SidePanel { width: Some(260.0), collapsed: true });
        std::fs::write(dir.join(FILE), "{\"term_font\": 15, \"log_favorites\": 5, \"log_refs_view\": \"junk\", \"log_refs\": \"wide\"}").expect("write");
        let bad = load_from(&dir);
        assert_eq!((bad.term_font, bad.log_favorites.clone(), bad.log_refs), (15, None, SidePanel::default()));
        assert_eq!(read_refs_view(bad.log_refs_view.as_deref()), RefsView { group: true, tags: true });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
