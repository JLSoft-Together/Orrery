use std::time::{Duration, Instant};

use gpui::AsyncApp;
use tray_icon::menu::MenuEvent;
use tray_icon::{TrayIcon, TrayIconEvent};

use crate::log::{epoch_ms, line};
use crate::tray_model::{Labels, MenuItemModel, menu_items, sample_waiting};
use crate::tray_state::{Gate, Look, Step, TrayState, Variant, resolve, size_for};
use crate::win::{handles, probe, tray};

pub struct Events {
    pub menu: async_channel::Receiver<String>,
    pub tray: async_channel::Receiver<String>,
}

pub fn install_handlers() -> Events {
    let (mtx, mrx) = async_channel::unbounded::<String>();
    let (ttx, trx) = async_channel::unbounded::<String>();
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
        line("HANDLER_MENU", e.id().as_ref());
        let _ = mtx.try_send(e.id().as_ref().to_owned());
    })));
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click { button, button_state, .. } = &e {
            let d = format!("{button:?}/{button_state:?}");
            line("HANDLER_TRAY", &d);
            let _ = ttx.try_send(d);
        }
    }));
    Events { menu: mrx, tray: trx }
}

pub async fn sleep(cx: &mut AsyncApp, ms: u64) {
    cx.background_executor().timer(Duration::from_millis(ms)).await;
}

pub fn first_look() -> Look {
    Look { state: resolve(2, 1, 0), variant: tray::system_variant(), size: 16 }
}

pub fn fresh_menu(n: usize, salt: usize) -> Vec<MenuItemModel> {
    menu_items(&sample_waiting(n, salt), &Labels::default(), true, false)
}

pub fn create_tray(scenario: &str) -> Option<TrayIcon> {
    let t0 = Instant::now();
    match tray::create(&fresh_menu(11, 0), first_look(), "Orrery spike S4 test") {
        Ok(t) => {
            line("TRAY_CREATED", &format!("scenario={scenario} ms={}", t0.elapsed().as_millis()));
            Some(t)
        }
        Err(e) => {
            line("TRAY_CREATE_FAILED", &e);
            None
        }
    }
}

async fn wait_for(cx: &mut AsyncApp, rx: &async_channel::Receiver<String>, max_ms: u64) -> Option<String> {
    let t0 = Instant::now();
    while t0.elapsed().as_millis() < max_ms as u128 {
        if let Ok(v) = rx.try_recv() {
            return Some(v);
        }
        sleep(cx, 25).await;
    }
    None
}

pub async fn s1(cx: &mut AsyncApp, ev: &Events, tray: &TrayIcon) {
    handles::record("s1", "start");
    let posted = epoch_ms();
    let ok = probe::fake_tray_click(false);
    let got = wait_for(cx, &ev.tray, 1500).await;
    line("S1_LEFT_CLICK", &format!("posted={ok} task_woke={} latency_ms={}", got.is_some(), epoch_ms() - posted));

    let posted = epoch_ms();
    let ok = probe::fake_tray_click(true);
    std::thread::spawn(move || {
        let t0 = Instant::now();
        let mut seen = None;
        while t0.elapsed().as_millis() < 2000 {
            if probe::popup_menu().is_some() {
                seen = Some(t0.elapsed().as_millis());
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        line("S1_MENU_VISIBLE", &format!("popup_found={} after_ms={:?}", seen.is_some(), seen));
        std::thread::sleep(Duration::from_millis(300));
        let keys = probe::menu_keys(2, true);
        line("S1_MENU_KEYS", &format!("posted={keys}"));
    });
    let picked = wait_for(cx, &ev.menu, 4000).await;
    line("S1_MENU_PICK", &format!("posted_right_click={ok} id={:?} latency_ms={}", picked, epoch_ms() - posted));
    if picked.is_none() {
        probe::menu_keys(0, false);
    }
    sleep(cx, 500).await;

    let base = handles::record("s1", "after-menu-before-rebuild");
    let mut worst = 0u128;
    let mut total = 0u128;
    for i in 0..100usize {
        let t0 = Instant::now();
        let r = tray::set_menu(tray, &fresh_menu(8, i));
        let dt = t0.elapsed().as_millis();
        worst = worst.max(dt);
        total += dt;
        if let Err(e) = r {
            line("S1_REBUILD_ERR", &e);
        }
        if i % 5 == 4 {
            handles::record("s1", &format!("rebuild-{}", i + 1));
        }
        sleep(cx, 100).await;
    }
    sleep(cx, 1000).await;
    let end = handles::record("s1", "end");
    line(
        "S1_REBUILD_DONE",
        &format!(
            "rebuilds=100 avg_ms={} max_ms={} gdi {}->{} user {}->{} handles {}->{}",
            total / 100,
            worst,
            base.gdi,
            end.gdi,
            base.user,
            end.user,
            base.handles,
            end.handles
        ),
    );
}

pub async fn s2(cx: &mut AsyncApp, tray: &TrayIcon) {
    let before = handles::record("s2", "start");
    let t0 = Instant::now();
    let mut fails = 0;
    let looks = crate::icons::all_looks();
    for look in &looks {
        if let Err(e) = tray::set_look(tray, *look) {
            fails += 1;
            line("S2_ICON_ERR", &format!("{look:?} {e}"));
        }
        sleep(cx, 20).await;
    }
    let mid = handles::record("s2", "after-48-icons");
    line("S2_ICONS", &format!("combos={} fails={fails} ms={} gdi {}->{} user {}->{}", looks.len(), t0.elapsed().as_millis(), before.gdi, mid.gdi, before.user, mid.user));

    let mut gate = Gate::new();
    let start = Instant::now();
    let mut applied: Vec<u128> = Vec::new();
    let mut pending_until: Option<Instant> = None;
    let mut want = Look { state: TrayState::Idle, variant: Variant::Light, size: 16 };
    for i in 0..30usize {
        want.state = [TrayState::Idle, TrayState::Running, TrayState::Needs, TrayState::Error][i % 4];
        if pending_until.is_some_and(|p| Instant::now() >= p) {
            gate.release();
            pending_until = None;
        }
        match gate.step(want, Instant::now()) {
            Step::Set(l) => {
                let _ = tray::set_look(tray, l);
                applied.push(start.elapsed().as_millis());
            }
            Step::Wait(d) => pending_until = Some(Instant::now() + d),
            Step::Skip => {}
        }
        sleep(cx, 100).await;
    }
    let gaps: Vec<u128> = applied.windows(2).map(|w| w[1] - w[0]).collect();
    let min_gap = gaps.iter().copied().min().unwrap_or(0);
    line("S2_GATE", &format!("changes=30 over_ms={} applied={} min_gap_ms={min_gap} at={applied:?}", start.elapsed().as_millis(), applied.len()));
    let table: Vec<String> = [1.0, 1.25, 1.5, 1.75, 2.0, 2.5].iter().map(|s| format!("{s}->{}", size_for(*s))).collect();
    line("S2_DPI_TABLE", &format!("system_variant={:?} {}", tray::system_variant(), table.join(" ")));
    handles::record("s2", "end");
}
