use super::commands::{Command, PaletteKind};
use super::keymap::{CommandHistory, CycleRailMode, CycleTheme, FocusRail, Inbox, Jump, NewSession, OpenChanges, OpenOrbit, OpenUsage, Quit, ROOT_CONTEXT, ToggleCompact, ToggleSideRight, ToggleView};
use super::root::{Overlay, Page, Root, cycle_theme};
use super::shell_card::{Inset, card_edge, shell_card};
use crate::features::rail::DraggedProject;
use crate::features::statusbar::statusbar;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit;
use crate::ui::theme::{mix, theme};
use crate::vm::tree::project_name;
use crate::window::zoom::{self, ZoomIn, ZoomOut, ZoomReset};
use gpui::{AnyElement, App, Context, IntoElement, Render, Window, div, prelude::*};

impl Root {
    fn update_title(&mut self, window: &mut Window, cx: &App) {
        let fixed = match self.page {
            Page::Inbox => Some("inbox.title"),
            Page::Orbit => Some("orbit.title"),
            Page::Usage => Some("usage.title"),
            Page::Run => Some("run.title"),
            Page::Devices => Some("devices.title"),
            Page::Disk => Some("disk.title"),
            Page::History => Some("history.title"),
            Page::Settings => Some("settings.title"),
            Page::Workspace => None,
        };
        let place = if let Some(key) = fixed {
            Some(t(cx, key).to_string())
        } else {
            let ws = self.workspace.read(cx);
            let vm = self.vm.read(cx);
            ws.active_session().and_then(|id| vm.state_of(&id).and_then(|(_, s)| s.terminal(&id)).cloned()).map(|t| {
                let p = t.cwd.as_deref().map(project_name).unwrap_or_default();
                match t.git_branch {
                    Some(b) => format!("{p} / {b}"),
                    None => p,
                }
            })
        };
        let title = match place {
            Some(p) => t_args(cx, "window.title", &[("where", crate::vm::share::name(cx, &p))]).to_string(),
            None => "Orrery".to_owned(),
        };
        if title != self.title {
            window.set_window_title(&title);
            self.title = title;
        }
    }

