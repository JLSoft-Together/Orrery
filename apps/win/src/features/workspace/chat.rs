use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Elevation, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space, Type};
use crate::vm::dto::Activity;
use crate::vm::state::MonitorState;
use crate::vm::status::Status;
use crate::vm::tree::{Provider, session_status, session_title, short_model};
use gpui::{AnyElement, App, Div, FontWeight, SharedString, div, prelude::*};

pub const MAX_TURNS: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub enum Turn {
    Tool { tool: String, target: Option<String> },
    Note { key: &'static str, args: Vec<(&'static str, String)> },
    Status(Status),
}

pub fn turns(acts: &[&Activity]) -> Vec<Turn> {
    let mut out = Vec::new();
    for a in acts {
        let d = a.data.clone().unwrap_or_default();
        let name = d.description.clone().or(d.agent_type.clone()).unwrap_or_default();
        let turn = match a.kind.as_str() {
            "tool.started" => Turn::Tool { tool: d.tool.unwrap_or_else(|| "Tool".into()), target: d.title },
            "agent.started" => Turn::Note { key: "chat.agentStarted", args: vec![("name", name)] },
            "agent.completed" => Turn::Note { key: "chat.agentDone", args: vec![("name", name)] },
            "agent.failed" => Turn::Note { key: "chat.agentFailed", args: vec![("name", name)] },
            "terminal.status" => match d.to {
                Some(to) => Turn::Status(Status::of_terminal(&to)),
                None => continue,
            },
            _ => continue,
        };
        out.push(turn);
    }
    if out.len() > MAX_TURNS {
        out.drain(..out.len() - MAX_TURNS);
    }
    out
}

fn tool_icon(tool: &str) -> Icon {
    match tool {
        "Read" | "Grep" | "Glob" => Icon::Read,
        "Edit" | "Update" | "Write" | "MultiEdit" => Icon::Edit,
        _ => Icon::Terminal,
    }
}

fn avatar(content: impl IntoElement, cx: &App) -> Div {
    kit::panel(Elevation::Hairline, cx).rounded(Radius::CONTROL).size(Size::SEG).flex_none().flex().items_center().justify_center().text_size(Type::SM).child(content)
}

fn render_turn(turn: &Turn, cx: &App) -> AnyElement {
    match turn {
        Turn::Tool { tool, target } => kit::panel(Elevation::Hairline, cx)
            .rounded(Radius::CONTROL)
            .flex()
            .items_center()
            .gap(Space::MD)
            .h(Size::CONTROL)
            .px(Space::LG)
            .max_w_full()
            .text_size(Type::SM)
            .text_color(Tone::Secondary.color(theme(cx)))
            .child(kit::icon(tool_icon(tool), Tone::Secondary, cx))
            .child(tool.clone())
            .when_some(target.clone(), |d, target| d.child(kit::mono(target, Tone::Primary, cx).min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap()))
            .into_any_element(),
        Turn::Note { key, args } => {
            let a: Vec<(&str, String)> = args.iter().map(|(k, v)| (*k, v.clone())).collect();
            kit::body(t_args(cx, key, &a), cx).into_any_element()
        }
        Turn::Status(st) => kit::status_badge(*st, cx).into_any_element(),
    }
}

fn waiting_card(what: Option<String>, cx: &App) -> Div {
    kit::panel(Elevation::Raised, cx)
        .border_color(Tone::Status(Status::Waiting).color(theme(cx)))
        .flex()
        .flex_col()
        .gap(Space::MD)
        .p(Space::XL)
        .max_w(Size::CARD_MAX)
        .child(
            div()
                .flex()
                .items_center()
                .gap(Space::MD)
                .child(kit::status_badge(Status::Waiting, cx).font_weight(FontWeight::SEMIBOLD))
                .when_some(what.clone(), |d, w| d.child(kit::tag(w, cx))),
        )
        .when_some(what, |d, w| d.child(kit::caption(t_args(cx, "chat.waitingFor", &[("what", w)]), cx)))
}

