use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::ThemeId;
use crate::ui::tokens::shell::StatusBar;
use crate::ui::tokens::{Space, Type};
use crate::vm::dto::PlanLimits;
use crate::vm::machines::MachineReach;
use crate::vm::model::VmModel;
use crate::vm::source::Conn;
use crate::vm::usage::compact;
use crate::vm::status::Status;
use gpui::{App, ClickEvent, Div, SharedString, Stateful, Window, div, prelude::*};

pub fn format_bytes(b: f64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    if b >= GB { format!("{:.1} GB", b / GB) } else { format!("{:.0} MB", b / (1024.0 * 1024.0)) }
}

pub fn conn_status(c: &Conn) -> (Status, &'static str) {
    match c {
        Conn::Live => (Status::Done, "conn.live"),
        Conn::Fixture => (Status::Idle, "conn.fixture"),
        Conn::Cached => (Status::Stale, "conn.cached"),
        Conn::Connecting => (Status::Working, "conn.connecting"),
        Conn::Offline { .. } => (Status::Error, "conn.offline"),
    }
}

fn item(cx: &App) -> Div {
    div().flex().flex_none().items_center().gap(Space::SM).whitespace_nowrap().text_size(StatusBar::TEXT).line_height(Type::SM_LINE).text_color(Tone::Secondary.color(crate::ui::theme::theme(cx)))
}

pub fn full_label(at: i64, tz: &jiff::tz::TimeZone) -> String {
    jiff::Timestamp::from_second(at).map(|t| t.to_zoned(tz.clone()).strftime("%H:%M").to_string()).unwrap_or_default()
}

fn quota(icon: Icon, name: SharedString, limits: Option<&PlanLimits>, full_at: Option<i64>, tone: Tone, cx: &App) -> Option<Div> {
    let pct = limits?.five_hour.as_ref()?.used_pct;
    let full = full_at.map(|at| t_args(cx, "quota.fullAt", &[("time", full_label(at, &jiff::tz::TimeZone::system()))]));
    Some(
        item(cx)
            .child(kit::icon(icon, Tone::Secondary, cx))
            .child(name)
            .child(kit::meter(pct, tone, cx))
            .child(format!("{pct:.0}%"))
            .when_some(full, |d, f| d.child(kit::tag(f, cx))),
    )
}