    fn overlay_layer(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let wide = self.palette_kind() == Some(PaletteKind::Jump);
        let (child, top): (AnyElement, bool) = match self.overlay.as_ref()? {
            Overlay::Palette(p, ..) => (p.clone().into_any_element(), true),
            Overlay::Launch(v, _) => (v.clone().into_any_element(), false),
            Overlay::Confirm(c) => (super::confirm::render(c, self.confirm_focus.clone(), cx), false),
            Overlay::SaveLayout(input, _) => (super::banners::save_layout_dialog(input, cx), false),
            Overlay::DeleteLayout(name) => (super::banners::delete_layout_dialog(name, cx), false),
            Overlay::Dialog(v, ..) => (v.clone().into_any_element(), false),
        };
        let layer = kit::scrim(cx).occlude().flex().justify_center().on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| this.close_overlay(window, cx)));
        let layer = if top { layer.items_start().pt(crate::features::palette::layout::top_offset(wide, window.viewport_size().height)) } else { layer.items_center() };
        Some(layer.child(child).into_any_element())
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "e2e")]
        crate::e2e::registry::begin_frame(window, cx);
        self.update_title(window, cx);
        let theme_id = theme(cx).id;
        let shells = self.workspace.read(cx).shell_count();
        let on_usage = cx.listener(|this, _, window, cx| this.run(Command::Usage, window, cx));
        let on_share = cx.listener(|this, _, _, cx| this.toggle_share(cx));
        let on_cli = cx.listener(|this, _, window, cx| this.open_cli(window, cx));
        let outdated = self.cli.read(cx).outdated();
        let sbar = statusbar(self.vm.read(cx), shells, self.full_at, theme_id, cx.listener(|_, _, _, cx| cycle_theme(cx)), on_usage, crate::vm::share::is_on(cx), on_share, outdated, on_cli, cx);
        let page: Option<AnyElement> = match self.page {
            Page::Inbox => self.inbox.as_ref().map(|(v, _)| v.clone().into_any_element()),
            Page::Orbit => self.orbit.as_ref().map(|(v, _)| v.clone().into_any_element()),
            Page::Usage => self.usage.as_ref().map(|v| v.clone().into_any_element()),
            Page::Settings => self.settings.as_ref().map(|(v, _)| v.clone().into_any_element()),
            Page::Workspace => None,
            other => self.tool_pages.iter().find(|(p, _)| *p == other).map(|(_, v)| v.clone().into_any_element()),
        };
        let main = page.unwrap_or_else(|| self.workspace.clone().into_any_element());
        let banners = self.banners(cx);
        let (drop_tint, drop_zone) = (mix(theme(cx).canvas, theme(cx).focus, 0.06), self.page == Page::Workspace);
        let hide_rail = self.compact || (self.page == Page::Workspace && self.workspace.read(cx).in_focus_mode());
        let list = !hide_rail && self.page != Page::Settings;
        let compact = self.compact;
        let side_right = self.side_right_slot(hide_rail, window, cx);
        let main = shell_card("main-area", Inset { left: hide_rail, bottom: compact, right: side_right.is_some() }, cx).children(banners).child(main).child(card_edge(cx)).when(drop_zone, |d| {
            d.drag_over::<DraggedProject>(move |s, _, _, _| s.bg(drop_tint))
                .on_drop(cx.listener(|this, d: &DraggedProject, window, cx| this.drop_project_on_canvas(d, window, cx)))
        });
        let overlay = self.overlay_layer(window, cx);
        let toasts = self.toast_layer(cx);
        let bar = self.title_bar(!hide_rail, side_right.is_some(), window, cx);
        let caption = self.caption_buttons(window, cx);
        let side = (!hide_rail).then(|| self.app_rail(true, cx));
        let frame = kit::canvas_fill(cx)
            .bg(theme(cx).chrome)
            .id("root")
            .key_context(ROOT_CONTEXT)
            .relative()
            .flex()
            .flex_col()
            .on_action(cx.listener(|this, _: &Jump, window, cx| this.open_palette(PaletteKind::Jump, window, cx)))
            .on_action(cx.listener(|this, _: &NewSession, window, cx| this.run(Command::NewSession, window, cx)))
            .on_action(cx.listener(|this, _: &Inbox, window, cx| this.run(Command::Inbox, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleView, window, cx| this.run(Command::ToggleView, window, cx)))
            .on_action(cx.listener(|_, _: &CycleTheme, _, cx| cycle_theme(cx)))
            .on_action(cx.listener(|this, _: &OpenChanges, window, cx| this.run(Command::Changes, window, cx)))
            .on_action(cx.listener(|this, _: &OpenOrbit, window, cx| this.run(Command::Orbit, window, cx)))
            .on_action(cx.listener(|this, _: &OpenUsage, window, cx| this.run(Command::Usage, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleCompact, window, cx| this.run(Command::Compact, window, cx)))
            .on_action(cx.listener(|this, _: &CycleRailMode, window, cx| this.run(Command::RailMode, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleSideRight, window, cx| this.run(Command::SideRight, window, cx)))
            .on_action(cx.listener(|this, _: &CommandHistory, window, cx| this.open_cmdhist(window, cx)))
            .on_action(cx.listener(|this, _: &FocusRail, window, cx| {
                let rail = this.rail.clone();
                rail.update(cx, |r, cx| r.focus_rail(window, cx));
            }))
            .on_action(cx.listener(|_, _: &ZoomIn, window, cx| zoom::act("in", window, cx)))
            .on_action(cx.listener(|_, _: &ZoomOut, window, cx| zoom::act("out", window, cx)))
            .on_action(cx.listener(|_, _: &ZoomReset, window, cx| zoom::act("reset", window, cx)))
            .on_action(cx.listener(|_, _: &Quit, _, _| crate::boot::single::request_quit()))
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" && this.overlay.is_none() && this.page != Page::Workspace {
                    this.close_top_toast(cx);
                }
            }));
        let frame = frame.on_drop(cx.listener(|this, paths: &gpui::ExternalPaths, window, cx| this.drop_files(paths.paths(), window, cx)));
        let row = div().flex_1().min_h_0().flex().children(side).when(list, |d| d.child(self.rail.clone())).child(main);
        let body = match side_right {
            Some(panel) => div().flex_1().min_h_0().flex().child(div().flex_1().min_w_0().flex().flex_col().children(bar).child(row)).child(panel),
            None => div().flex_1().min_h_0().flex().flex_col().children(bar).child(row),
        };
        super::keymap_cmd::attach(frame, cx)
            .child(zoom::wheel_layer())
            .child(body)
            .when(!compact, |d| d.child(sbar))
            .when_some(toasts, |d, o| d.child(o))
            .when_some(overlay, |d, o| d.child(o))
            .children(caption)
    }
}
