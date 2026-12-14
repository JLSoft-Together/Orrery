use crate::ctx::Ctx;
use crate::emit;
use crate::util::{percentile, sorted};
use crate::win::proc_stats;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub fn data_file(ctx: &Ctx) -> std::path::PathBuf {
    let path = ctx.bench.join("data").join("log100m.txt");
    if !path.exists() {
        let _ = emit::gen_file(&path.to_string_lossy(), 100);
    }
    path
}

fn pass(ok: bool) -> &'static str {
    if ok { "dat" } else { "khong" }
}

pub fn s1(ctx: &Ctx, kind: &str) {
    let id = format!("1-{kind}");
    let pane = if ctx.window { ctx.panes[0].clone() } else { ctx.new_pane(0, kind, 120, 30) };
    if !ctx.wait_prompt(&pane, kind) {
        ctx.csv.row(&id, "prompt", 0.0, "", "", "khong", "khong thay prompt trong 20s");
        return;
    }
    let file = data_file(ctx);
    let size_mb = std::fs::metadata(&file).map(|m| m.len() as f64 / 1_048_576.0).unwrap_or(0.0);
    let (needle, echo) = Ctx::sentinel_cmd(kind);
    let path = file.to_string_lossy().into_owned();
    let cmd = if kind.starts_with("bash") {
        format!("cat \"{}\"; {echo}\r", path.replace('\u{5c}', "/"))
    } else {
        format!("Get-Content -Raw '{path}'; {echo}\r")
    };
    let hwnd = if ctx.window { ctx.hwnd() } else { None };
    let me = std::process::id();
    let (ui0, core0) = (proc_stats(me), proc_stats(ctx.core.pid));
    let bytes0 = pane.bytes_in.load(Ordering::Relaxed);
    let feed0 = pane.feed_ns.load(Ordering::Relaxed);
    ctx.metrics.continuous.store(ctx.window, Ordering::Relaxed);
    ctx.metrics.start_collect();
    lock_clear(ctx);
    pane.expect(needle);
    let t0 = Instant::now();
    pane.input(cmd.as_bytes());
    let mut probes = 0;
    let deadline = t0 + Duration::from_secs(900);
    while pane.hit().is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
        if let Some(h) = hwnd {
            let s = t0.elapsed().as_secs_f32();
            if probes < 3 && s > (probes as f32 + 1.0) {
                *crate::util::lock(&ctx.metrics.key_t0) = Some(Instant::now());
                h.key(0x5A, false);
                probes += 1;
            }
        }
    }
    let end = pane.hit().unwrap_or_else(Instant::now);
    let wall = (end - t0).as_secs_f64();
    let fs = ctx.metrics.stop_collect();
    ctx.metrics.continuous.store(false, Ordering::Relaxed);
    let (ui1, core1) = (proc_stats(me), proc_stats(ctx.core.pid));
    let cores = |a: &Option<crate::win::ProcStats>, b: &Option<crate::win::ProcStats>| match (a, b) {
        (Some(a), Some(b)) => (b.cpu_ms - a.cpu_ms) / 1000.0 / wall,
        _ => 0.0,
    };
    let (ui_cores, core_cores) = (cores(&ui0, &ui1), cores(&core0, &core1));
    let bytes = pane.bytes_in.load(Ordering::Relaxed) - bytes0;
    let feed_s = (pane.feed_ns.load(Ordering::Relaxed) - feed0) as f64 / 1e9;
    let handler = sorted(&crate::util::lock(&ctx.metrics.handler_ms));
    let hmax = handler.last().copied().unwrap_or(0.0);
    let hit = pane.hit().is_some();
    let note = format!("file {size_mb:.0} MiB, {kind}, {} kenh", if ctx.window { "co cua so GPUI" } else { "headless (chi model)" });
    ctx.csv.row(&id, "completed", f64::from(u8::from(hit)), "bool", "1", pass(hit), &note);
    ctx.csv.row(&id, "time", wall, "s", "<= baseline xterm WebGL", "cho chu nhan (baseline Tauri chua do)", &note);
    ctx.csv.row(&id, "throughput", bytes as f64 / 1_048_576.0 / wall, "MiB/s", "", "", &format!("{} B qua WS", bytes));
    ctx.csv.row(&id, "ui_process_cpu", ui_cores, "cores", "<=1", pass(ui_cores <= 1.0), "CPU process UI (gom WS + model.feed + paint) / thoi gian chay");
    ctx.csv.row(&id, "core_process_cpu", core_cores, "cores", "", "", "orrery-core (PTY + WS)");
    ctx.csv.row(&id, "model_feed_share", feed_s / wall * 100.0, "percent", "", "", "thoi gian trong TermModel.feed / thoi gian chay");
    if ctx.window {
        ctx.csv.row(&id, "frames_during", fs.frames as f64, "n", "", "", "");
        ctx.csv.row(&id, "frame_interval_max", fs.int_max as f64, "ms", "< 100 (khong treo)", pass(fs.int_max < 100.0), "ve lien tuc (request_animation_frame) trong luc chay: khoang trong = UI thread that su dung");
        ctx.csv.row(&id, "frame_interval_p95", fs.int_p95 as f64, "ms", "", "", "");
        ctx.csv.row(&id, "frames_over_100ms", fs.over100 as f64, "n", "0", pass(fs.over100 == 0), "");
        ctx.csv.row(&id, "paint_cpu_max", fs.paint_max as f64, "ms", "", "", "");
        ctx.csv.row(&id, "lock_wait_max", fs.lock_max as f64, "ms", "", "", "UI cho khoa model lau nhat trong 1 frame");
        ctx.csv.row(&id, "inactive_frames", fs.inactive as f64, "n", "", "", "");
        ctx.csv.row(&id, "input_to_handler_max", hmax as f64, "ms", "<100", pass(hmax < 100.0), &format!("{} phim chen giua luc chay, WM_KEYDOWN toi on_key_down", handler.len()));
        ctx.csv.row(&id, "input_to_handler_p50", percentile(&handler, 0.5) as f64, "ms", "", "", "");
    }
}

