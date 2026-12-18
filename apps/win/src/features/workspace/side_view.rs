use super::side_right::{SideTab, clamp_width, fit, labels, remember, room};
use super::view::WorkspaceView;
use crate::ui::i18n::t;
use crate::ui::icons::{Icon, sized};
use crate::ui::kit::{self, ButtonSize};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::Type;
use crate::ui::tokens::parts::Tip;
use crate::ui::tokens::shell::{Frame, SideRight};
use crate::vm::prefs::RightSide;
use crate::vm::prefs_store;
use std::rc::Rc;
use gpui::{
    AnyElement, AnyView, App, ClickEvent, Context, DragMoveEvent, EmptyView, Entity, FontWeight, IntoElement, Pixels, Render, Role, SharedString, Subscription, Window,
    WindowControlArea, div, prelude::*,
};

#[derive(Clone, Copy, Debug)]
pub struct SideDrag;

pub type AdoptFn = Rc<dyn Fn(SideTab, &AnyView, &mut Window, &mut App)>;

pub struct SideRightView {
    workspace: Entity<WorkspaceView>,
    open: bool,
    width: f32,
    tab: SideTab,
    room: Option<f32>,
    shown: Option<f32>,
    title: bool,
    root: Option<String>,
    views: Vec<(SideTab, String, AnyView)>,
    adopt: Option<AdoptFn>,
    _obs: Subscription,
}

