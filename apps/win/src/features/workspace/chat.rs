use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::parts::{Chat, Composer, Question};
use crate::vm::dto::Activity;
use crate::vm::state::MonitorState;
use crate::vm::status::Status;
use crate::vm::tree::{Provider, session_status, session_title, short_model};
use gpui::{AnyElement, App, Div, FontWeight, Pixels, SharedString, div, prelude::*, relative};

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

fn render_turn(turn: &Turn, cx: &App) -> AnyElement {
    let th = theme(cx);
    match turn {
        Turn::Tool { tool, target } => {
            let strong = th.extra.chat_strong;
            div()
                .flex()
                .items_center()
                .gap(Chat::TOOL_GAP)
                .min_h(Chat::TOOL_MIN_H)
                .max_w_full()
                .rounded(Chat::TOOL_RADIUS)
                .text_size(Chat::TOOL_TEXT)
                .text_color(th.extra.chat_faint)
                .hover(move |s| s.text_color(strong))
                .child(kit::icon(tool_icon(tool), Tone::Tertiary, cx).size(Chat::TOOL_ICON))
                .child(tool.clone())
                .when_some(target.clone(), |d, target| d.child(kit::mono(target, Tone::Secondary, cx).min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap()))
                .into_any_element()
        }
        Turn::Note { key, args } => {
            let a: Vec<(&str, String)> = args.iter().map(|(k, v)| (*k, v.clone())).collect();
            div().text_size(Chat::TEXT).line_height(relative(Chat::LINE)).text_color(th.extra.chat_ink).child(t_args(cx, key, &a)).into_any_element()
        }
        Turn::Status(st) => kit::status_badge(*st, cx).into_any_element(),
    }
}

fn waiting_card(what: Option<String>, cx: &App) -> Div {
    let th = theme(cx);
    let head = div()
        .flex()
        .items_center()
        .gap(Space::MD)
        .min_h(Question::HEAD_MIN_H)
        .px(Chat::CARD_PAD)
        .bg(th.accent.opacity(Question::HEAD_FILL))
        .child(kit::status_badge(Status::Waiting, cx).font_weight(FontWeight::SEMIBOLD))
        .when_some(what.clone(), |d, w| d.child(kit::tag(w, cx)));
    div()
        .flex()
        .flex_col()
        .w_full()
        .overflow_hidden()
        .rounded(Question::RADIUS)
        .border_1()
        .border_color(th.accent.opacity(Question::LINE))
        .bg(th.extra.chat_bg)
        .child(head)
        .when_some(what, |d, w| d.child(div().p(Chat::CARD_PAD).child(kit::caption(t_args(cx, "chat.waitingFor", &[("what", w)]), cx))))
}

pub fn chat_margin(viewport: Pixels) -> Pixels {
    if viewport >= Chat::WIDE_FROM { Chat::MARGIN_WIDE } else { Chat::MARGIN }
}

fn composer(agent: SharedString, model: Option<String>, margin: Pixels, cx: &App) -> Div {
    let th = theme(cx);
    let send = kit::icon_button("chat-send", Icon::Send, cx).tooltip(kit::tip(t(cx, "chat.notWired")));
    let field = div()
        .min_h(Composer::FIELD_MIN_H)
        .px(Composer::FIELD_PAD_X)
        .py(Composer::FIELD_PAD_Y)
        .text_size(Composer::TEXT)
        .line_height(relative(Chat::LINE))
        .text_color(th.ink_faint)
        .child(t_args(cx, "chat.composer",&[("agent", agent.to_string())]));
    let actions = div()
        .flex()
        .items_center()
        .gap(Composer::GAP)
        .child(kit::chip("chip-at", Some(Icon::At), t(cx, "chat.file"), cx))
        .child(kit::chip("chip-slash", Some(Icon::Slash), t(cx, "chat.command"), cx))
        .child(div().flex_1())
        .when_some(model, |d, m| d.child(kit::chip("chip-model", Some(Icon::Claude), SharedString::from(m), cx)))
        .child(send);
    let frame = div()
        .debug_selector(|| "chat-composer".into())
        .w_full()
        .max_w(Chat::COLUMN)
        .flex()
        .flex_col()
        .gap(Space::XS)
        .p(Composer::PAD)
        .rounded(Composer::RADIUS)
        .border_1()
        .border_color(th.extra.composer_line)
        .bg(th.extra.composer)
        .child(field)
        .child(actions);
    div().flex_none().flex().justify_center().px(margin).pt(Composer::DOCK_PAD_TOP).pb(Composer::DOCK_PAD_BOTTOM).bg(th.extra.chat_bg).child(frame)
}

fn empty_note(cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(Chat::EMPTY_GAP)
        .py(Chat::EMPTY_GAP)
        .child(
            div()
                .size(Chat::EMPTY_RING)
                .rounded_full()
                .bg(th.extra.accent_fill)
                .flex()
                .items_center()
                .justify_center()
                .child(kit::icon(Icon::Chat, Tone::Secondary, cx).size(Chat::EMPTY_ICON)),
        )
        .child(div().max_w(Chat::EMPTY_TEXT_MAX).text_size(Chat::RULE_TEXT).text_color(th.ink_muted).child(t(cx, "chat.empty")))
}

pub fn chat_view(state: &MonitorState, terminal_id: &str, viewport: Pixels, cx: &App) -> Div {
    let margin = chat_margin(viewport);
    let Some(term) = state.terminal(terminal_id) else {
        return kit::empty_state(Icon::Chat, t(cx, "ws.sessionGone"), SharedString::default(), cx);
    };
    let acts: Vec<&Activity> = state.activity_for(terminal_id).collect();
    let list = turns(&acts);
    let codex = Provider::of(term.provider.as_deref()) == Provider::Codex;
    let agent = if codex { t(cx, "sbar.codex") } else { t(cx, "sbar.claude") };
    let model = state.main_agent(terminal_id).and_then(|a| a.model.clone()).map(|m| short_model(&m));
    let th = theme(cx);
    let user = div()
        .debug_selector(|| "chat-user".into())
        .self_end()
        .max_w(relative(Chat::USER_MAX))
        .px(Chat::USER_PAD_X)
        .py(Chat::USER_PAD_Y)
        .rounded(Chat::USER_RADIUS)
        .border_1()
        .border_color(th.extra.chat_user_line)
        .bg(th.extra.chat_user)
        .text_size(Chat::TEXT)
        .line_height(relative(Chat::LINE))
        .text_color(th.extra.chat_ink)
        .child(crate::vm::share::name(cx, &session_title(term)));
    let mut col = div().debug_selector(|| "chat-column".into()).w_full().max_w(Chat::COLUMN).flex().flex_col().gap(Chat::ROW_GAP).min_w_0().child(user);
    if list.is_empty() {
        col = col.child(empty_note(cx));
    }
    for turn in &list {
        col = col.child(render_turn(turn, cx));
    }
    if session_status(term).needs_owner() {
        col = col.child(waiting_card(term.waiting_for.clone(), cx));
    }
    let body = div().id("chat-turns").debug_selector(|| "chat-turns".into()).flex_1().min_h_0().overflow_y_scroll().px(margin).py(Chat::ROW_GAP).flex().flex_col().items_center().child(col);
    div().size_full().flex().flex_col().bg(th.extra.chat_bg).child(body).child(composer(agent, model, margin, cx))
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