fn lock_clear(ctx: &Ctx) {
    crate::util::lock(&ctx.metrics.handler_ms).clear();
    *crate::util::lock(&ctx.metrics.probe) = None;
    *crate::util::lock(&ctx.metrics.key_t0) = None;
}

pub fn s7(ctx: &Ctx, n: usize, stream_secs: u64) {
    let id = format!("7-{n}pane");
    if !ctx.window {
        crate::bench_advance::model_ram(&ctx.csv, 6);
        return;
    }
    let _ = ctx.hwnd();
    let panes: Vec<Arc<crate::pane::Pane>> = ctx.panes.clone();
    ctx.wait(Duration::from_secs(20), || panes.iter().all(|p| p.ready.load(Ordering::Acquire)));
    std::thread::sleep(Duration::from_secs(3));
    let me = std::process::id();
    let ui0 = proc_stats(me);
    let b0: Vec<u64> = panes.iter().map(|p| p.bytes_in.load(Ordering::Relaxed)).collect();
    ctx.metrics.continuous.store(true, Ordering::Relaxed);
    ctx.metrics.start_collect();
    let t0 = Instant::now();
    std::thread::sleep(Duration::from_secs(stream_secs));
    let fs = ctx.metrics.stop_collect();
    let wall = t0.elapsed().as_secs_f64();
    let ui1 = proc_stats(me);
    ctx.metrics.continuous.store(false, Ordering::Relaxed);
    let rates: Vec<f64> = panes.iter().zip(&b0).map(|(p, b)| (p.bytes_in.load(Ordering::Relaxed) - b) as f64 / wall / 1_048_576.0).collect();
    let fps = fs.frames as f64 / wall;
    let (cpu, mem) = match (&ui0, &ui1) {
        (Some(a), Some(b)) => ((b.cpu_ms - a.cpu_ms) / 1000.0 / wall, b.private_bytes as f64 / 1_048_576.0),
        _ => (0.0, 0.0),
    };
    let note = format!("{n} pane, moi pane ~1 MiB/s, {stream_secs}s, man hinh {} Hz", ctx.refresh_hz);
    ctx.csv.row(&id, "fps", fps, "fps", ">=50", pass(fps >= 50.0), &note);
    ctx.csv.frames(&id, &fs, ctx.refresh_hz);
    let min_rate = rates.iter().cloned().fold(f64::MAX, f64::min);
    ctx.csv.row(&id, "stream_rate_min_per_pane", min_rate, "MiB/s", "~1", "", "toc do thuc nhan qua WS (thap hon 1 = ConPTY / core cham)");
    ctx.csv.row(&id, "ui_process_cpu", cpu, "cores", "", "", "");
    ctx.csv.row(&id, "ui_private_bytes_total", mem, "MiB", "", "", "private bytes cua process UI sau khi chay; RAM moi pane = (6 pane - 1 pane) / 5, tinh trong run.ps1");
}
