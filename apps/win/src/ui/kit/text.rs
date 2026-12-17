use crate::ui::fonts;
use crate::ui::icons::{Icon, sized};
use crate::ui::theme::{Theme, theme};
use crate::ui::tokens::shell::PaneHead;
use crate::ui::tokens::{Size, Type};
use crate::vm::status::Status;
use gpui::{App, Div, FontWeight, Hsla, Pixels, SharedString, Svg, TextRun, Window, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Primary,
    Secondary,
    Tertiary,
    Accent,
    Status(Status),
}

impl Tone {
    pub fn color(self, t: &Theme) -> Hsla {
        match self {
            Tone::Primary => t.ink,
            Tone::Secondary => t.ink_muted,
            Tone::Tertiary => t.ink_faint,
            Tone::Accent => t.accent,
            Tone::Status(s) => s.color(t),
        }
    }
}

pub fn text(content: impl Into<SharedString>, size: Pixels, tone: Tone, cx: &App) -> Div {
    div().text_size(size).text_color(tone.color(theme(cx))).child(content.into())
}

pub fn body(content: impl Into<SharedString>, cx: &App) -> Div {
    text(content, Type::BASE, Tone::Primary, cx)
}

pub fn caption(content: impl Into<SharedString>, cx: &App) -> Div {
    text(content, Type::SM, Tone::Tertiary, cx)
}

pub fn heading(content: impl Into<SharedString>, cx: &App) -> Div {
    text(content, Type::MD, Tone::Primary, cx).font_weight(FontWeight::MEDIUM)
}

pub fn mono(content: impl Into<SharedString>, tone: Tone, cx: &App) -> Div {
    text(content, Type::SM, tone, cx).font(fonts::mono())
}

pub fn truncate(content: impl Into<SharedString>) -> Div {
    div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(content.into())
}

pub fn icon(i: Icon, tone: Tone, cx: &App) -> Svg {
    sized(i, tone.color(theme(cx)), Size::ICON)
}

pub fn icon_lg(i: Icon, tone: Tone, cx: &App) -> Svg {
    sized(i, tone.color(theme(cx)), Size::ICON_LG)
}

pub fn text_width(window: &Window, content: &str, size: Pixels) -> Pixels {
    if content.is_empty() {
        return Size::NONE;
    }
    let run = TextRun { len: content.len(), font: fonts::ui(), color: gpui::black(), background_color: None, underline: None, strikethrough: None };
    window.text_system().shape_line(SharedString::from(content.to_owned()), size, &[run], None).width
}

pub fn tag_width(window: &Window, content: &str) -> Pixels {
    text_width(window, content, Type::X3S) + PaneHead::BADGE_PAD_X * 2.0 + Size::HAIRLINE * 2.0
}
