use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AppContext, Context, FocusHandle, Image, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    ObjectFit, ParentElement, Render, StyledImage, StatefulInteractiveElement, Styled, Window, div, img, px, rgb,
};
use s5core::geom::{IRect, Rect, bounding, split_panes};
use gpui::Entity;
use gpui_kit::component::input::{Input, InputState};
use wry::WebContext;

use crate::web::Slot;
use crate::win32::{self, now_ms};

gpui::actions!(s5, [NativeTab]);

pub const NATIVE_CONTEXT: &str = "S5Native";

pub fn bind_keys(cx: &mut gpui::App) {
    cx.bind_keys([gpui::KeyBinding::new("tab", NativeTab, Some(NATIVE_CONTEXT))]);
}

pub const GAP: f64 = 10.0;
pub const COLOR_GAP: u32 = 0xcc5533;
pub const COLOR_NATIVE: u32 = 0x2d2f36;
pub const COLOR_OVERLAY: u32 = 0x8844cc;
pub const COLOR_BG: u32 = 0x202124;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    Single,
    Regions,
}

pub struct Placement {
    pub web: IRect,
    pub region: Option<Vec<IRect>>,
    pub native: Vec<Rect>,
    pub web_logical: Vec<Rect>,
}

pub struct Shared {
    pub hwnd: Cell<isize>,
    pub slots: RefCell<Vec<Slot>>,
    pub ctx: RefCell<WebContext>,
    pub layout: Cell<Layout>,
    pub splitter: Cell<f64>,
    pub overlay: Cell<bool>,
    pub snapshot: RefCell<Option<Arc<Image>>>,
    pub frames: RefCell<Vec<f64>>,
    pub native_text: RefCell<String>,
    pub native_keys: Cell<usize>,
    pub native_clicks: Cell<usize>,
    pub gap_clicks: Cell<usize>,
    pub actions: RefCell<Vec<String>>,
    pub fix_focus: Cell<bool>,
    pub apply_bounds: Cell<bool>,
    pub focus: RefCell<Option<FocusHandle>>,
    pub last_scale: Cell<f64>,
    pub last_logical: Cell<(f64, f64)>,
    pub crash: Cell<bool>,
    pub manual: Cell<bool>,
    pub popup_hwnd: Cell<isize>,
    pub popup_text: RefCell<String>,
    pub popup_closed: Cell<bool>,
    pub popup_frames: Cell<usize>,
    pub popup_focus_input: Cell<bool>,
    pub popup_focus_self: Cell<bool>,
}

impl Shared {
    pub fn new(ctx: WebContext) -> Rc<Self> {
        Rc::new(Self {
            hwnd: Cell::new(0),
            slots: RefCell::new(Vec::new()),
            ctx: RefCell::new(ctx),
            layout: Cell::new(Layout::Single),
            splitter: Cell::new(360.0),
            overlay: Cell::new(false),
            snapshot: RefCell::new(None),
            frames: RefCell::new(Vec::new()),
            native_text: RefCell::new(String::new()),
            native_keys: Cell::new(0),
            native_clicks: Cell::new(0),
            gap_clicks: Cell::new(0),
            actions: RefCell::new(Vec::new()),
            fix_focus: Cell::new(true),
            apply_bounds: Cell::new(true),
            focus: RefCell::new(None),
            last_scale: Cell::new(1.0),
            last_logical: Cell::new((1200.0, 800.0)),
            crash: Cell::new(false),
            manual: Cell::new(false),
            popup_hwnd: Cell::new(0),
            popup_text: RefCell::new(String::new()),
            popup_closed: Cell::new(false),
            popup_frames: Cell::new(0),
            popup_focus_input: Cell::new(false),
            popup_focus_self: Cell::new(false),
        })
    }

    pub fn placement(&self, w: f64, h: f64, scale: f64) -> Placement {
        match self.layout.get() {
            Layout::Single => {
                let s = self.splitter.get().clamp(0.0, w);
                let web = Rect::new(s, 0.0, w - s, h);
                Placement {
                    web: web.to_physical(scale),
                    region: None,
                    native: vec![Rect::new(0.0, 0.0, s, h)],
                    web_logical: vec![web],
                }
            }
            Layout::Regions => {
                let p = split_panes(w, h, GAP, self.splitter.get().clamp(GAP, w - GAP));
                let bb = bounding(&p.web);
                let region = p.web.iter().map(|r| r.offset(-bb.x, -bb.y).to_physical(scale)).collect();
                Placement { web: bb.to_physical(scale), region: Some(region), native: p.native, web_logical: p.web }
            }
        }
    }

    pub fn slot_count(&self) -> usize {
        self.slots.borrow().len()
    }

    pub fn current_placement(&self) -> Placement {
        let (w, h) = self.last_logical.get();
        self.placement(w, h, self.last_scale.get())
    }

    pub fn apply(&self, p: &Placement) {
        if !self.apply_bounds.get() {
            return;
        }
        let slots = self.slots.borrow();
        for s in slots.iter() {
            s.set_bounds(p.web);
        }
        if let (Some(s), Some(r)) = (slots.first(), &p.region) {
            win32::set_region(s.parent_hwnd(), r);
        }
    }
}

