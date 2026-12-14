use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui::{AnyWindowHandle, AppContext, AsyncApp};
use s5core::csv::{CsvTable, fmt};
use s5core::verdict::Verdict;
use serde_json::Value;
use windows::Win32::Foundation::HWND;

use crate::ui::Shared;
use crate::win32::{self, now_ms};

pub struct Args {
    pub only: Vec<u32>,
    pub out: PathBuf,
    pub hide_seconds: u64,
    pub profile_src: Option<PathBuf>,
    pub app_url: Option<String>,
    pub manual: Option<String>,
}

pub struct Ctx {
    pub acx: AsyncApp,
    pub sh: Rc<Shared>,
    pub handle: AnyWindowHandle,
    pub args: Args,
    pub rows: RefCell<CsvTable>,
    pub verdicts: RefCell<CsvTable>,
    pub pid: u32,
    pub view: gpui::Entity<crate::ui::Harness>,
    pub refused: std::cell::Cell<usize>,
}

impl Ctx {
    pub async fn sleep(&self, ms: u64) {
        let mut left = ms;
        while left > 0 {
            let step = left.min(1000);
            self.acx.background_executor().timer(Duration::from_millis(step)).await;
            crate::stall_deadline::touch();
            left -= step;
        }
    }

    pub fn flush(&self) {
        let _ = std::fs::write(self.args.out.join("s5-win.csv"), self.rows.borrow().render());
        let _ = std::fs::write(self.args.out.join("s5-win-verdict.csv"), self.verdicts.borrow().render());
    }

    pub fn refresh(&self) {
        let h = self.handle;
        self.acx.update(|app| {
            let _ = app.update_window(h, |_, w, _| w.refresh());
        });
    }

    pub fn focus_native(&self) {
        let h = self.handle;
        let f = self.sh.focus.borrow().clone();
        self.acx.update(|app| {
            let _ = app.update_window(h, |_, w, cx| {
                if let Some(f) = &f {
                    w.focus(f, cx);
                }
            });
        });
    }

    pub fn hwnd(&self) -> HWND {
        win32::hwnd(self.sh.hwnd.get())
    }

    pub fn scale(&self) -> f64 {
        win32::dpi(self.hwnd()) as f64 / 96.0
    }

    pub async fn wait<T>(&self, timeout_ms: f64, f: impl Fn() -> Option<T>) -> Option<T> {
        let t0 = now_ms();
        loop {
            if let Some(v) = f() {
                return Some(v);
            }
            if now_ms() - t0 > timeout_ms {
                return None;
            }
            self.sleep(1).await;
        }
    }

    pub fn row(&self, sc: &str, metric: &str, v: f64, unit: &str, note: &str) {
        crate::stall_deadline::stage(&format!("{sc} sau dong {metric}"));
        self.rows.borrow_mut().add(vec![sc.into(), metric.into(), fmt(v, 3), unit.into(), note.into()]);
        eprintln!("[{sc}] {metric} = {v:.3} {unit} {note}");
    }

    pub fn text_row(&self, sc: &str, metric: &str, v: &str, note: &str) {
        self.rows.borrow_mut().add(vec![sc.into(), metric.into(), v.into(), "".into(), note.into()]);
        eprintln!("[{sc}] {metric} = {v} {note}");
    }

    pub fn verdict(&self, sc: &str, v: &Verdict) {
        self.verdicts.borrow_mut().add(vec![sc.into(), v.label().into(), v.note.clone()]);
        eprintln!("[{sc}] VERDICT {} {}", v.label(), v.note);
    }

    pub fn verdict_text(&self, sc: &str, label: &str, note: &str) {
        self.verdicts.borrow_mut().add(vec![sc.into(), label.into(), note.into()]);
        eprintln!("[{sc}] VERDICT {label} {note}");
    }

    pub async fn eval_json(&self, slot: usize, js: &str, timeout_ms: f64) -> Option<Value> {
        let cell: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let c2 = cell.clone();
        {
            let slots = self.sh.slots.borrow();
            let s = slots.get(slot)?;
            s.wv.evaluate_script_with_callback(js, move |r| *c2.lock().unwrap() = Some(r)).ok()?;
        }
        let raw = self.wait(timeout_ms, || cell.lock().unwrap().clone()).await?;
        let v: Value = serde_json::from_str(&raw).ok()?;
        match v {
            Value::String(s) => serde_json::from_str(&s).ok().or(Some(Value::String(s))),
            other => Some(other),
        }
    }

    pub async fn page_state(&self, slot: usize) -> Option<Value> {
        self.eval_json(slot, "window.__s5state&&window.__s5state()", 2000.0).await
    }

    pub fn client_to_screen(&self, x_log: f64, y_log: f64) -> (i32, i32) {
        let (ox, oy) = win32::client_origin(self.hwnd());
        let s = self.scale();
        (ox + (x_log * s).round() as i32, oy + (y_log * s).round() as i32)
    }

