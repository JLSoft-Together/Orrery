use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use s5core::geom::IRect;
use s5core::msg::{Msg, reply_script};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN, COREWEBVIEW2_MOVE_FOCUS_REASON_NEXT,
    ICoreWebView2Controller,
};
use webview2_com::{AcceleratorKeyPressedEventHandler, MoveFocusRequestedEventHandler, ProcessFailedEventHandler};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use wry::{Rect, WebContext, WebView, WebViewBuilder, WebViewExtWindows};

use crate::log::{self, Ev};
use crate::win32;

pub const HOST: &str = "http://s5.localhost/";

thread_local! {
    static VIEWS: RefCell<HashMap<u32, Rc<WebView>>> = RefCell::new(HashMap::new());
}

pub fn page(name: &str) -> Option<&'static str> {
    match name {
        "dyn.html" => Some(include_str!("../../../pages/dyn.html")),
        "guest.html" => Some(include_str!("../../../pages/guest.html")),
        "badge.html" => Some(include_str!("../../../pages/badge.html")),
        _ => None,
    }
}

pub struct Slot {
    pub id: u32,
    pub wv: Rc<WebView>,
}

pub struct Opts {
    pub url: String,
    pub init: Option<String>,
    pub visible: bool,
    pub accel: bool,
}

impl Opts {
    pub fn local(name: &str) -> Self {
        Self { url: format!("{HOST}{name}"), init: None, visible: true, accel: false }
    }
}

pub fn raw_hwnd<W: HasWindowHandle>(w: &W) -> isize {
    match w.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

pub fn new_context(dir: Option<PathBuf>) -> WebContext {
    WebContext::new(dir)
}

pub fn build<W: HasWindowHandle>(parent: &W, ctx: &mut WebContext, id: u32, o: Opts, bounds: IRect) -> Result<Slot, String> {
    let mut b = WebViewBuilder::new_with_web_context(ctx)
        .with_visible(o.visible)
        .with_bounds(rect_of(bounds))
        .with_devtools(false)
        .with_custom_protocol("s5".into(), |_, req| {
            let name = req.uri().path().trim_start_matches('/').to_string();
            match page(&name) {
                Some(html) => wry::http::Response::builder()
                    .header("Content-Type", "text/html; charset=utf-8")
                    .body(Cow::Borrowed(html.as_bytes()))
                    .unwrap_or_default(),
                None => wry::http::Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap_or_default(),
            }
        })
        .with_ipc_handler(move |req| on_ipc(id, req.body()))
        .with_on_page_load_handler(move |_, url| log::push(id, Ev::Loaded(url)));
    if let Some(js) = o.init {
        b = b.with_initialization_script(js);
    }
    let wv = b.with_url(&o.url).build_as_child(parent).map_err(|e| e.to_string())?;
    let wv = Rc::new(wv);
    VIEWS.with(|v| v.borrow_mut().insert(id, wv.clone()));
    let slot = Slot { id, wv };
    if o.accel {
        slot.install_hooks();
    }
    Ok(slot)
}

fn on_ipc(id: u32, body: &str) {
    let Some(m) = Msg::parse(body) else { return };
    if m.kind == "inv" {
        if let (Some(n), Some(wv)) = (m.num("id"), VIEWS.with(|v| v.borrow().get(&id).cloned())) {
            let _ = wv.evaluate_script(&reply_script(n as u64));
        }
        return;
    }
    log::push(id, Ev::Page(m));
}

fn rect_of(r: IRect) -> Rect {
    Rect {
        position: PhysicalPosition::new(r.l, r.t).into(),
        size: PhysicalSize::new(r.w().max(0) as u32, r.h().max(0) as u32).into(),
    }
}

pub fn destroy_all() {
    VIEWS.with(|v| v.borrow_mut().clear());
}

pub fn destroy(id: u32) {
    VIEWS.with(|v| v.borrow_mut().remove(&id));
}

impl Slot {
    pub fn set_bounds(&self, r: IRect) {
        let _ = self.wv.set_bounds(rect_of(r));
    }

    pub fn controller(&self) -> ICoreWebView2Controller {
        self.wv.controller()
    }

    pub fn parent_hwnd(&self) -> HWND {
        unsafe {
            let mut h = HWND::default();
            let _ = self.controller().ParentWindow(&mut h);
            h
        }
    }

    pub fn eval(&self, js: &str) {
        let _ = self.wv.evaluate_script(js);
    }

    pub fn move_focus_next(&self) {
        unsafe {
            let _ = self.controller().MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_NEXT);
        }
    }

    pub fn show(&self, on: bool) {
        let _ = self.wv.set_visible(on);
    }

    pub fn install_hooks(&self) {
        let id = self.id;
        unsafe {
            let ctl = self.controller();
            let mut tok = Default::default();
            let h = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = Default::default();
                args.KeyEventKind(&mut kind)?;
                if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN {
                    return Ok(());
                }
                let mut vk = 0u32;
                args.VirtualKey(&mut vk)?;
                let ctrl = GetKeyState(0x11) < 0;
                let name = match (ctrl, vk) {
                    (true, 0x4B) => Some("ctrl+k"),
                    (true, 0x09) => Some("ctrl+tab"),
                    (true, 0xBB) | (true, 0x6B) => Some("ctrl+="),
                    _ => None,
                };
                if let Some(n) = name {
                    args.SetHandled(true)?;
                    log::push(id, Ev::Accel(n.to_string()));
                }
                Ok(())
            }));
            let _ = ctl.add_AcceleratorKeyPressed(&h, &mut tok);
            let mut tok2 = Default::default();
            let f = MoveFocusRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut reason = Default::default();
                args.Reason(&mut reason)?;
                args.SetHandled(true)?;
                log::push(id, Ev::FocusOut(reason.0));
                Ok(())
            }));
            let _ = ctl.add_MoveFocusRequested(&f, &mut tok2);
            if let Ok(core) = ctl.CoreWebView2() {
                let mut tok3 = Default::default();
                let p = ProcessFailedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut kind = Default::default();
                    args.ProcessFailedKind(&mut kind)?;
                    log::push(id, Ev::Crash(kind.0));
                    Ok(())
                }));
                let _ = core.add_ProcessFailed(&p, &mut tok3);
            }
        }
    }
}

pub fn install_origin_stub(slot: &Slot, pattern: &str, html: &'static str) -> Result<(), String> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, ICoreWebView2_2};
    use webview2_com::WebResourceRequestedEventHandler;
    use windows::Win32::UI::Shell::SHCreateMemStream;
    use windows::core::{HSTRING, Interface, w};
    unsafe {
        let core = slot.controller().CoreWebView2().map_err(|e| e.to_string())?;
        let env = core.cast::<ICoreWebView2_2>().map_err(|e| e.to_string())?.Environment().map_err(|e| e.to_string())?;
        core.AddWebResourceRequestedFilter(&HSTRING::from(pattern), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)
            .map_err(|e| e.to_string())?;
        let mut token = Default::default();
        let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let stream = SHCreateMemStream(Some(html.as_bytes()));
            let resp = env.CreateWebResourceResponse(stream.as_ref(), 200, w!("OK"), w!("Content-Type: text/html"))?;
            args.SetResponse(&resp)?;
            Ok(())
        }));
        core.add_WebResourceRequested(&handler, &mut token).map_err(|e| e.to_string())
    }
}
