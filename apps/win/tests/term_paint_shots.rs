#![cfg(feature = "qa-shot")]

mod term_support;

use gpui::{AppContext, AsyncApp, Bounds, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, WindowBounds, WindowOptions, div, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::term::{TermSession, TerminalView};
use orrery_win::ui::theme::{ThemeId, set_theme};
use orrery_win::window::main_win::install_globals;
use std::path::PathBuf;
use std::time::Duration;

struct Host {
    term: Option<Entity<TerminalView>>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().children(self.term.clone())
    }
}

fn out_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/term")
}

async fn shoot(win: gpui::WindowHandle<Host>, name: &str, theme: ThemeId, cx: &mut AsyncApp) -> Result<String, String> {
    let model = term_support::replay(name);
    let (cols, rows) = (model.cols(), model.rows());
    win.update(cx, |host, window, cx| {
        set_theme(theme, cx);
        host.term = Some(cx.new(|cx| TerminalView::with_model(TermSession::from_model(model), true, cx)));
        window.resize(size(px(f32::from(cols) * 8.2 + 80.0), px(f32::from(rows) * 17.0 + 60.0)));
        cx.notify();
    })
    .map_err(|e| e.to_string())?;
    for _ in 0..3 {
        cx.background_executor().timer(Duration::from_millis(150)).await;
        win.update(cx, |_, window, _| window.refresh()).map_err(|e| e.to_string())?;
    }
    cx.background_executor().timer(Duration::from_millis(200)).await;
    let (img, grid, scale) = win
        .update(cx, |host, window, cx| {
            let grid = host.term.as_ref().and_then(|t| t.read(cx).grid_bounds());
            (window.render_to_image(), grid, window.scale_factor())
        })
        .map_err(|e| e.to_string())?;
    let img = img.map_err(|e| e.to_string())?;
    let grid = grid.ok_or("no grid")?;
    let pad = 8.0;
    let x = ((f32::from(grid.origin.x) - pad) * scale).max(0.0) as u32;
    let y = ((f32::from(grid.origin.y) - pad) * scale).max(0.0) as u32;
    let w = (((f32::from(grid.size.width) + pad * 2.0) * scale) as u32).min(img.width().saturating_sub(x));
    let h = (((f32::from(grid.size.height) + pad * 2.0) * scale) as u32).min(img.height().saturating_sub(y));
    let crop = image::imageops::crop_imm(&img, x, y, w, h).to_image();
    let file = format!("{name}--{}.png", theme.as_str());
    crop.save(out_dir().join(&file)).map_err(|e| e.to_string())?;
    Ok(format!("{file} {w}x{h} grid {cols}x{rows} full={}", f32::from(grid.size.width) * scale <= img.width() as f32 && f32::from(grid.size.height) * scale <= img.height() as f32))
}

#[test]
#[ignore]
fn record_term_goldens() {
    std::fs::create_dir_all(out_dir()).expect("out dir");
    let only = std::env::var("TERM_SHOT").ok();
    gpui_kit::application().with_quit_mode(gpui::QuitMode::Explicit).run(move |cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, true, cx);
        let bounds = Bounds::new(point(px(40.0), px(40.0)), size(px(900.0), px(700.0)));
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), focus: false, ..Default::default() };
        let opened = cx.open_window(options, |_, cx| cx.new(|_| Host { term: None }));
        cx.spawn(async move |cx: &mut AsyncApp| {
            let Ok(win) = opened.await else {
                eprintln!("shot FAIL window");
                std::process::exit(1);
            };
            let names: Vec<String> = term_support::names().into_iter().filter(|n| only.as_deref().is_none_or(|o| n.contains(o))).collect();
            let mut fails = 0;
            for theme in [ThemeId::OrreryDark, ThemeId::OrreryLight] {
                for name in &names {
                    match shoot(win, name, theme, cx).await {
                        Ok(line) => eprintln!("shot {line}"),
                        Err(e) => {
                            fails += 1;
                            eprintln!("shot FAIL {name} {}: {e}", theme.as_str());
                        }
                    }
                }
            }
            eprintln!("shots done, {fails} failed");
            std::process::exit(i32::from(fails > 0));
        })
        .detach();
    });
}
