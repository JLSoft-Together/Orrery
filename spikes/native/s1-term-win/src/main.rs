mod bench_advance;
mod core;
mod ctx;
mod emit;
mod ime;
mod ime_gen;
mod ime_rec;
mod ime_replay;
mod ime_view;
mod keys;
mod link;
mod metrics;
mod pane;
mod paint;
mod palette;
mod rowbuild;
mod scen1;
mod scen2;
mod scen3;
mod select;
mod util;
mod view;
mod win;

use ctx::Ctx;
use gpui_kit::AppContext;
use gpui_kit::{Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Notify;

fn opt(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn all(args: &[String], name: &str) -> Vec<String> {
    args.windows(2).filter(|w| w[0] == name).map(|w| w[1].clone()).collect()
}

fn num(args: &[String], name: &str, default: u64) -> u64 {
    opt(args, name).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn run_scenario(ctx: &Ctx, name: &str, args: &[String]) {
    match name {
        "1a" => scen1::s1(ctx, "ps"),
        "1b" => scen1::s1(ctx, "bash"),
        "2" => scen2::s2(ctx),
        "3a" => scen2::s3(ctx, "ps"),
        "3b" => scen2::s3(ctx, "cmd"),
        "4" => scen3::s4(ctx),
        "5" => {
            scen3::s5_model(ctx);
            if ctx.window {
                ctx.panes[0].input(b"Write-Output 'alpha beta gamma'\r");
                std::thread::sleep(std::time::Duration::from_secs(1));
                scen3::s5_ui(ctx);
            }
        }
        "6" => scen2::s6(ctx),
        "7" => scen1::s7(ctx, ctx.panes.len().max(1), num(args, "--secs", 15)),
        "7h" => bench_advance::model_ram(&ctx.csv, 6),
        _ => eprintln!("unknown scenario {name}"),
    }
}

fn kinds_for(scenario: &str, args: &[String]) -> Vec<String> {
    let explicit = all(args, "--pane");
    if !explicit.is_empty() {
        return explicit;
    }
    match scenario {
        "1b" => vec!["bash".into()],
        "3b" => vec!["cmd".into()],
        "6" => vec!["tui:18".into()],
        "7" => {
            let n = num(args, "--panes", 6) as usize;
            let secs = num(args, "--secs", 15) + 10;
            (0..n).map(|_| format!("rate:1000000:{secs}")).collect()
        }
        _ => vec!["ps".into()],
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(v) = opt(&args, "--emit-rate") {
        return emit::rate(v.parse().unwrap_or(1_000_000), num(&args, "--secs", 20));
    }
    if args.iter().any(|a| a == "--emit-tui") {
        return emit::tui(num(&args, "--secs", 20));
    }
    if args.iter().any(|a| a == "--emit-mouse") {
        return emit::mouse(num(&args, "--secs", 60));
    }
    if let Some(p) = opt(&args, "--gen-file") {
        return emit::gen_file(&p, num(&args, "--mb", 100)).expect("gen-file");
    }
    if let Some(i) = args.iter().position(|a| a == "--gen-win-fixtures") {
        let (src, out) = (args.get(i + 1).cloned().unwrap_or_default(), args.get(i + 2).cloned().unwrap_or_default());
        ime_gen::generate(std::path::Path::new(&src), std::path::Path::new(&out)).iter().for_each(|l| println!("{l}"));
        return;
    }
    std::panic::set_hook(Box::new(|info| {
        scen2::PANICKED.store(true, std::sync::atomic::Ordering::Relaxed);
        eprintln!("PANIC: {info}");
    }));
    let bench = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("bench");
    let _ = std::fs::create_dir_all(bench.join("data"));
    let csv = Arc::new(metrics::Csv::new(&PathBuf::from(opt(&args, "--csv").unwrap_or_else(|| bench.join("s1-2026-12-10.csv").to_string_lossy().into_owned()))));
    let scenario = opt(&args, "--scenario");
    if scenario.as_deref() == Some("8") {
        return bench_advance::run(&csv);
    }
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("tokio");
    let exe = std::env::current_exe().expect("exe");
    let core_exe = opt(&args, "--core").map(PathBuf::from).unwrap_or_else(core::Core::default_exe);
    let core = Arc::new(core::Core::start(&core_exe, &bench.join("data/core.log")).unwrap_or_else(|e| panic!("start core {}: {e}", core_exe.display())));
    eprintln!("s1: core pid {} port {} ({})", core.pid, core.port, core_exe.display());
    let wake = Arc::new(Notify::new());
    let metrics = Arc::new(metrics::Metrics::default());
    let name = scenario.clone().unwrap_or_default();
    let headless = args.iter().any(|a| a == "--no-window") || matches!(name.as_str(), "4" | "7h");
    let mut ctx = Ctx { rt: rt.handle().clone(), core, metrics: metrics.clone(), csv, wake: wake.clone(), panes: Vec::new(), window: !headless, refresh_hz: win::refresh_hz(), exe, bench };
    if headless {
        run_scenario(&ctx, &name, &args);
        return;
    }
    if let Some(p) = opt(&args, "--ime-record") {
        ime_rec::enable(std::path::Path::new(&p));
    }
    let replay = opt(&args, "--ime-replay").map(|p| (ime_replay::load_all(std::path::Path::new(&p)), ctx.csv.clone(), ime_replay::Opts { pace_ms: num(&args, "--ime-pace-ms", 0), pre: opt(&args, "--ime-pre") }));
    let kinds = if replay.is_some() && all(&args, "--pane").is_empty() { vec!["cmd".to_owned()] } else { kinds_for(&name, &args) };
    let (cols, rows) = (120u16, 30u16);
    ctx.panes = kinds.iter().enumerate().map(|(i, k)| ctx.new_pane(i, k, cols, rows)).collect();
    let panes = ctx.panes.clone();
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions { title: Some("Orrery S1 term".into()), ..Default::default() }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1200.0), px(760.0)), cx))),
            ..Default::default()
        };
        let (m2, w2) = (metrics.clone(), wake.clone());
        gpui_kit::open_window(options, cx, move |window, cx| cx.new(|cx| view::TermView::new(panes, m2, w2, replay, window, cx))).detach();
        if !name.is_empty() {
            let args = args.clone();
            std::thread::spawn(move || {
                let _keep = &rt;
                run_scenario(&ctx, &name, &args);
                std::process::exit(0);
            });
        } else {
            std::thread::spawn(move || {
                let _keep = (&rt, &ctx);
                loop {
                    std::thread::park();
                }
            });
        }
    });
}
