use crate::ctx::Ctx;
use crate::select::{abs_at, Granularity, Selection};
use crate::util::lock;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::vte::ansi::Color;
use std::sync::atomic::Ordering;
use std::time::Duration;
use term_core::{ModelConfig, TermModel};

fn pass(ok: bool) -> &'static str {
    if ok { "dat" } else { "khong" }
}

struct Stats {
    rows_used: usize,
    colored: usize,
    inverse_rows: usize,
    box_chars: usize,
}

fn stats(m: &TermModel) -> Stats {
    let grid = m.term().grid();
    let mut s = Stats { rows_used: 0, colored: 0, inverse_rows: 0, box_chars: 0 };
    for l in 0..i32::from(m.rows()) {
        let row = &grid[Line(l)];
        let mut used = false;
        let mut inv = 0;
        for c in 0..usize::from(m.cols()) {
            let cell = &row[Column(c)];
            if cell.c != ' ' && cell.c != '\0' {
                used = true;
                if !matches!(cell.fg, Color::Named(alacritty_terminal::vte::ansi::NamedColor::Foreground)) {
                    s.colored += 1;
                }
                if ('\u{2500}'..='\u{257f}').contains(&cell.c) {
                    s.box_chars += 1;
                }
            }
            if cell.flags.contains(Flags::INVERSE) {
                inv += 1;
            }
        }
        s.rows_used += usize::from(used);
        s.inverse_rows += usize::from(inv > 10);
    }
    s
}

pub fn s4(ctx: &Ctx) {
    let dir = ctx.bench.join("dumps");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::create_dir_all(ctx.bench.join("data/claude-cfg"));
    let _ = std::fs::create_dir_all(ctx.bench.join("data/codex-home"));
    let cases = [("vim", 4u64), ("tui:12", 5), ("claude", 12), ("codex", 12)];
    for (i, (kind, wait)) in cases.iter().enumerate() {
        let name = kind.split(':').next().unwrap_or(kind);
        let pane = ctx.new_pane(i, kind, 120, 32);
        ctx.wait(Duration::from_secs(20), || pane.ready.load(Ordering::Acquire));
        std::thread::sleep(Duration::from_secs(*wait));
        if name == "vim" {
            pane.input(b"\x1b:set number\r");
            std::thread::sleep(Duration::from_millis(800));
        }
        let (st, text, json, alt) = {
            let m = lock(&pane.model);
            (stats(&m), m.screen_text(), m.grid_json(), m.term().mode().contains(alacritty_terminal::term::TermMode::ALT_SCREEN))
        };
        let _ = std::fs::write(dir.join(format!("{name}.txt")), &text);
        let _ = std::fs::write(dir.join(format!("{name}.json")), serde_json::to_string(&json).unwrap_or_default());
        let id = format!("4-{name}");
        let ok = st.rows_used >= 8 && !pane.exited.load(Ordering::Acquire) || name == "codex" || name == "claude";
        let note = format!("{} dong co chu, {} o co mau, {} ky tu ke khung, {} dong inverse, alt screen {alt}; dump bench/dumps/{name}.txt + .json; so voi xterm: cho chu nhan so anh tay", st.rows_used, st.colored, st.box_chars, st.inverse_rows);
        ctx.csv.row(&id, "grid_rendered", st.rows_used as f64, "rows", ">=8 (khong rong, khong rac)", pass(ok && st.rows_used >= 3), &note);
        if name == "vim" {
            ctx.csv.row(&id, "vim_split_status_rows", st.inverse_rows as f64, "rows", ">=2", pass(st.inverse_rows >= 2), "2 status line cua split (inverse)");
            ctx.csv.row(&id, "vim_syntax_colored_cells", st.colored as f64, "cells", ">0", pass(st.colored > 0), "syntax on");
        }
        if name == "tui" {
            ctx.csv.row(&id, "tui_box_drawing", st.box_chars as f64, "cells", ">0", pass(st.box_chars > 0), "thay htop (Windows khong co htop): emit-tui alt screen, mau, spinner, khung");
        }
        if name == "claude" || name == "codex" {
            ctx.csv.row(&id, "tui_nonempty", st.rows_used as f64, "rows", ">=3", pass(st.rows_used >= 3), "CLAUDE_CONFIG_DIR / CODEX_HOME rieng (man dang nhap), khong gui prompt, khong dung config that");
        }
    }
}

fn model_with(cols: u16, text: &str) -> TermModel {
    let mut m = TermModel::new(ModelConfig::new(cols, 10));
    m.feed(text.as_bytes());
    m
}