fn share_chip(on: bool, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Stateful<Div> {
    let label = t(cx, "share.chip");
    let body = if on { kit::status_label(Status::Waiting, label, cx).into_any_element() } else { item(cx).child(kit::icon(Icon::Shield, Tone::Secondary, cx)).child(label).into_any_element() };
    let state = t(cx, if on { "share.state.on" } else { "share.state.off" });
    item(cx).id("sbar-share").debug_selector(|| "status-bar.share".into()).cursor_pointer().on_click(on_click).tooltip(kit::tip(t_args(cx, "share.chip.help", &[("state", state.to_string())]))).child(body)
}

#[allow(clippy::too_many_arguments)]
pub fn statusbar(
    vm: &VmModel,
    shells: usize,
    full_at: [Option<i64>; 2],
    theme_id: ThemeId,
    on_theme: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_usage: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    share_on: bool,
    on_share: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cli_outdated: bool,
    on_cli: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let (st, key) = conn_status(&vm.conn);
    let conn_text = match vm.conn {
        Conn::Offline { retry_secs } => t_args(cx, key, &[("secs", retry_secs.to_string())]),
        _ => t(cx, key),
    };
    let live = vm.host.live_terminals().unwrap_or_else(|| vm.state.terminals.iter().filter(|t| t.ended_at.is_none()).count());
    let mut quotas = item(cx).id("sbar-usage").debug_selector(|| "status-bar.usage".into()).cursor_pointer().gap(StatusBar::QUOTA_GAP).text_size(StatusBar::QUOTA_TEXT).on_click(on_usage).tooltip(kit::tip(t(cx, "sbar.openUsage")));
    if let Some(q) = quota(Icon::Claude, t(cx, "sbar.claude"), vm.state.limits.as_ref(), full_at[0], Tone::Status(Status::Working), cx) {
        quotas = quotas.child(q);
    }
    if let Some(q) = quota(Icon::Codex, t(cx, "sbar.codex"), vm.state.codex_limits.as_ref(), full_at[1], Tone::Status(Status::Waiting), cx) {
        quotas = quotas.child(q);
    }
    let volume = vm.host.today_volume().map(|n| t_args(cx, "sbar.todayVolume", &[("value", compact(n))]));
    let usage = div().flex_1().min_w(Space::PAD * 4.0).overflow_hidden().child(div().flex().child(quotas.child(kit::icon(Icon::Chart, Tone::Tertiary, cx)).when_some(volume, |d, v| d.child(v))));
    let mut facts = div().flex().flex_none().items_center().gap(StatusBar::QUOTA_GAP);
    if let Some(ram) = vm.state.ram_bytes {
        facts = facts.child(item(cx).child(kit::icon(Icon::Mem, Tone::Secondary, cx)).child(t_args(cx, "sbar.ram", &[("value", format_bytes(ram))])));
    }
    let facts = facts
        .child(item(cx).child(kit::icon(Icon::Terminal, Tone::Secondary, cx)).child(t_args(cx, "sbar.terminals", &[("count", live.to_string())])))
        .child(item(cx).child(kit::icon(Icon::Split, Tone::Secondary, cx)).child(t_args(cx, "sbar.shells", &[("count", shells.to_string())])))
        .when(!vm.peers.is_empty(), |b| {
            let online = 1 + vm.peers.iter().filter(|p| p.info.reach == MachineReach::Online).count();
            b.child(item(cx).child(kit::icon(Icon::Desktop, Tone::Secondary, cx)).child(t_args(cx, "sbar.hosts", &[("count", online.to_string())])))
        })
        .child(kit::status_label(st, conn_text, cx))
        .when_some(crate::vm::setup_chip::shown(cx).zip(crate::vm::setup_chip::opener(cx)), |b, (n, open)| b.child(item(cx).id("sbar-setup").debug_selector(|| "status-bar.setup".into()).cursor_pointer().on_click(move |_, w, cx| open(w, cx)).child(kit::status_label(Status::Waiting, t_args(cx, "w6.setup.chip", &[("n", n.to_string())]), cx))))
        .when(cli_outdated, |b| b.child(item(cx).id("sbar-cli").debug_selector(|| "status-bar.cli".into()).cursor_pointer().on_click(on_cli).tooltip(kit::tip(t(cx, "x4.cli.chipHelp"))).child(kit::status_label(Status::Waiting, t(cx, "x4.cli.chip"), cx))))
        .child(share_chip(share_on, on_share, cx))
        .child(
            item(cx)
                .id("sbar-theme")
                .debug_selector(|| "status-bar.theme".into())
                .cursor_pointer()
                .on_click(on_theme)
                .child(kit::icon(Icon::Theme, Tone::Secondary, cx))
                .child(crate::ui::theme::theme_label(theme_id, cx)),
        );
    kit::chrome_bar(StatusBar::H, cx)
        .id("statusbar")
        .debug_selector(|| "status-bar".into())
        .gap(StatusBar::GAP)
        .px(StatusBar::PAD_X)
        .whitespace_nowrap()
        .child(usage)
        .child(div().id("sbar-facts").debug_selector(|| "status-bar.facts".into()).min_w_0().overflow_x_scroll().child(facts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_and_conn() {
        assert_eq!(format_bytes(1.2 * 1024.0 * 1024.0 * 1024.0), "1.2 GB");
        assert_eq!(format_bytes(300.0 * 1024.0 * 1024.0), "300 MB");
        assert_eq!(conn_status(&Conn::Offline { retry_secs: 2 }).0, Status::Error);
    }
}
