use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, CodeLine, LineTone, Tone};
use crate::ui::theme::Theme;
use crate::ui::tokens::Space;
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, IntoElement, Render, SharedString, Window, div, prelude::*};

pub struct KitGallery;
const SAMPLE_BRANCH: &str = "feat/native-ui";
const SAMPLE_FILE: &str = "rows.rs";

fn row(label: &str, items: Vec<AnyElement>, cx: &App) -> AnyElement {
    div().flex().items_center().gap(Space::MD).child(kit::caption(SharedString::from(label.to_owned()), cx).w(Space::X4L * 5.0)).children(items).into_any_element()
}

fn column(cx: &mut App) -> AnyElement {
    let id = cx.global::<Theme>().id;
    let buttons = [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Ghost, ButtonKind::Danger]
        .into_iter()
        .enumerate()
        .flat_map(|(i, k)| [true, false].into_iter().map(move |on| (i, k, on)))
        .map(|(i, k, on)| kit::button(SharedString::from(format!("g-b-{}-{i}-{on}", id.as_str())), Some(Icon::Commit), format!("{k:?}"), k, on, cx).into_any_element())
        .collect();
    let rows = vec![
        row("button", buttons, cx),
        row(
            "icon / toggle",
            vec![
                kit::icon_button("g-ib", Icon::Refresh, cx).into_any_element(),
                kit::toggle_button("g-tg-on", Icon::Wrap, true, cx).into_any_element(),
                kit::toggle_button("g-tg-off", Icon::Sidebar, false, cx).into_any_element(),
                kit::kbd("Ctrl+K", cx).into_any_element(),
            ],
            cx,
        ),
        row(
            "chip",
            vec![
                kit::chip("g-chip", Some(Icon::Branch), "master", cx).into_any_element(),
                kit::filter_chip("g-fc-on", Some(Icon::Desktop), "Local", Some(3), true, cx).into_any_element(),
                kit::filter_chip("g-fc-off", None, "mac-mini", None, false, cx).into_any_element(),
                kit::tone_chip(None, "changed", Tone::Status(Status::Waiting), cx).into_any_element(),
            ],
            cx,
        ),
        row(
            "segmented / tab",
            vec![
                kit::segmented(cx)
                    .child(kit::segment("g-s1", t(cx, "changes.side.unstaged"), true, cx))
                    .child(kit::segment("g-s2", t(cx, "changes.side.staged"), false, cx))
                    .into_any_element(),
                kit::tab("g-tab-a", kit::icon(Icon::Terminal, Tone::Tertiary, cx), "zsh", true, kit::icon_button("g-close-a", Icon::Close, cx), cx).into_any_element(),
                kit::tab("g-tab-b", kit::icon(Icon::Claude, Tone::Tertiary, cx), "Claude", false, kit::icon_button("g-close-b", Icon::Close, cx), cx).into_any_element(),
            ],
            cx,
        ),
        row(
            "menu / row",
            vec![
                kit::menu_item("g-mi-on", true, cx).w(Space::X4L * 6.0).child(SAMPLE_BRANCH).into_any_element(),
                kit::list_row("g-lr", false, cx).w(Space::X4L * 6.0).child(SAMPLE_FILE).into_any_element(),
            ],
            cx,
        ),
    ];
    let gutters = [Some(41), Some(42)];
    let mut code = div().flex().flex_col().w_full();
    for (i, (tone, sel)) in
        [(LineTone::Plain, false), (LineTone::Added, false), (LineTone::Added, false), (LineTone::Removed, false), (LineTone::Plain, true), (LineTone::Hunk, false)]
            .into_iter()
            .enumerate()
    {
        code = code.child(kit::code_line(("g-code", i), CodeLine { selected: sel, ..CodeLine::plain(&gutters, "let x = tree.machines.iter();", tone) }, cx));
    }
    let th = cx.global::<Theme>().clone();
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(Space::XL)
        .p(Space::XL)
        .bg(th.canvas)
        .text_color(th.ink)
        .child(kit::heading(SharedString::from(id.as_str()), cx))
        .children(rows)
        .child(code)
        .into_any_element()
}

impl Render for KitGallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().child(column(cx))
    }
}
