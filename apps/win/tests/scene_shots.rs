#![cfg(feature = "qa-shot")]

mod scene_support;

use gpui::{AnyView, AppContext, AsyncApp, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window, WindowBounds, WindowOptions, div, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::ui::i18n::set_locale;
use orrery_win::ui::theme::{Theme, ThemeId, set_theme};
use orrery_win::window::main_win::install_globals;
use std::path::PathBuf;
use std::time::Duration;
use ui_base::i18n::Locale;

struct Host {
    view: Option<AnyView>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>();
        div().size_full().bg(t.canvas).text_color(t.ink).children(self.view.clone())
    }
}

#[derive(Clone)]
struct Shot {
    name: String,
    scene: String,
    theme: ThemeId,
    locale: Locale,
    width: u32,
    height: u32,
}

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn out_dir() -> PathBuf {
    std::env::var_os("ORRERY_SCENES_OUT").map(PathBuf::from).unwrap_or_else(|| manifest().join("tests/shots/baseline"))
}

fn matrix() -> Vec<Shot> {
    let cfg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(manifest().join("../e2e-native/scenarios/shots/scenes.json")).expect("scenes.json")).expect("json");
    let heights = cfg["widths"].as_object().expect("widths");
    let picked: Option<Vec<String>> = std::env::var("ORRERY_SCENES_THEMES").ok().map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect());
    let themes: Vec<&str> = match &picked {
        Some(p) => p.iter().map(String::as_str).collect(),
        None => cfg["themes"]["core"].as_array().expect("core").iter().filter_map(|v| v.as_str()).collect(),
    };
    let only: Option<Vec<String>> = std::env::var("ORRERY_SCENES_ONLY").ok().map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect());
    let mut out = Vec::new();
    for sc in cfg["scenes"].as_array().expect("scenes") {
        let id = sc["id"].as_str().unwrap_or_default();
        let wins = sc["platforms"].as_array().is_none_or(|p| p.iter().any(|x| x == "win"));
        if !wins {
            continue;
        }
        let long = sc["longText"].as_bool().unwrap_or(false);
        for theme in &themes {
            for locale in ["vi", "en"].into_iter().filter(|l| *l == "vi" || long) {
                for w in sc["widths"].as_array().expect("widths") {
                    let width = w.as_u64().unwrap_or(1280) as u32;
                    let height = heights.get(&width.to_string()).and_then(|h| h.as_u64()).unwrap_or(800) as u32;
                    let name = format!("{id}--{theme}--{locale}--{width}");
                    if only.as_ref().is_some_and(|o| !o.contains(&name)) {
                        continue;
                    }
                    let (Some(tid), Some(loc)) = (ThemeId::parse(theme), Locale::parse(locale)) else { continue };
                    out.push(Shot { name, scene: id.to_owned(), theme: tid, locale: loc, width, height });
                }
            }
        }
    }
    out
}

async fn settle(win: gpui::WindowHandle<Host>, cx: &mut AsyncApp, n: usize) -> Result<(), String> {
    for _ in 0..n {
        cx.background_executor().timer(Duration::from_millis(150)).await;
        win.update(cx, |_, window, _| window.refresh()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn shoot(win: gpui::WindowHandle<Host>, shot: &Shot, scene: &scene_support::Scene, cx: &mut AsyncApp) -> Result<String, String> {
    let s = shot.clone();
    win.update(cx, |host, window, cx| {
        set_theme(s.theme, cx);
        set_locale(s.locale, cx);
        window.resize(size(px(s.width as f32), px(s.height as f32)));
        host.view = Some((scene.build)(window, cx));
        cx.notify();
    })
    .map_err(|e| e.to_string())?;
    settle(win, cx, 3).await?;
    if let Some(after) = scene.after {
        win.update(cx, |host, window, cx| {
            if let Some(v) = host.view.clone() {
                after(&v, window, cx);
            }
        })
        .map_err(|e| e.to_string())?;
        settle(win, cx, 3).await?;
    }
    cx.background_executor().timer(Duration::from_millis(250)).await;
    let (img, scale) = win.update(cx, |_, window, _| (window.render_to_image(), window.scale_factor())).map_err(|e| e.to_string())?;
    let mut img = img.map_err(|e| e.to_string())?;
    if img.width() != shot.width || img.height() != shot.height {
        img = image::imageops::resize(&img, shot.width, shot.height, image::imageops::FilterType::Lanczos3);
    }
    img.save(out_dir().join(format!("{}.png", shot.name))).map_err(|e| e.to_string())?;
    Ok(format!("{} {}x{} scale {scale}", shot.name, img.width(), img.height()))
}

#[test]
#[ignore]
fn record_scene_shots() {
    std::fs::create_dir_all(out_dir()).expect("out dir");
    let shots = matrix();
    let scenes = scene_support::all();
    gpui_kit::application().with_assets(orrery_win::ui::icons::Assets).with_quit_mode(gpui::QuitMode::Explicit).run(move |cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        let bounds = Bounds::new(point(px(-30000.0), px(-30000.0)), size(px(1280.0), px(800.0)));
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), focus: false, ..Default::default() };
        let opened = cx.open_window(options, |_, cx| cx.new(|_| Host { view: None }));
        cx.spawn(async move |cx: &mut AsyncApp| {
            let Ok(win) = opened.await else {
                eprintln!("shot FAIL window");
                std::process::exit(1);
            };
            let (mut fails, mut skipped) = (0, 0);
            for shot in &shots {
                let Some(scene) = scenes.iter().find(|s| s.id == shot.scene) else {
                    skipped += 1;
                    eprintln!("shot SKIP {} (no harness scene)", shot.name);
                    continue;
                };
                match shoot(win, shot, scene, cx).await {
                    Ok(line) => eprintln!("shot {line}"),
                    Err(e) => {
                        fails += 1;
                        eprintln!("shot FAIL {}: {e}", shot.name);
                    }
                }
            }
            eprintln!("shots done, {fails} failed, {skipped} skipped");
            std::process::exit(i32::from(fails > 0));
        })
        .detach();
    });
}
