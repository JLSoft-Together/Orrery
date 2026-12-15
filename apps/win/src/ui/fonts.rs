use gpui::{App, Font, FontFallbacks, font};
use std::borrow::Cow;

pub const MONO: &str = "Cascadia Mono";
pub const TERM_SIZE: f32 = 12.5;

const FILES: [&[u8]; 3] = [
    include_bytes!("../../assets/fonts/CascadiaMono-Terminal.ttf"),
    include_bytes!("../../assets/fonts/NotoSansSymbols-Terminal.ttf"),
    include_bytes!("../../assets/fonts/NotoSansSymbols2-Terminal.ttf"),
];

pub fn term_size(cx: &App) -> f32 {
    crate::vm::prefs_store::try_get(cx).map_or(TERM_SIZE, |p| f32::from(p.term_font))
}

pub fn ui_family() -> &'static str {
    if cfg!(target_os = "windows") { "Segoe UI Variable Text" } else { ".SystemUIFont" }
}

pub fn ui() -> Font {
    let mut f = font(ui_family());
    let fallbacks: &[&str] = if cfg!(target_os = "windows") { &["Segoe UI", "Segoe UI Symbol", "Segoe UI Emoji"] } else { &[".SystemUIFont"] };
    f.fallbacks = Some(FontFallbacks::from_fonts(fallbacks.iter().map(|s| (*s).to_owned()).collect()));
    f
}

fn mono_fallbacks() -> Vec<String> {
    let os: &[&str] = if cfg!(target_os = "windows") { &["Cascadia Mono", "Consolas"] } else { &["SF Mono", "Menlo"] };
    let mut v: Vec<String> = os.iter().map(|s| (*s).to_owned()).collect();
    v.push("Noto Sans Symbols".into());
    v.push("Noto Sans Symbols 2".into());
    v
}

pub fn mono() -> Font {
    let mut f = font(MONO);
    f.fallbacks = Some(FontFallbacks::from_fonts(mono_fallbacks()));
    f
}

pub fn register(cx: &mut App) {
    let fonts = FILES.iter().map(|b| Cow::Borrowed(*b)).collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("orrery-win: bundled fonts not loaded: {e}");
    }
}