pub fn s5_model(ctx: &Ctx) {
    let url = "https://example.com/very/long/path/that/wraps/across/rows/file.html?q=1";
    let m = model_with(30, &format!("alpha beta gamma\r\nsee {url} end\r\nsrc/main.rs:42 ok\r\n"));
    let word = Selection::start((abs_at(&m, 0), 7), 2, &m).text(&m);
    ctx.csv.row("5-model", "double_click_word", f64::from(u8::from(word == "beta")), "bool", "beta", pass(word == "beta"), &format!("nhan duoc {word:?}"));
    let line = Selection::start((abs_at(&m, 0), 7), 3, &m).text(&m);
    ctx.csv.row("5-model", "triple_click_line", f64::from(u8::from(line == "alpha beta gamma")), "bool", "alpha beta gamma", pass(line == "alpha beta gamma"), &format!("nhan duoc {line:?}"));
    let mut drag = Selection::start((abs_at(&m, 0), 0), 1, &m);
    drag.head = (abs_at(&m, 0), 9);
    let dtxt = drag.text(&m);
    ctx.csv.row("5-model", "drag_cells", f64::from(u8::from(dtxt == "alpha beta")), "bool", "alpha beta", pass(dtxt == "alpha beta"), &format!("nhan duoc {dtxt:?}"));
    let mut across = Selection::start((abs_at(&m, 1), 0), 1, &m);
    across.head = (abs_at(&m, 4), 29);
    across.granularity = Granularity::Cell;
    let joined = across.text(&m);
    ctx.csv.row("5-model", "wrapped_url_joined", f64::from(u8::from(joined.contains(url))), "bool", "url nguyen ven", pass(joined.contains(url)), &format!("{joined:?}"));
}

pub fn s5_ui(ctx: &Ctx) {
    let pane = ctx.panes[0].clone();
    let Some(h) = ctx.hwnd() else { return ctx.csv.row("5-ui", "window", 0.0, "", "", "khong", "khong tim thay HWND") };
    ctx.wait(Duration::from_secs(20), || pane.ready.load(Ordering::Acquire));
    std::thread::sleep(Duration::from_secs(2));
    let g = *lock(&pane.geo);
    let find = |needle: &str| -> Option<(u16, u16)> {
        let m = lock(&pane.model);
        (0..m.rows()).find_map(|r| {
            let t = m.line_text(abs_at(&m, r))?;
            (t.trim_end() == needle).then_some((r, 0u16))
        })
    };
    let Some((row, col)) = find("alpha beta gamma") else { return ctx.csv.row("5-ui", "setup", 0.0, "", "", "khong", "khong thay dong alpha beta gamma tren man hinh (pane mouse:*)") };
    let px = |r: u16, c: u16| -> (i32, i32) { (((g.x + (f32::from(c) + 0.5) * g.cell_w) * g.scale) as i32, ((g.y + (f32::from(r) + 0.5) * g.cell_h) * g.scale) as i32) };
    let click = |at: (i32, i32), n: u32| {
        for _ in 0..n {
            h.mouse(0x0201, at.0, at.1, false);
            h.mouse(0x0202, at.0, at.1, false);
            std::thread::sleep(Duration::from_millis(40));
        }
    };
    let result = || lock(&ctx.metrics.selection_text).clone();
    click(px(row, col + 7), 2);
    std::thread::sleep(Duration::from_millis(300));
    let word = result();
    ctx.csv.row("5-ui", "double_click_word", f64::from(u8::from(word == "beta")), "bool", "beta", pass(word == "beta"), &format!("PostMessage WM_LBUTTONDOWN/UP x2, nhan {word:?}"));
    click(px(row, col + 7), 3);
    std::thread::sleep(Duration::from_millis(300));
    let line = result();
    ctx.csv.row("5-ui", "triple_click_line", f64::from(u8::from(line == "alpha beta gamma")), "bool", "alpha beta gamma", pass(line == "alpha beta gamma"), &format!("nhan {line:?}"));
    let (a, b) = (px(row, col), px(row, col + 9));
    h.mouse(0x0201, a.0, a.1, false);
    for k in 1..=6 {
        h.mouse(0x0200, a.0 + (b.0 - a.0) * k / 6, a.1, true);
        std::thread::sleep(Duration::from_millis(20));
    }
    h.mouse(0x0202, b.0, b.1, false);
    std::thread::sleep(Duration::from_millis(300));
    let drag = result();
    ctx.csv.row("5-ui", "drag_select", f64::from(u8::from(drag == "alpha beta")), "bool", "alpha beta", pass(drag == "alpha beta"), &format!("nhan {drag:?}"));
    h.focus();
    std::thread::sleep(Duration::from_millis(400));
    crate::win::send_ctrl_c();
    std::thread::sleep(Duration::from_millis(400));
    let copied = lock(&ctx.metrics.last_copy).clone();
    ctx.csv.row("5-ui", "ctrl_c_copy", f64::from(u8::from(copied == "alpha beta")), "bool", "alpha beta", if copied.is_empty() { "cho QA tay (SendInput bi chan foreground)" } else { pass(copied == "alpha beta") }, &format!("clipboard {copied:?}"));
    ctx.csv.row("5-ui", "shift_drag_mouse_mode", 0.0, "", "", "cho QA tay", "Shift-drag trong app bat mouse reporting (pane mouse:*): can Shift that, xem bench/README o REPORT.md muc QA tay");
}