impl SideRightView {
    pub fn new(workspace: Entity<WorkspaceView>, cx: &mut Context<Self>) -> SideRightView {
        let saved = prefs_store::try_get(cx).map(|p| p.side_right.clone()).unwrap_or_default();
        let obs = cx.observe(&workspace, |_, _, cx| cx.notify());
        SideRightView {
            workspace,
            open: saved.open,
            width: clamp_width(saved.width.unwrap_or(f32::from(SideRight::W)), None),
            tab: saved.tab.as_deref().and_then(SideTab::parse).unwrap_or_default(),
            room: None,
            shown: None,
            title: false,
            root: None,
            views: Vec::new(),
            adopt: None,
            _obs: obs,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn tab(&self) -> SideTab {
        self.tab
    }

    pub fn width(&self) -> f32 {
        self.width
    }

    pub fn shown(&self) -> Option<f32> {
        self.shown
    }

    pub fn root(&self) -> Option<&str> {
        self.root.as_deref()
    }

    pub fn cached(&self) -> usize {
        self.views.len()
    }

    pub fn has_adopt(&self) -> bool {
        self.adopt.is_some()
    }

    pub fn set_adopt(&mut self, adopt: AdoptFn) {
        self.adopt = Some(adopt);
    }

    pub fn view(&self, tab: SideTab) -> Option<AnyView> {
        let root = self.root.as_deref()?;
        self.views.iter().find(|(t, r, _)| *t == tab && r == root).map(|(_, _, v)| v.clone())
    }

    fn save(&self, cx: &mut App) {
        let side = RightSide { open: self.open, width: Some(self.width), tab: Some(self.tab.id().to_owned()) };
        prefs_store::update(cx, |p| p.side_right = side);
    }

    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            self.save(cx);
            cx.notify();
        }
    }

    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        self.set_open(!self.open, cx);
    }

    pub fn set_tab(&mut self, tab: SideTab, cx: &mut Context<Self>) {
        if self.tab != tab {
            self.tab = tab;
            self.save(cx);
            cx.notify();
        }
    }

    pub fn set_width(&mut self, w: f32, cx: &mut Context<Self>) {
        let w = clamp_width(w, self.room);
        if (w - self.width).abs() >= 0.5 {
            self.width = w;
            self.shown = self.shown.map(|_| w);
            self.save(cx);
            cx.notify();
        }
    }

    pub fn place(&mut self, row: f32, title: bool) -> Option<f32> {
        self.title = title;
        self.room = Some(room(row));
        self.shown = fit(self.open, self.width, row);
        self.shown
    }

    fn sync_root(&mut self, cx: &App) {
        let cwd = self.workspace.read(cx).active_cwd(cx);
        if cwd != self.root {
            self.root = cwd;
        }
    }

    fn pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyView> {
        let root = self.root.clone()?;
        let (tab, panes, adopt) = (self.tab, self.workspace.read(cx).tool_panes(), self.adopt.clone());
        let view = remember(&mut self.views, tab, &root, || {
            let view = panes.create(&tab.tool(&root), window, cx);
            if let Some(adopt) = adopt {
                adopt(tab, &view, window, cx);
            }
            view
        });
        Some(view.clone())
    }

    fn tab_pill(&self, tab: SideTab, label: bool, cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx);
        let on = tab == self.tab;
        let (ink, fill, hover) = (if on { th.ink } else { th.ink_muted }, crate::ui::chrome::pane_of(cx).colors.tab_active, th.extra.tab_hover);
        let name = t(cx, tab.label_key());
        let id = tab.id();
        let show = label || on;
        div()
            .id(("side-right-tab", tab as usize))
            .debug_selector(move || format!("side-right.tab.{id}"))
            .role(Role::Tab)
            .aria_label(name.clone())
            .aria_selected(on)
            .flex()
            .flex_none()
            .min_w_0()
            .items_center()
            .justify_center()
            .gap(SideRight::TAB_GAP)
            .h(SideRight::TAB)
            .when(show, |d| d.px(SideRight::TAB_PAD_X))
            .when(!show, |d| d.w(SideRight::TAB))
            .rounded(shape::radius(Corner::Control, cx).min(SideRight::TAB_RADIUS))
            .cursor_pointer()
            .text_size(SideRight::TAB_TEXT)
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .map(|d| if on { d.bg(fill) } else { d.hover(move |s| s.bg(hover)) })
            .when(!show, |d| d.tooltip_show_delay(Tip::DELAY).tooltip(kit::tip(name.clone())))
            .child(sized(tab.icon(), ink, SideRight::TAB_ICON))
            .when(show, |d| d.child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(name)))
            .on_click(cx.listener(move |this, _, _, cx| this.set_tab(tab, cx)))
            .into_any_element()
    }

    fn close_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let tip = t(cx, "side.hide");
        kit::icon_button_sized("side-right-close", Icon::SidebarRight, ButtonSize::Sm, cx)
            .debug_selector(|| "side-right.close".into())
            .occlude()
            .tooltip_show_delay(Tip::DELAY)
            .tooltip(kit::tooltip(tip, Some(SharedString::new_static("Ctrl+B"))))
            .on_click(cx.listener(|this, _, _, cx| this.set_open(false, cx)))
            .into_any_element()
    }

    fn title_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let line = theme(cx).extra.side_divider;
        div()
            .id("side-right-title")
            .debug_selector(|| "side-right.title".into())
            .window_control_area(WindowControlArea::Drag)
            .flex()
            .flex_none()
            .items_center()
            .justify_end()
            .h(Frame::TITLEBAR_H)
            .pr(Frame::CAPTIONS_W + SideRight::TITLE_PAD_R)
            .border_b_1()
            .border_color(line)
            .overflow_hidden()
            .child(self.close_button(cx))
            .into_any_element()
    }

    fn head(&self, shown: f32, cx: &mut Context<Self>) -> AnyElement {
        let label = labels(shown);
        let tabs: Vec<AnyElement> = SideTab::ALL.into_iter().map(|tab| self.tab_pill(tab, label, cx)).collect();
        let th = theme(cx);
        let line = th.extra.side_divider;
        let (fill, h) = if self.title { (th.extra.side_right, SideRight::CARD_STRIP_H) } else { (th.extra.app_canvas, SideRight::HEAD_H) };
        let close = (!self.title).then(|| self.close_button(cx));
        div()
            .debug_selector(|| "side-right.head".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(SideRight::TAB_GAP)
            .h(h)
            .px(SideRight::STRIP_PAD_X)
            .border_b_1()
            .border_color(line)
            .bg(fill)
            .overflow_hidden()
            .child(div().flex().flex_1().min_w_0().items_center().gap(SideRight::TAB_GAP).overflow_hidden().children(tabs))
            .children(close)
            .into_any_element()
    }

    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let content = match self.pane(window, cx) {
            Some(v) => v.into_any_element(),
            None => kit::empty_state(Icon::Folder, t(cx, "side.empty.title"), t(cx, "side.empty.body"), cx).debug_selector(|| "side-right.empty".into()).into_any_element(),
        };
        div().debug_selector(|| "side-right.body".into()).flex().flex_col().flex_1().min_h_0().min_w_0().overflow_hidden().bg(theme(cx).extra.side_right).text_size(Type::SM).child(content).into_any_element()
    }

    fn handle(&self, cx: &mut Context<Self>) -> AnyElement {
        kit::seam_hit("side-right-handle", cx)
            .debug_selector(|| "side-right.handle".into())
            .occlude()
            .on_drag(SideDrag, |_, _, _, cx| cx.new(|_| EmptyView))
            .on_click(cx.listener(|this, ev: &ClickEvent, _, cx| {
                if ev.click_count() >= 2 {
                    this.set_width(f32::from(SideRight::W), cx);
                }
            }))
            .into_any_element()
    }
}

impl Render for SideRightView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(shown) = self.shown else { return div().id("side-right-off").into_any_element() };
        self.sync_root(cx);
        let title = self.title.then(|| self.title_row(cx));
        let head = self.head(shown, cx);
        let body = self.body(window, cx);
        let handle = self.handle(cx);
        let th = theme(cx);
        div()
            .id("side-right")
            .debug_selector(|| "side-right".into())
            .relative()
            .flex()
            .flex_none()
            .flex_col()
            .w(Pixels::from(shown))
            .h_full()
            .border_l_1()
            .border_color(th.extra.side_divider)
            .on_drag_move(cx.listener(|this, ev: &DragMoveEvent<SideDrag>, _, cx| {
                let w = f32::from(ev.bounds.right() - ev.event.position.x);
                this.set_width(w, cx);
            }))
            .children(title)
            .child(head)
            .child(body)
            .child(handle)
            .into_any_element()
    }
}