pub struct Harness {
    pub sh: Rc<Shared>,
    pub focus: FocusHandle,
    pub ime: Entity<InputState>,
}

impl Harness {
    pub fn new(sh: Rc<Shared>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        *sh.focus.borrow_mut() = Some(focus.clone());
        let ime = cx.new(|cx| InputState::new(window, cx));
        Self { sh, focus, ime }
    }

    fn key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        self.sh.actions.borrow_mut().push(format!("key:{}", k.key));
        if k.modifiers.control {
            let name = match k.key.as_str() {
                "k" => Some("ctrl+k"),
                "tab" => Some("ctrl+tab"),
                "=" | "+" => Some("ctrl+="),
                _ => None,
            };
            if let Some(n) = name {
                self.sh.actions.borrow_mut().push(format!("native:{n}"));
            }
            return;
        }
        if let Some(c) = &k.key_char {
            self.sh.native_text.borrow_mut().push_str(c);
            self.sh.native_keys.set(self.sh.native_keys.get() + 1);
            cx.notify();
        }
    }

    fn tab_into_web(&self) {
        self.sh.actions.borrow_mut().push("native:tab".to_string());
        if let Some(s) = self.sh.slots.borrow().first() {
            s.move_focus_next();
        }
    }

    fn pane_click(&self, gap: bool) {
        if gap {
            self.sh.gap_clicks.set(self.sh.gap_clicks.get() + 1);
        } else {
            self.sh.native_clicks.set(self.sh.native_clicks.get() + 1);
        }
        if self.sh.fix_focus.get() {
            if let Some(s) = self.sh.slots.borrow().first() {
                let _ = s.wv.focus_parent();
            }
        }
    }
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vs = window.viewport_size();
        let (w, h) = (f32::from(vs.width) as f64, f32::from(vs.height) as f64);
        let scale = window.scale_factor() as f64;
        self.sh.frames.borrow_mut().push(now_ms());
        self.sh.last_scale.set(scale);
        self.sh.last_logical.set((w, h));
        let p = self.sh.placement(w, h, scale);
        self.sh.apply(&p);
        let regions = self.sh.layout.get() == Layout::Regions;
        let text = self.sh.native_text.borrow().clone();
        let mut root = div().relative().size_full().bg(rgb(COLOR_BG));
        for (i, r) in p.native.iter().enumerate() {
            let gap = regions;
            let base = div()
                .id(("pane", i))
                .absolute()
                .left(px(r.x as f32))
                .top(px(r.y as f32))
                .w(px(r.w as f32))
                .h(px(r.h as f32))
                .bg(rgb(if gap { COLOR_GAP } else { COLOR_NATIVE }))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                    this.pane_click(gap);
                    window.focus(&this.focus, cx);
                }));
            let base = if i == 0 {
                base.track_focus(&self.focus)
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.key(ev, cx)))
                    .key_context(NATIVE_CONTEXT)
                    .on_action(cx.listener(|this, _: &NativeTab, _, _| this.tab_into_web()))
                    .text_color(rgb(0xe8eaed))
                    .child(format!("native field: {text}"))
            } else {
                base
            };
            root = root.child(base);
        }
        if let Some(image) = self.sh.snapshot.borrow().clone() {
            let r = p.web_logical.first().copied().unwrap_or_default();
            root = root.child(
                div().absolute().left(px(r.x as f32)).top(px(r.y as f32)).w(px(r.w as f32)).h(px(r.h as f32)).child(
                    img(image).object_fit(ObjectFit::Fill).w(px(r.w as f32)).h(px(r.h as f32)),
                ),
            );
        }
        if self.sh.overlay.get() {
            let (ow, oh) = (600.0_f32.min(w as f32 - 40.0), 300.0_f32.min(h as f32 - 40.0));
            root = root.child(
                div()
                    .absolute()
                    .left(px((w as f32 - ow) / 2.0))
                    .top(px((h as f32 - oh) / 2.0))
                    .w(px(ow))
                    .h(px(oh))
                    .bg(rgb(COLOR_OVERLAY))
                    .text_color(rgb(0xffffff))
                    .child("palette overlay"),
            );
        }
        if self.sh.manual.get() {
            root = root.child(div().absolute().left(px(10.0)).top(px(120.0)).w(px(300.0)).child(Input::new(&self.ime)));
        }
        if self.sh.crash.get() {
            let r = p.web_logical.first().copied().unwrap_or_default();
            root = root.child(
                div()
                    .absolute()
                    .left(px(r.x as f32))
                    .top(px(r.y as f32))
                    .w(px(r.w as f32))
                    .h(px(r.h as f32))
                    .bg(rgb(0xb00020))
                    .text_color(rgb(0xffffff))
                    .child("webview crashed"),
            );
        }
        root
    }
}

pub fn overlay_rect_logical(w: f64, h: f64) -> Rect {
    let (ow, oh) = (600.0_f64.min(w - 40.0), 300.0_f64.min(h - 40.0));
    Rect::new((w - ow) / 2.0, (h - oh) / 2.0, ow, oh)
}
