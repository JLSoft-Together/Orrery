use crate::ime::line_edit;
use crate::metrics::Csv;
use crate::pane::Pane;
use crate::util::lock;
use crate::view::TermView;
use crate::win::{find_hwnd, Hwnd};
use gpui::{AsyncWindowContext, EntityInputHandler, WeakEntity};
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Fixture {
    pub name: String,
    pub ops: Vec<Value>,
    pub terminal: String,
    pub text: String,
}

pub fn load(path: &Path) -> Option<Fixture> {
    let v: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let ops = v.get("windows").or_else(|| v.get("steps"))?.as_array()?.clone();
    let expect = v.get("expect")?;
    let get = |k: &str| expect.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let name = v.get("name").and_then(Value::as_str).unwrap_or("?").to_owned();
    Some(Fixture { name, ops, terminal: get("terminal"), text: get("text") })
}

pub fn load_all(path: &Path) -> Vec<Fixture> {
    if path.is_file() {
        return load(path).into_iter().collect();
    }
    let mut files: Vec<_> = std::fs::read_dir(path).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".ime.json")).collect();
    files.sort();
    files.iter().filter_map(|p| load(p)).collect()
}

fn op_str<'a>(op: &'a Value, k: &str) -> &'a str {
    op.get(k).and_then(Value::as_str).unwrap_or("")
}

fn sync_bytes(op: &Value) -> usize {
    match op_str(op, "op") {
        "key" => match op.get("vk").and_then(Value::as_u64) {
            Some(8) | Some(13) => 1,
            _ => 0,
        },
        "char" | "paste" | "keytext" => op_str(op, "text").len(),
        _ => 0,
    }
}

fn posted(op: &Value) -> bool {
    matches!(op_str(op, "op"), "key" | "char" | "keytext")
}

async fn drain(cx: &mut AsyncWindowContext, pane: &Pane, want: usize) {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end && lock(&pane.tap).as_ref().map_or(0, Vec::len) < want {
        cx.background_executor().timer(Duration::from_millis(2)).await;
    }
}

async fn apply(op: &Value, view: &WeakEntity<TermView>, cx: &mut AsyncWindowContext, hwnd: Hwnd) {
    let text = op_str(op, "text").to_owned();
    match op_str(op, "op") {
        "key" | "keytext" => hwnd.vk(op.get("vk").and_then(Value::as_u64).unwrap_or(0) as u16, false),
        "char" => text.encode_utf16().for_each(|u| hwnd.chr(u)),
        other => {
            let sel = op.get("sel").and_then(Value::as_u64).map(|s| s as usize..s as usize);
            let other = other.to_owned();
            let _ = view.update_in(cx, move |v, window, cx| match other.as_str() {
                "setMarked" => v.replace_and_mark_text_in_range(None, &text, sel, window, cx),
                "insert" => v.replace_text_in_range(None, &text, window, cx),
                "unmark" => v.commit_preedit(cx),
                "command" => v.command(&text, cx),
                "paste" => v.paste_text(&text),
                "blur" => window.blur(cx),
                _ => {}
            });
        }
    }
}

#[derive(Clone, Default)]
pub struct Opts {
    pub pace_ms: u64,
    pub pre: Option<String>,
}

pub struct Outcome {
    pub name: String,
    pub ok: bool,
    pub note: String,
    pub ms: f64,
}

pub async fn run_one(fx: &Fixture, view: &WeakEntity<TermView>, cx: &mut AsyncWindowContext, pane: &Arc<Pane>, hwnd: Hwnd, opts: &Opts) -> Outcome {
    let fed0 = pane.bytes_in.load(std::sync::atomic::Ordering::Relaxed);
    let t0 = Instant::now();
    *lock(&pane.tap) = Some(Vec::new());
    let _ = view.update_in(cx, |v, window, cx| {
        window.focus(&v.focus, cx);
        let _ = v.ime.borrow_mut().unmark();
    });
    cx.background_executor().timer(Duration::from_millis(30)).await;
    let mut want = 0usize;
    let mut pending_posted = false;
    for op in &fx.ops {
        if !posted(op) && pending_posted {
            drain(cx, pane, want).await;
            pending_posted = false;
        }
        apply(op, view, cx, hwnd).await;
        if opts.pace_ms > 0 {
            cx.background_executor().timer(Duration::from_millis(opts.pace_ms)).await;
        }
        want += sync_bytes(op);
        pending_posted |= posted(op);
        if op_str(op, "op") == "keytext" {
            drain(cx, pane, want).await;
        }
    }
    drain(cx, pane, want).await;
    cx.background_executor().timer(Duration::from_millis(40)).await;
    let got = lock(&pane.tap).take().unwrap_or_default();
    let got_s = String::from_utf8_lossy(&got).into_owned();
    let terminal_ok = got_s == fx.terminal;
    let text_ok = line_edit(&got) == fx.text;
    let last = fx.text.lines().last().unwrap_or("").trim_end().to_owned();
    let wait_end = Instant::now() + Duration::from_millis(1500);
    while !last.is_empty() && !pane.screen_text().contains(&last) && Instant::now() < wait_end {
        cx.background_executor().timer(Duration::from_millis(25)).await;
    }
    let echo = if last.is_empty() { "khong co" } else if pane.screen_text().contains(&last) { "co" } else { "khong thay" };
    let fed = pane.bytes_in.load(std::sync::atomic::Ordering::Relaxed) - fed0;
    let note = if terminal_ok && text_ok {
        format!("{} byte khop, output nhan trong luc go {fed} byte (tong {} byte), echo man hinh: {echo}{}", got.len(), fed0 + fed, if echo == "co" { String::new() } else { format!(" man hinh={:?}", pane.screen_text().trim_end().chars().rev().take(200).collect::<String>().chars().rev().collect::<String>()) })
    } else {
        format!("terminal_ok={terminal_ok} text_ok={text_ok} got={:?} want={:?}", clip(&got_s), clip(&fx.terminal))
    };
    Outcome { name: fx.name.clone(), ok: terminal_ok && text_ok, note, ms: t0.elapsed().as_secs_f64() * 1000.0 }
}

fn clip(s: &str) -> String {
    s.chars().take(80).collect()
}

pub async fn drive(view: WeakEntity<TermView>, cx: &mut AsyncWindowContext, pane: Arc<Pane>, fixtures: Vec<Fixture>, csv: Arc<Csv>, opts: Opts) {
    while !pane.ready.load(std::sync::atomic::Ordering::Acquire) {
        cx.background_executor().timer(Duration::from_millis(50)).await;
    }
    cx.background_executor().timer(Duration::from_millis(1500)).await;
    let hwnd = loop {
        if let Some(h) = find_hwnd(std::process::id()) {
            break Hwnd(h);
        }
        cx.background_executor().timer(Duration::from_millis(50)).await;
    };
    if let Some(pre) = &opts.pre {
        pane.input(format!("{pre}\r").as_bytes());
        cx.background_executor().timer(Duration::from_millis(2000)).await;
    }
    let mut failed = 0;
    for fx in &fixtures {
        let o = run_one(fx, &view, cx, &pane, hwnd, &opts).await;
        failed += usize::from(!o.ok);
        csv.row("ime-replay", &o.name, o.ms, "ms", "", if o.ok { "dat" } else { "khong" }, &o.note);
    }
    csv.row("ime-replay", "tong", fixtures.len() as f64, "fixture", "", if failed == 0 { "dat" } else { "khong" }, &format!("{failed} fixture sai"));
    std::process::exit(i32::from(failed != 0));
}
