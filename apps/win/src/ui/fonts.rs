use core_vm::fonts::{self as catalog, Kind, Source};
use gpui::{App, Font, FontFallbacks, font};
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

#[path = "fonts_data.rs"]
mod data;

pub const UI: &str = "Geist";
const UI_ID: &str = "geist";
pub const MONO: &str = "Cascadia Mono";
pub const TERM_SIZE: f32 = 14.0;

const FILES: [&[u8]; 3] = [
    include_bytes!("../../assets/fonts/CascadiaMono-Terminal.ttf"),
    include_bytes!("../../assets/fonts/NotoSansSymbols-Terminal.ttf"),
    include_bytes!("../../assets/fonts/NotoSansSymbols2-Terminal.ttf"),
];

const FAMILIES: [&str; 3] = [MONO, "Noto Sans Symbols", "Noto Sans Symbols 2"];

#[derive(Default)]
struct State {
    loaded: HashSet<String>,
    installed: HashSet<String>,
    ui: Option<String>,
    code: Option<String>,
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State::default()))
}

pub fn platform() -> &'static str {
    if cfg!(target_os = "windows") { "win32" } else { "darwin" }
}

pub fn term_size(cx: &App) -> f32 {
    crate::vm::prefs_store::try_get(cx).map_or(TERM_SIZE, |p| f32::from(p.term_font))
}

pub fn ui_family() -> &'static str {
    UI
}

pub fn installed(family: &str) -> bool {
    state().lock().is_ok_and(|s| s.installed.contains(family))
}

fn record_installed(names: impl IntoIterator<Item = String>) {
    if let Ok(mut s) = state().lock() {
        s.installed = names.into_iter().collect();
    }
}

fn refresh_installed(cx: &App) {
    record_installed(cx.text_system().all_font_names());
}

fn with_chain(family: &str, chain: Vec<String>) -> Font {
    let mut f = font(family.to_owned());
    f.fallbacks = Some(FontFallbacks::from_fonts(chain));
    f
}

fn system_ui() -> Font {
    let fallbacks: &[&str] = if cfg!(target_os = "windows") { &["Segoe UI", "Segoe UI Symbol", "Segoe UI Emoji"] } else { &[".SystemUIFont"] };
    with_chain(ui_family(), fallbacks.iter().map(|s| (*s).to_owned()).collect())
}

fn mono_fallbacks() -> Vec<String> {
    let os: &[&str] = if cfg!(target_os = "windows") { &["Cascadia Mono", "Consolas"] } else { &["SF Mono", "Menlo"] };
    let mut v: Vec<String> = os.iter().map(|s| (*s).to_owned()).collect();
    v.push("Noto Sans Symbols".into());
    v.push("Noto Sans Symbols 2".into());
    v
}

fn picked(kind: Kind) -> Option<catalog::Resolved> {
    let id = {
        let s = state().lock().ok()?;
        match kind {
            Kind::Ui => s.ui.clone(),
            Kind::Code => s.code.clone(),
        }
    }?;
    let r = catalog::resolve(kind, &id, platform(), &|f| installed(f));
    (r.id != catalog::SYSTEM_ID).then_some(r)
}

pub fn ui() -> Font {
    match picked(Kind::Ui) {
        Some(r) => with_chain(r.family.as_deref().unwrap_or(ui_family()), system_chain(r.fallbacks)),
        None => system_ui(),
    }
}

fn system_chain(mut base: Vec<String>) -> Vec<String> {
    base.push("Segoe UI Symbol".into());
    base.push("Segoe UI Emoji".into());
    base
}

pub fn mono() -> Font {
    match picked(Kind::Code) {
        Some(r) => {
            let mut chain = r.fallbacks;
            chain.extend(mono_fallbacks());
            with_chain(r.family.as_deref().unwrap_or(MONO), chain)
        }
        None => with_chain(MONO, mono_fallbacks()),
    }
}

pub fn ensure_family(cx: &mut App, id: &str) -> bool {
    let Some(e) = catalog::bundled().into_iter().find(|e| e.id == id) else { return false };
    let fresh = state().lock().map(|mut s| s.loaded.insert(e.id.clone())).unwrap_or(false);
    if fresh {
        let files: Vec<Cow<'static, [u8]>> = data::bundled_files(&e.id).iter().map(|b| Cow::Borrowed(*b)).collect();
        if let Err(err) = cx.text_system().add_fonts(files) {
            eprintln!("orrery-win: font {} not loaded: {err}", e.id);
            if let Ok(mut s) = state().lock() {
                s.loaded.remove(&e.id);
            }
            return false;
        }
        refresh_installed(cx);
    }
    true
}

