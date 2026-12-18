use super::commands::{Command, PaletteKind};
use super::root::{Page, Root};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::{Icon, sized};
use crate::ui::kit;
use crate::ui::shape::{self, Corner};
use crate::ui::theme::{Theme, theme};
use crate::ui::tokens::parts::{Button, Tip};
use crate::ui::tokens::shell::{AppRail, Frame};
use crate::ui::tokens::{Size, Space, Type};
use crate::window::chrome::{Caption, icon_font, own_titlebar};
use gpui::{AnyElement, App, Context, FontWeight, Hsla, IntoElement, Pixels, Role, SharedString, Stateful, Window, WindowControlArea, div, prelude::*};

const LOGO_INK: f32 = 0.75;
const AWAY_INK: f32 = 0.8;

pub fn caption_ink(th: &Theme, active: bool) -> Hsla {
    if active { th.ink_muted } else { th.ink_muted.opacity(AWAY_INK) }
}

fn caption_button(c: Caption, maximized: bool, active: bool, cx: &App) -> Stateful<gpui::Div> {
    let th = theme(cx);
    let (bg, ink) = if c == Caption::Close { (th.extra.window_close, gpui::white()) } else { (th.extra.accent_fill, th.ink) };
    div()
        .id(c.id())
        .debug_selector(|| c.id().into())
        .role(Role::Button)
        .aria_label(t(cx, c.label(maximized)))
        .window_control_area(c.area())
        .occlude()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(Frame::WIN_BTN_W)
        .h(Frame::WIN_BTN_H)
        .font(gpui::font(icon_font(crate::os::dwm::win11())))
        .text_size(Type::X3S)
        .line_height(Type::X3S_LINE)
        .text_color(caption_ink(th, active))
        .hover(move |s| s.bg(bg).text_color(ink))
        .active(move |s| s.bg(bg.opacity(Button::PRIMARY_HOVER)).text_color(ink))
        .child(c.glyph(maximized))
}

fn bar_button(id: &'static str, icon: Icon, size: Pixels, pad_x: Pixels, label: SharedString, cx: &App) -> Stateful<gpui::Div> {
    let th = theme(cx);
    let hover = th.extra.accent_fill;
    div()
        .id(id)
        .debug_selector(|| id.into())
        .role(Role::Button)
        .aria_label(label.clone())
        .occlude()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .px(pad_x)
        .py(Frame::FOLD_PAD_Y)
        .rounded(shape::radius(Corner::Control, cx).min(Frame::FOLD_RADIUS))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .tooltip_show_delay(Tip::DELAY)
        .tooltip(kit::tip(label))
        .child(sized(icon, th.ink_muted, size))
}

impl Root {
    pub(super) fn title_bar(&self, side: bool, side_right: bool, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let shown = own_titlebar() && !window.is_fullscreen();
        let host = shown && self.page == Page::Workspace;
        let strip = self.workspace.update(cx, |ws, cx| ws.title_strip(host, cx));
        if !shown {
            return None;
        }
        let active = window.is_window_active();
        let logo = {
            let th = theme(cx);
            div().pl(Space::LG).pr(Space::XS).flex_none().opacity(LOGO_INK).child(sized(Icon::Orbit, th.ink, Space::PAD))
        };
        let menu = bar_button("titlebar.menu", Icon::More, Size::ICON, Frame::FOLD_PAD_Y, t(cx, "window.menu"), cx)
            .mr(Space::MD)
            .on_click(cx.listener(|this, _, window, cx| this.open_palette(PaletteKind::Commands, window, cx)));
        let mut left = div().debug_selector(|| "titlebar.left".into()).h_full().flex().flex_none().items_center().child(logo).child(menu);
        if side {
            let rail = self.rail.read(cx);
            let (width, next) = (rail.width(), rail.mode().next());
            let tip = t_args(cx, "rail.mode.tip", &[("mode", t(cx, next.key()).to_string())]);
            let fold = bar_button("titlebar.side", Icon::Sidebar, Space::PAD, Frame::FOLD_PAD_X, tip, cx).on_click(cx.listener(|this, _, window, cx| this.run(Command::RailMode, window, cx)));
            left = left.w(AppRail::W + width).child(fold);
        }
        let th = theme(cx);
        let chrome = th.chrome;
        let (middle, fill) = match strip {
            Some((strip, fill)) => {
                left = left.bg(chrome);
                (strip, fill)
            }
            None => (self.title_name(active, cx), chrome),
        };
        let toggle = (self.page == Page::Workspace && !side_right).then(|| {
            bar_button("titlebar.side-right", Icon::SidebarRight, Space::PAD, Frame::FOLD_PAD_X, t(cx, "side.toggle"), cx)
                .mx(Space::XS)
                .on_click(cx.listener(|this, _, window, cx| this.run(Command::SideRight, window, cx)))
        });
        let bar = div()
            .id("titlebar")
            .debug_selector(|| "titlebar".into())
            .window_control_area(WindowControlArea::Drag)
            .w_full()
            .h(Frame::TITLEBAR_H)
            .flex_none()
            .flex()
            .items_center()
            .when(!side_right, |d| d.pr(Frame::WIN_BTN_W * Caption::ALL.len() as f32))
            .bg(fill)
            .child(left)
            .child(middle)
            .children(toggle);
        Some(bar.into_any_element())
    }

    fn title_name(&self, active: bool, cx: &App) -> AnyElement {
        let th = theme(cx);
        div()
            .debug_selector(|| "titlebar.name".into())
            .flex_1()
            .min_w_0()
            .h(Frame::NAME_H)
            .px(Space::SM)
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .text_size(Frame::NAME_SIZE)
            .line_height(Frame::NAME_H)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(caption_ink(th, active))
            .child(self.title.clone())
            .into_any_element()
    }

    pub(super) fn caption_buttons(&self, window: &Window, cx: &App) -> Option<AnyElement> {
        if !own_titlebar() || window.is_fullscreen() {
            return None;
        }
        let (maximized, active) = (window.is_maximized(), window.is_window_active());
        let row = div().absolute().top_0().right_0().flex().children(Caption::ALL.map(|c| caption_button(c, maximized, active, cx)));
        Some(row.into_any_element())
    }
}
