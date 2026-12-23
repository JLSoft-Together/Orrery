use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use ui_base::i18n::{Args, Locale};

use super::first_backup::{self, Failure, Outcome};
use crate::ui::i18n::{I18n, locale_from_env};
use crate::vm::core_env::{self, Identity};

pub fn stamp() -> String {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0).to_string()
}

pub fn backup_message(locale: Locale, data_dir: &Path, f: &Failure) -> String {
    let dir = data_dir.to_string_lossy().into_owned();
    let i18n = I18n::new(locale);
    if f.disk_full() {
        return i18n.text("firstRun.diskFull", &Args::new().set("dir", &dir));
    }
    let file = f.file.as_ref().map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
    let reason = if file.is_empty() { f.kind.to_string() } else { format!("{file}: {}", f.kind) };
    i18n.text("firstRun.backupFailed", &Args::new().set("reason", reason).set("dir", &dir))
}

fn os_copy(from: &Path, to: &Path) -> std::io::Result<u64> {
    std::fs::copy(from, to)
}

pub fn backup_or_stop(data_dir: &Path) {
    if core_env::current() != Identity::Real {
        return;
    }
    match first_backup::run(data_dir, &stamp(), &os_copy) {
        Ok(Outcome::Already) => {}
        Ok(Outcome::Done { files, bytes, .. }) => super::log::line(&format!("first start backup: {files} files, {bytes} bytes")),
        Err(f) => super::fatal::fail(&backup_message(locale_from_env(), data_dir, &f)),
    }
}

pub fn legacy_webview_dir(data_dir: &Path, asked: Option<String>) -> std::path::PathBuf {
    asked.filter(|v| !v.trim().is_empty()).map(std::path::PathBuf::from).unwrap_or_else(|| data_dir.join("shell-webview"))
}

#[cfg(feature = "host")]
pub use host::{LEGACY_PLATFORM, import_prefs, import_prefs_on_start, seed_prefs, seed_prefs_on_start};

#[cfg(feature = "host")]
mod host {
    use host_core::facade::HostCore;
    use std::path::Path;

    use host_core::prefs_boot::{Bridge, ImportStep, Platform, Probe, Seed, import_into, seed_values};

    use crate::boot::tauri_compat;
    use crate::vm::core_env::{self, Identity};
    use crate::vm::legacy_seed;
    use crate::vm::prefs::Prefs;

    pub const LEGACY_PLATFORM: Platform = Platform::Windows;

    pub fn import_prefs(core: &HostCore, legacy_running: bool) -> ImportStep {
        let Some(prefs) = core.prefs() else { return ImportStep::Nothing };
        let webview = super::legacy_webview_dir(&core.data_dir, core_env::lookup("CCM_SHELL_WEBVIEW_DIR"));
        let bridge = Bridge { tag: String::new(), version: host_core::channel::version().to_owned() };
        let probe = Probe { data_dir: &core.data_dir, webview_dir: &webview, origin: &core.origin, platform: LEGACY_PLATFORM, arch: std::env::consts::ARCH, bridge: &bridge };
        let step = import_into(&prefs, &probe, legacy_running);
        if step != ImportStep::Already {
            crate::boot::log::line(&format!("prefs import: {step:?}"));
        }
        step
    }

    pub fn import_prefs_on_start(core: &HostCore) {
        if core_env::current() == Identity::Real {
            import_prefs(core, tauri_compat::enabled() && tauri_compat::legacy_running());
        }
    }

    pub fn seed_prefs(prefs: &mut Prefs, data_dir: &Path, origin: &str, legacy_running: bool, os_dark: bool) -> bool {
        if prefs.legacy_seeded {
            return false;
        }
        let webview = super::legacy_webview_dir(data_dir, core_env::lookup("CCM_SHELL_WEBVIEW_DIR"));
        let bridge = Bridge { tag: String::new(), version: host_core::channel::version().to_owned() };
        let probe = Probe { data_dir, webview_dir: &webview, origin, platform: LEGACY_PLATFORM, arch: std::env::consts::ARCH, bridge: &bridge };
        match seed_values(&probe, legacy_running) {
            Seed::Values(values) => {
                legacy_seed::apply(prefs, &values, os_dark);
                crate::boot::log::line(&format!("prefs seed: {} legacy keys", values.len()));
                true
            }
            Seed::Nothing => {
                prefs.legacy_seeded = true;
                true
            }
            Seed::Later => false,
        }
    }

    pub fn seed_prefs_on_start(prefs: &mut Prefs, os_dark: bool) -> bool {
        if core_env::current() != Identity::Real || prefs.legacy_seeded {
            return false;
        }
        let Ok(cfg) = crate::vm::core_source::host_config() else { return false };
        let origin = format!("http://127.0.0.1:{}", cfg.port);
        seed_prefs(prefs, &cfg.data_dir, &origin, tauri_compat::enabled() && tauri_compat::legacy_running(), os_dark)
    }
}