    pub fn screen_of_phys(&self, x: i32, y: i32) -> (i32, i32) {
        let (ox, oy) = win32::client_origin(self.hwnd());
        (ox + x, oy + y)
    }

    pub fn win_set_logical(&self, w: f64, h: f64) {
        let s = self.scale();
        let hw = self.hwnd();
        let r = win32::window_rect(hw);
        let (cw, ch) = win32::client_size(hw);
        let dx = (r.w() - cw) as f64;
        let dy = (r.h() - ch) as f64;
        win32::set_size(hw, (w * s + dx).round() as i32, (h * s + dy).round() as i32);
    }

    pub fn slots_cpu_ms(&self) -> (f64, f64) {
        (win32::cpu_ms(self.pid), win32::webview_cpu_ms(self.pid))
    }
}

impl Ctx {
    pub fn slot_bounds(&self, slot: usize) -> Option<s5core::geom::IRect> {
        let slots = self.sh.slots.borrow();
        let r = slots.get(slot)?.wv.bounds().ok()?;
        let p = r.position.to_physical::<i32>(1.0);
        let s = r.size.to_physical::<u32>(1.0);
        Some(s5core::geom::IRect { l: p.x, t: p.y, r: p.x + s.width as i32, b: p.y + s.height as i32 })
    }

    pub fn expected_web(&self) -> crate::ui::Placement {
        let hw = self.hwnd();
        let (cw, ch) = win32::client_size(hw);
        let s = self.scale();
        self.sh.placement(cw as f64 / s, ch as f64 / s, s)
    }

    pub fn slot_screen_rect(&self, slot: usize) -> Option<(i32, i32, i32, i32)> {
        let b = self.slot_bounds(slot)?;
        let (x, y) = self.screen_of_phys(b.l, b.t);
        Some((x, y, b.w(), b.h()))
    }

    pub fn set_slot_bg(&self, slot: usize, rgb: (u8, u8, u8)) {
        if let Some(s) = self.sh.slots.borrow().get(slot) {
            let _ = s.wv.set_background_color((rgb.0, rgb.1, rgb.2, 255));
        }
    }
}

impl Ctx {
    pub fn make_slot(&self, id: u32, opts: crate::web::Opts, own: Option<&mut wry::WebContext>) -> Result<(), String> {
        crate::stall_deadline::stage(&format!("make_slot {id}"));
        let rect = self.sh.current_placement().web;
        let sh = self.sh.clone();
        let h = self.handle;
        let built = self.acx.update(|app| {
            app.update_window(h, |_, w, _| match own {
                Some(c) => crate::web::build(&*w, c, id, opts, rect),
                None => crate::web::build(&*w, &mut sh.ctx.borrow_mut(), id, opts, rect),
            })
        });
        match built {
            Ok(Ok(slot)) => {
                self.sh.slots.borrow_mut().push(slot);
                Ok(())
            }
            Ok(Err(e)) => Err(e),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn drop_slot(&self, id: u32) {
        crate::stall_deadline::stage(&format!("drop_slot {id}"));
        self.sh.slots.borrow_mut().retain(|s| s.id != id);
        crate::web::destroy(id);
        crate::stall_deadline::stage(&format!("drop_slot {id} xong"));
    }

    pub fn slot_index(&self, id: u32) -> Option<usize> {
        self.sh.slots.borrow().iter().position(|s| s.id == id)
    }

    pub fn open_popup(&self, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
        let sh = self.sh.clone();
        self.acx.update(|app| {
            app.open_window(crate::palette::options(x, y, w, h), crate::palette::build(sh)).detach();
            Ok(())
        })
    }
}

impl Ctx {
    pub fn safe_input(&self) -> bool {
        let fg = win32::foreground();
        let popup = self.sh.popup_hwnd.get();
        if fg == self.sh.hwnd.get() || (popup != 0 && fg == popup) {
            return true;
        }
        if win32::ensure_front(self.hwnd()) {
            return true;
        }
        self.refused.set(self.refused.get() + 1);
        eprintln!("input bi tu choi: foreground {fg} khong phai cua so cua spike");
        false
    }

    pub fn chord(&self, vks: &[u16]) -> bool {
        let ok = self.safe_input();
        if ok {
            win32::chord(vks);
        }
        ok
    }

    pub fn type_text(&self, s: &str) -> bool {
        let ok = self.safe_input();
        if ok {
            win32::type_ascii(s);
        }
        ok
    }

    pub fn click(&self, x: i32, y: i32) -> bool {
        let r = win32::window_rect(self.hwnd());
        let inside = x >= r.l && x < r.r && y >= r.t && y < r.b;
        let ok = inside && self.safe_input();
        if ok {
            win32::click_screen(x, y);
        } else if !inside {
            self.refused.set(self.refused.get() + 1);
        }
        ok
    }
}
