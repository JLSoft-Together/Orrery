#![cfg(feature = "host")]

use std::collections::BTreeMap;
use std::path::PathBuf;

use host_core::facade;
use host_core::prefs_boot::ImportStep;
use orrery_win::boot::first_run;
use orrery_win::ui::theme::ThemeId;
use orrery_win::vm::core_source::host_config_with;
use orrery_win::vm::legacy_seed;
use orrery_win::vm::onboarding::{Intro, decide};
use orrery_win::vm::prefs::{self, Prefs};
use orrery_win::vm::prefs_store::PrefsStore;
use ui_base::i18n::Locale;

const ORIGIN: &str = "http://127.0.0.1:4317";

const UPGRADE: &str = r#"{"local":{"ccm.locale":"vi","ccm.tourDone":"1","ccm.tourWorkspaceDone":"1","ccm.theme":"islands-dark","ccm.themeBase":"islands-light","ccm.themeFollow":"1","ccm.nextTheme":"random","ccm.themeMigration":"4.1-v108","ccm.whatsNew.seen":"4.1.1"}}"#;

struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Tmp {
        let dir = std::env::temp_dir().join(format!("orrery-seed-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ccm")).expect("tmp");
        Tmp(dir)
    }

    fn data(&self) -> PathBuf {
        self.0.join("ccm")
    }

    fn native(&self) -> PathBuf {
        self.0.join("orrery-win")
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn upgrade_values() -> BTreeMap<String, String> {
    let v: serde_json::Value = serde_json::from_str(UPGRADE).expect("json");
    v["local"].as_object().expect("map").iter().map(|(k, v)| (k.clone(), v.as_str().expect("text").to_owned())).collect()
}

fn import_now(t: &Tmp) -> ImportStep {
    let data = t.data().to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    let core = facade::prepare(host_config_with(&get).expect("config")).expect("prepare");
    let step = first_run::import_prefs(&core, false);
    facade::shutdown(&core);
    step
}

fn assert_upgraded(p: &Prefs, theme: &str) {
    assert_eq!(p.locale.as_deref().and_then(Locale::parse), Some(Locale::Vi));
    assert_eq!(p.theme.as_deref(), Some(theme));
    assert!(p.onboarding.tour_done);
    assert!(p.legacy_seeded);
    assert_ne!(decide(&p.onboarding, "5.0.0"), Intro::Tour);
}

#[test]
fn the_imported_locale_theme_and_tour_reach_the_native_prefs() {
    let mut p = Prefs::default();
    legacy_seed::apply(&mut p, &upgrade_values(), true);
    assert_upgraded(&p, "islands-dark");
    assert_eq!(p.onboarding.whats_new_seen.as_deref(), Some("4.1.1"));
    assert_eq!(decide(&p.onboarding, "5.0.0"), Intro::WhatsNew);
    let mut light = Prefs::default();
    legacy_seed::apply(&mut light, &upgrade_values(), false);
    assert_eq!(light.theme.as_deref(), Some("islands-light"));
}

#[test]
fn follow_off_keeps_the_stored_theme_and_unknown_values_are_ignored() {
    let mut values = upgrade_values();
    values.insert("ccm.themeFollow".into(), "0".into());
    assert_eq!(legacy_seed::legacy_theme(&values, false), ThemeId::parse("islands-dark"));
    values.insert("ccm.theme".into(), "no-such-theme".into());
    values.insert("ccm.locale".into(), "fr".into());
    let mut p = Prefs::default();
    legacy_seed::apply(&mut p, &values, false);
    assert_eq!((p.theme.as_deref(), p.locale.as_deref()), (None, None));
    values.insert("ccm.themeFollow".into(), "1".into());
    assert_eq!(legacy_seed::legacy_theme(&values, true), ThemeId::parse("islands-dark"));
}

#[test]
fn choices_made_in_the_native_app_are_kept() {
    let mut p = Prefs { locale: Some("en".into()), theme: Some("galaxy".into()), ..Default::default() };
    legacy_seed::apply(&mut p, &upgrade_values(), true);
    assert_eq!((p.locale.as_deref(), p.theme.as_deref()), (Some("en"), Some("galaxy")));
    assert!(p.onboarding.tour_done);
}

#[test]
fn a_fresh_install_still_gets_the_tour() {
    let t = Tmp::new("fresh");
    let mut p = Prefs::default();
    assert!(first_run::seed_prefs(&mut p, &t.data(), ORIGIN, false, true));
    assert!(p.legacy_seeded);
    assert_eq!((p.theme.as_deref(), p.locale.as_deref()), (None, None));
    assert_eq!(decide(&p.onboarding, "5.0.0"), Intro::Tour);
    assert!(!first_run::seed_prefs(&mut p, &t.data(), ORIGIN, false, true));
}

#[test]
fn the_first_start_seeds_before_the_core_imports_and_waits_while_tauri_runs() {
    let t = Tmp::new("first");
    std::fs::write(t.data().join("webstorage-export.json"), UPGRADE).expect("export");
    let mut p = Prefs::default();
    assert!(!first_run::seed_prefs(&mut p, &t.data(), ORIGIN, true, true));
    assert!(!p.legacy_seeded);
    assert!(first_run::seed_prefs(&mut p, &t.data(), ORIGIN, false, true));
    assert_upgraded(&p, "islands-dark");
    assert!(!t.data().join("prefs.json").exists());
}

#[test]
fn an_install_that_already_imported_is_healed_on_the_next_start_and_saved() {
    let t = Tmp::new("healed");
    std::fs::write(t.data().join("webstorage-export.json"), UPGRADE).expect("export");
    assert!(matches!(import_now(&t), ImportStep::Done { .. }));
    std::fs::remove_file(t.data().join("webstorage-export.json")).expect("rm");
    prefs::save_to(&t.native(), &Prefs { term_font: 15, ..Default::default() }).expect("save");
    let mut store = PrefsStore::load(Some(t.native()));
    assert!(store.seed_with(|p| first_run::seed_prefs(p, &t.data(), ORIGIN, true, true)));
    let back = prefs::load_from(&t.native());
    assert_upgraded(&back, "islands-dark");
    assert_eq!(back.term_font, 15);
    let mut again = PrefsStore::load(Some(t.native()));
    assert!(!again.seed_with(|p| first_run::seed_prefs(p, &t.data(), ORIGIN, false, true)));
}
