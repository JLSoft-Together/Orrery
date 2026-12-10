use std::path::PathBuf;
use std::time::Instant;

use ::gpui::AsyncApp;
use gpui_kit::{component::label::Label, *};
use s4_tray_win::link;
use s4_tray_win::log::{self, line};
use s4_tray_win::scenario::{self, Events};
use s4_tray_win::scenario_toast as st;
use s4_tray_win::win::{aumid, badge, handles, ipc, probe, toast};

const TITLE: &str = "Orrery S4 spike";

struct Args {
    mode: String,
    link: Option<String>,
    out: PathBuf,
    hold_s: u64,
}

fn parse_args() -> Args {
    let mut mode = "serve".to_owned();
    let mut link = None;
    let mut hold_s = 20;
    let mut out = std::env::var("S4_OUT").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("out"));
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => out = it.next().map(PathBuf::from).unwrap_or(out),
            "--hold" => hold_s = it.next().and_then(|v| v.parse().ok()).unwrap_or(hold_s),
            _ if link::is_link(&a) => link = Some(a),
            _ => mode = a,
        }
    }
    Args { mode, link, out, hold_s }
}

struct Empty;

impl Render for Empty {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Label::new("Orrery S4 spike"))
    }
}

pub fn main() {
    let args = parse_args();
    log::init(args.out.clone());
    if let Some(url) = &args.link {
        line("LINK_ARG", url);
        if ipc::forward(url) {
            line("LINK_FORWARDED", "to running instance, exiting");
            return;
        }
    }
    if args.mode == "cleanup" {
        line("CLEANUP", &format!("aumid={} protocol={} toasts={:?}", aumid::unregister(), aumid::unregister_protocol(), toast::clear(aumid::AUMID).map_err(|e| e.to_string())));
        return;
    }
    let listener = ipc::claim();
    line("START", &format!("mode={} primary={} link={:?}", args.mode, listener.is_some(), args.link));
    if let Err(e) = aumid::init_process() {
        line("AUMID_PROCESS_ERR", &e.to_string());
    }
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    if args.mode != "s5" {
        line("AUMID_REGISTER", &format!("{:?}", aumid::register()));
    }
    line("PROTOCOL_REGISTER", &format!("{:?}", aumid::register_protocol(&exe)));
    let (link_tx, link_rx) = async_channel::unbounded::<String>();
    if let Some(l) = listener {
        ipc::serve(l, link_tx);
    }

    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions { title: Some(TITLE.into()), appears_transparent: false, ..Default::default() }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Empty)).detach();
        let ready_at = Instant::now();
        line("UI_READY", "window requested inside Application::run");
        cx.spawn(async move |cx| {
            run_mode(cx, args, link_rx, ready_at).await;
            let _ = cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

async fn hold(cx: &mut AsyncApp, rx: &async_channel::Receiver<String>, act: &st::Activation, expect: Option<&str>, hold_ms: u64, ready_at: Instant) {
    let t0 = Instant::now();
    while t0.elapsed().as_millis() < hold_ms as u128 {
        while let Ok(url) = rx.try_recv() {
            line("LINK_RX", &format!("{url} parsed={:?} ms_after_ui_ready={}", link::parse(&url), ready_at.elapsed().as_millis()));
        }
        st::drain_activations(cx, act, expect, 0).await;
        scenario::sleep(cx, 25).await;
    }
}

async fn run_mode(cx: &mut AsyncApp, args: Args, link_rx: async_channel::Receiver<String>, ready_at: Instant) {
    let ev: Events = scenario::install_handlers();
    let act = st::activation();
    let hold_ms = args.hold_s * 1000;
    scenario::sleep(cx, 300).await;
    let tray = scenario::create_tray(&args.mode);
    handles::record(&args.mode, "after-tray-create");
    if let Some(url) = &args.link {
        line("LINK_COLD_HANDLED", &format!("{url} parsed={:?} ms_after_ui_ready={}", link::parse(url), ready_at.elapsed().as_millis()));
    }
    let Some(tray) = tray else { return };
    match args.mode.as_str() {
        "s1" => scenario::s1(cx, &ev, &tray).await,
        "s2" => scenario::s2(cx, &tray).await,
        "s3" => {
            st::s3_limit(cx).await;
            st::s3(&act);
            hold(cx, &link_rx, &act, None, hold_ms, ready_at).await;
        }
        "s4" => st::s4_cold(cx).await,
        "s5" => st::s5(cx).await,
        "s6" => s6(cx).await,
        "s9" => {
            st::s9(&act);
            hold(cx, &link_rx, &act, Some("ok"), hold_ms, ready_at).await;
        }
        "s8" => heartbeat(cx, &ev, hold_ms).await,
        _ => hold(cx, &link_rx, &act, None, hold_ms, ready_at).await,
    }
    let end = handles::record(&args.mode, "end");
    line("END", &format!("mode={} gdi={} user={} handles={}", args.mode, end.gdi, end.user, end.handles));
    if args.mode == "s4" {
        std::process::exit(0);
    }
    drop(tray);
}

async fn heartbeat(cx: &mut AsyncApp, ev: &Events, hold_ms: u64) {
    let t0 = Instant::now();
    let mut last = Instant::now();
    let mut worst = 0u128;
    while t0.elapsed().as_millis() < hold_ms as u128 {
        scenario::sleep(cx, 1000).await;
        let gap = last.elapsed().as_millis();
        last = Instant::now();
        worst = worst.max(gap);
        let h = handles::sample();
        line("HEARTBEAT", &format!("gap_ms={gap} worst_ms={worst} gdi={} user={} tray_window={}", h.gdi, h.user, probe::tray_window().is_some()));
        while let Ok(id) = ev.menu.try_recv() {
            line("TASK_MENU", &id);
        }
    }
}

async fn s6(cx: &mut AsyncApp) {
    let Some(hwnd) = probe::own_window(TITLE) else {
        line("S6_NO_WINDOW", "own window not found");
        return;
    };
    handles::record("s6", "start");
    for n in [0u32, 1, 9, 10, 0] {
        let r = badge::set_overlay(hwnd, n);
        line("S6_OVERLAY", &format!("count={n} label={:?} ok={}", badge::label_for(n), r.is_ok()));
        if let Err(e) = r {
            line("S6_OVERLAY_ERR", &e.to_string());
        }
        scenario::sleep(cx, 700).await;
    }
    for a in [badge::Attention::Critical, badge::Attention::Cancel, badge::Attention::Informational] {
        let r = badge::flash(hwnd, a);
        line("S6_FLASH", &format!("{a:?} prev_state={r}"));
        scenario::sleep(cx, 1500).await;
    }
    let _ = badge::set_overlay(hwnd, 3);
    let before = handles::record("s6", "after-warmup");
    for _ in 0..200 {
        let _ = badge::set_overlay(hwnd, 3);
    }
    let _ = badge::set_overlay(hwnd, 0);
    let after = handles::record("s6", "after-200-overlays");
    line("S6_LEAK", &format!("gdi {}->{} user {}->{}", before.gdi, after.gdi, before.user, after.user));
}
