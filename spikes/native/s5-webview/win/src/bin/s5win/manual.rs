use s5core::csv::{CsvTable, fmt};

use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::sc_a::{Sampler, sample};
use crate::win32::{self, now_ms};

pub async fn run(c: &Ctx, mode: &str) {
    win32::set_topmost(c.hwnd(), false);
    match mode {
        "dpi" => dpi(c).await,
        "drag" => drag(c).await,
        "ime" => ime(c).await,
        _ => eprintln!("manual: dpi | drag | ime"),
    }
}

async fn dpi(c: &Ctx) {
    eprintln!("MANUAL dpi: keo cua so qua man hinh khac / doi scale trong Settings, trong 180 s. Dung xong CSV tu ghi.");
    let mut t = CsvTable::new(&["t_s", "window_dpi", "scale", "client_w", "client_h", "webview_rect", "dev_px", "page_dpr", "page_w", "page_h", "ready_count", "load_count"]);
    let t0 = now_ms();
    while now_ms() - t0 < 180_000.0 {
        let hw = c.hwnd();
        let (cw, ch) = win32::client_size(hw);
        let exp = c.expected_web().web;
        let act = c.slot_bounds(0);
        let st = c.page_state(0).await;
        let g = |k: &str| st.as_ref().and_then(|v| v[k].as_f64()).unwrap_or(0.0);
        t.add(vec![
            fmt((now_ms() - t0) / 1000.0, 1),
            win32::dpi(hw).to_string(),
            fmt(c.scale(), 2),
            cw.to_string(),
            ch.to_string(),
            format!("{act:?}"),
            act.map(|a| exp.max_deviation(&a)).unwrap_or(-1).to_string(),
            g("dpr").to_string(),
            g("w").to_string(),
            g("h").to_string(),
            log::count_page(0, 0, "ready").to_string(),
            log::since(0).iter().filter(|r| matches!(r.ev, Ev::Loaded(_))).count().to_string(),
        ]);
        c.sleep(500).await;
    }
    let _ = std::fs::write(c.args.out.join("s5-win-dpi.csv"), t.render());
}

async fn drag(c: &Ctx) {
    eprintln!("MANUAL drag: keo mep cua so va thanh chia bang chuot that trong 60 s");
    let mut sm = Sampler::default();
    let t0 = now_ms();
    let frames0 = c.sh.frames.borrow().len();
    while now_ms() - t0 < 60_000.0 {
        sample(c, &mut sm).await;
        c.sleep(8).await;
    }
    let frames: Vec<f64> = c.sh.frames.borrow().iter().skip(frames0).cloned().collect();
    let g = s5core::gaps::gap_report(&frames, 25.0);
    let mut t = CsvTable::new(&["samples", "max_dev_px", "over_1px", "flash_samples", "frames", "frame_gap_max_ms", "frames_over_25ms"]);
    t.add(vec![
        sm.samples.to_string(),
        sm.dev.iter().cloned().max().unwrap_or(0).to_string(),
        sm.dev.iter().filter(|&&d| d > 1).count().to_string(),
        sm.flash.to_string(),
        g.frames.to_string(),
        fmt(g.max_ms, 1),
        g.over.to_string(),
    ]);
    let _ = std::fs::write(c.args.out.join("s5-win-drag.csv"), t.render());
}

async fn ime(c: &Ctx) {
    eprintln!("MANUAL ime: bat Telex (Vietnamese), go 'tieengs Vieetj' o 3 cho: o native, o trang, o popup (Ctrl+K). 120 s");
    c.sh.manual.set(true);
    c.refresh();
    let mut t = CsvTable::new(&["t_s", "side", "text"]);
    let t0 = now_ms();
    let mut last_web = String::new();
    let mut last_native = String::new();
    while now_ms() - t0 < 120_000.0 {
        if let Some(Ok(v)) = Some(c.page_state(0).await.ok_or(())) {
            let s = v["input"].as_str().unwrap_or("").to_string();
            if s != last_web {
                t.add(vec![fmt((now_ms() - t0) / 1000.0, 1), "web".into(), s.clone()]);
                last_web = s;
            }
        }
        let v = c.view.clone();
        let n = c.acx.update(|app| v.read(app).ime.read(app).value().to_string());
        if n != last_native {
            t.add(vec![fmt((now_ms() - t0) / 1000.0, 1), "native".into(), n.clone()]);
            last_native = n;
        }
        let pt = c.sh.popup_text.borrow().clone();
        if !pt.is_empty() {
            t.add(vec![fmt((now_ms() - t0) / 1000.0, 1), "popup-key".into(), pt]);
            c.sh.popup_text.borrow_mut().clear();
        }
        c.sleep(250).await;
    }
    let _ = std::fs::write(c.args.out.join("s5-win-ime.csv"), t.render());
}
