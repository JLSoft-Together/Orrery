mod capture;
mod ctx;
mod log;
mod manual;
mod palette;
mod run;
mod sc_a;
mod sc_b;
mod sc_c;
mod sc_d;
mod sc_e;
mod sc_f;
mod sc_g;
mod sc_profile;
mod sc_tab;
mod ui;
mod stall_deadline;
mod web;
mod win32;

use std::cell::RefCell;
use std::path::PathBuf;

use gpui::{AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};
use s5core::csv::CsvTable;

use ctx::{Args, Ctx};
use ui::{Harness, Shared};

fn parse_args() -> Args {
    let mut a = Args { only: Vec::new(), out: PathBuf::from("out/run"), hide_seconds: 300, profile_src: None, app_url: None, manual: None };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        match k.as_str() {
            "--only" => {
                a.only = it.next().unwrap_or_default().split(',').filter_map(|s| s.trim().parse().ok()).collect();
            }
            "--out" => a.out = PathBuf::from(it.next().unwrap_or_default()),
            "--hide-seconds" => a.hide_seconds = it.next().and_then(|s| s.parse().ok()).unwrap_or(300),
            "--profile-src" => a.profile_src = it.next().map(PathBuf::from),
            "--app-url" => a.app_url = it.next(),
            "--manual" => a.manual = it.next(),
            _ => {}
        }
    }
    a
}

fn main() {
    let args = parse_args();
    unsafe {
        windows::Win32::Media::timeBeginPeriod(1);
    }
    let _ = std::fs::create_dir_all(&args.out);
    let profile = s5core::profile::absolute(&args.out.join("wv-profile"));
    let app_url = args.app_url.clone();
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        ui::bind_keys(cx);
        let sh = Shared::new(web::new_context(Some(profile)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(80.0), px(40.0)), size(px(1200.0), px(800.0))))),
            titlebar: Some(TitlebarOptions { title: Some("s5-win".into()), appears_transparent: false, ..Default::default() }),
            inactive_frame_interval: None,
            ..Default::default()
        };
        let sh2 = sh.clone();
        let opened = gpui_kit::open_window(options, cx, move |window, cx| {
            let hwnd = web::raw_hwnd(&*window);
            sh2.hwnd.set(hwnd);
            let vs = window.viewport_size();
            let (w, h) = (f32::from(vs.width) as f64, f32::from(vs.height) as f64);
            let scale = window.scale_factor() as f64;
            sh2.last_scale.set(scale);
            sh2.last_logical.set((w, h));
            let p = sh2.placement(w, h, scale);
            let mut o = web::Opts::local("dyn.html");
            if let Some(u) = &app_url {
                o.url = u.clone();
            }
            o.accel = true;
            let built = web::build(&*window, &mut sh2.ctx.borrow_mut(), 0, o, p.web);
            match built {
                Ok(s) => sh2.slots.borrow_mut().push(s),
                Err(e) => eprintln!("webview build failed: {e}"),
            }
            cx.new(|cx| Harness::new(sh2.clone(), window, cx))
        });
        let args2 = parse_args();
        cx.spawn(async move |acx| {
            let Ok((handle, view)) = opened.await else {
                eprintln!("open_window failed");
                acx.update(|app| app.quit());
                return;
            };
            let ctx = Ctx {
                acx: acx.clone(),
                sh,
                handle,
                args: args2,
                rows: RefCell::new(CsvTable::new(&["scenario", "metric", "value", "unit", "note"])),
                verdicts: RefCell::new(CsvTable::new(&["scenario", "verdict", "note"])),
                pid: std::process::id(),
                view,
                refused: std::cell::Cell::new(0),
            };
            stall_deadline::keep_awake();
            stall_deadline::spawn(ctx.sh.hwnd.get(), 180);
            ctx.sleep(1500).await;
            run::run_all(&ctx).await;
            ctx.text_row("env", "input bi tu choi (foreground khong phai cua so spike)", &ctx.refused.get().to_string(), "");
            let _ = std::fs::write(ctx.args.out.join("s5-win.csv"), ctx.rows.borrow().render());
            let _ = std::fs::write(ctx.args.out.join("s5-win-verdict.csv"), ctx.verdicts.borrow().render());
            acx.update(|app| app.quit());
        })
        .detach();
    });
}