fn composer(agent: SharedString, model: Option<String>, cx: &App) -> Div {
    let send = kit::button("chat-send", Some(Icon::Send), t(cx, "chat.send"), ButtonKind::Primary, false, cx).tooltip(kit::tip(t(cx, "chat.notWired")));
    kit::panel(Elevation::Raised, cx)
        .mx(Space::XXL)
        .mb(Space::XL)
        .p(Space::LG)
        .flex()
        .flex_col()
        .gap(Space::MD)
        .child(kit::text(t_args(cx, "chat.composer", &[("agent", agent.to_string())]), Type::BASE, Tone::Tertiary, cx).min_h(Size::CONTROL))
        .child(
            div()
                .flex()
                .items_center()
                .gap(Space::SM)
                .child(kit::chip("chip-at", Some(Icon::At), t(cx, "chat.file"), cx))
                .child(kit::chip("chip-slash", Some(Icon::Slash), t(cx, "chat.command"), cx))
                .child(div().flex_1())
                .when_some(model, |d, m| d.child(kit::chip("chip-model", Some(Icon::Claude), SharedString::from(m), cx)))
                .child(send),
        )
}

pub fn chat_view(state: &MonitorState, terminal_id: &str, cx: &App) -> Div {
    let Some(term) = state.terminal(terminal_id) else {
        return kit::empty_state(Icon::Chat, t(cx, "ws.sessionGone"), SharedString::default(), cx);
    };
    let acts: Vec<&Activity> = state.activity_for(terminal_id).collect();
    let list = turns(&acts);
    let codex = Provider::of(term.provider.as_deref()) == Provider::Codex;
    let agent = if codex { t(cx, "sbar.codex") } else { t(cx, "sbar.claude") };
    let model = state.main_agent(terminal_id).and_then(|a| a.model.clone()).map(|m| short_model(&m));
    let you: String = t(cx, "chat.you").chars().take(1).collect();
    let th = theme(cx);
    let user = div()
        .flex()
        .gap(Space::LG)
        .child(avatar(you, cx))
        .child(div().max_w(Size::BUBBLE_MAX).px(Space::XL).py(Space::MD).rounded(Radius::CARD).bg(th.fill_strong).child(kit::body(session_title(term), cx)));
    let mut col = div().flex().flex_col().gap(Space::MD).min_w_0();
    if list.is_empty() {
        col = col.child(kit::caption(t(cx, "chat.empty"), cx));
    }
    for turn in &list {
        col = col.child(render_turn(turn, cx));
    }
    if session_status(term).needs_owner() {
        col = col.child(waiting_card(term.waiting_for.clone(), cx));
    }
    let agent_row = div().flex().gap(Space::LG).child(avatar(kit::icon(if codex { Icon::Codex } else { Icon::Claude }, Tone::Secondary, cx), cx)).child(col);
    let body = div().id("chat-turns").flex_1().min_h_0().overflow_y_scroll().px(Space::X3L).py(Space::XXL).flex().flex_col().gap(Space::XL).child(user).child(agent_row);
    div().size_full().flex().flex_col().bg(th.surface).child(body).child(composer(agent, model, cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::fixture;

    #[test]
    fn fixture_activity_becomes_turns() {
        let state = MonitorState::from_snapshot(fixture::snapshot(jiff::Timestamp::now()));
        let acts: Vec<&Activity> = state.activity_for("t-rail").collect();
        let list = turns(&acts);
        assert_eq!(list.len(), 6);
        assert_eq!(list[0], Turn::Tool { tool: "Read".into(), target: Some("src/rail/fold.rs".into()) });
        assert!(matches!(&list[3], Turn::Note { key: "chat.agentStarted", .. }));
        assert_eq!(tool_icon("Update"), Icon::Edit);
    }
}
