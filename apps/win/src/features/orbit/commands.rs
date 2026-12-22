use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::board::CommandRow;
use crate::vm::status::Status;
use crate::vm::tree::age_label;
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};

impl OrbitView {
    fn command_row(&self, i: usize, r: &CommandRow, cx: &mut Context<Self>) -> AnyElement {
        let status = if r.waiting { Status::Waiting } else { Status::Working };
        let lead = if r.waiting {
            kit::status_label(status, t(cx, "orbit.cmd.waiting"), cx).child(kit::icon(Icon::Shield, Tone::Status(status), cx))
        } else {
            kit::status_label(status, t(cx, status.key()), cx)
        };
        let id = crate::vm::machines::SessionRef::new(&r.machine, &r.session);
        let open =
            kit::icon_button(("cmd-open", i), Icon::Terminal, cx).tooltip(kit::tip(t(cx, "orbit.openPane"))).on_click(cx.listener(move |this, _, _, cx| this.open_pane(&id, cx)));
        kit::status_row(("cmd-row", i), status, false, cx)
            .cursor_default()
            .child(div().w(Size::STATUS_W).flex_none().overflow_hidden().child(lead))
            .child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &r.title))).w(Size::CMD_SESSION_W).flex_none())
            .child(kit::mono(SharedString::from(crate::vm::share::name(cx, &r.command)), Tone::Primary, cx).flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap())
            .child(div().w(Size::CMD_TOOL_W).flex_none().child(kit::tag(SharedString::from(r.tool.clone()), cx)))
            .child(kit::caption(r.secs.map(age_label).unwrap_or_default(), cx).w(Size::CMD_TIME_W).flex_none().text_right())
            .child(open)
            .into_any_element()
    }

    pub(super) fn command_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows = self.data.commands.clone();
        let longest = rows.first()?;
        let mut summary = t_args(cx, "orbit.cmd.summary", &[("count", rows.len().to_string())]).to_string();
        if let Some(s) = longest.secs {
            summary.push_str(&t_args(cx, "orbit.cmd.longest", &[("age", age_label(s)), ("command", crate::vm::share::name(cx, &longest.command))]));
        }
        let open = self.commands_open;
        let th = theme(cx);
        let bar = kit::list_row("cmd-bar", false, cx)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_commands(cx)))
            .child(kit::icon(Icon::Terminal, Tone::Secondary, cx))
            .child(kit::truncate(SharedString::from(summary)).text_color(th.ink))
            .child(kit::kbd("`", cx))
            .child(kit::icon(if open { Icon::ChevronDown } else { Icon::ChevronUp }, Tone::Tertiary, cx));
        let mut panel = div().id("cmd-panel").flex_none().flex().flex_col().px(Space::MD).py(Space::XS).border_t_1().border_color(th.line).bg(th.chrome).child(bar);
        if open {
            let mut list = div().id("cmd-list").flex().flex_col().max_h(Size::CMD_LIST_MAX).overflow_y_scroll();
            for (i, r) in rows.iter().enumerate() {
                list = list.child(self.command_row(i, r, cx));
            }
            panel = panel.child(list);
        }
        Some(panel.into_any_element())
    }
}