pub fn select(cx: &mut App, kind: Kind, id: &str) -> bool {
    if !catalog::is_id(kind, id) {
        return false;
    }
    let e = catalog::entry(kind, id);
    if e.source == Source::Bundled && !ensure_family(cx, id) {
        return false;
    }
    pick(kind, id);
    true
}

fn pick(kind: Kind, id: &str) {
    if let Ok(mut s) = state().lock() {
        let slot = if kind == Kind::Ui { &mut s.ui } else { &mut s.code };
        *slot = (id != catalog::SYSTEM_ID).then(|| id.to_owned());
    }
}

pub fn apply_prefs(cx: &mut App) {
    let (ui, code) = crate::vm::prefs_store::try_get(cx).map_or((None, None), |p| (p.ui_font.clone(), p.code_font.clone()));
    for (kind, id) in [(Kind::Ui, ui), (Kind::Code, code)] {
        if let Some(id) = id {
            select(cx, kind, &id);
        }
    }
}

fn needed(families: &[&str; 3], have: &[String]) -> Vec<&'static [u8]> {
    families.iter().zip(FILES).filter(|(f, _)| !cfg!(windows) || !have.iter().any(|n| n == *f)).map(|(_, b)| b).collect()
}

pub fn register(cx: &mut App) {
    let have = cx.text_system().all_font_names();
    let fonts = needed(&FAMILIES, &have).into_iter().chain(data::bundled_files(UI_ID).iter().copied()).map(Cow::Borrowed).collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("orrery-win: bundled fonts not loaded: {e}");
    }
    refresh_installed(cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_table_covers_every_manifest_file() {
        for e in catalog::bundled() {
            let bytes = data::bundled_files(&e.id);
            assert_eq!(bytes.len(), e.files.len(), "{}", e.id);
            assert!(bytes.iter().all(|b| b.len() > 1000 && (b.starts_with(&[0, 1, 0, 0]) || b.starts_with(b"true"))), "{}", e.id);
        }
        assert_eq!(data::bundled_files(UI_ID).len(), 1);
        assert!(data::bundled_files("nope").is_empty());
    }

    #[test]
    fn a_family_windows_already_has_is_not_loaded_twice() {
        assert_eq!(needed(&FAMILIES, &[]).len(), 3);
        assert_eq!(needed(&FAMILIES, &[MONO.to_owned()]).len(), if cfg!(windows) { 2 } else { 3 });
    }

    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn default_selection_is_system() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        pick(Kind::Ui, "system");
        pick(Kind::Code, "system");
        assert_eq!(mono().family.as_ref(), MONO);
        assert_eq!(ui().family.as_ref(), "Geist");
        assert_eq!(ui_family(), UI);
    }

    #[test]
    fn picked_bundled_family_replaces_system_default() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        for e in catalog::bundled() {
            pick(e.kind, &e.id);
            let f = if e.kind == Kind::Ui { ui() } else { mono() };
            assert_eq!(f.family.as_ref(), e.family, "{}", e.id);
            let chain = f.fallbacks.as_ref().map(|c| c.fallback_list().to_vec()).unwrap_or_default();
            assert!(!chain.is_empty(), "{}", e.id);
        }
        pick(Kind::Ui, "system");
        pick(Kind::Code, "system");
    }

    #[test]
    fn missing_system_pick_falls_back() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        record_installed([]);
        pick(Kind::Code, "consolas");
        assert_eq!(mono().family.as_ref(), if cfg!(target_os = "windows") { "Cascadia Mono" } else { MONO });
        pick(Kind::Code, "system");
    }

    #[test]
    fn installed_follows_recorded_names() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        record_installed(["Inter".to_owned()]);
        assert!(installed("Inter") && !installed("Roboto"));
        record_installed([]);
    }

    #[gpui::test]
    fn every_bundled_family_is_accepted_by_the_text_system(cx: &mut gpui::TestAppContext) {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        cx.update(|cx| {
            register(cx);
            for e in catalog::bundled() {
                assert!(ensure_family(cx, &e.id), "{}", e.id);
                assert!(ensure_family(cx, &e.id), "{} second call", e.id);
            }
            assert!(!ensure_family(cx, "nope"));
            assert!(select(cx, Kind::Ui, "inter") && !select(cx, Kind::Ui, "nope"));
            pick(Kind::Ui, "system");
        });
    }
}
