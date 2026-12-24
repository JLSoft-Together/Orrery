use super::chat_pane::Row;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, TextArea, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::parts::{Chat, Composer, Question};
use crate::vm::dto::Activity;
use crate::vm::state::MonitorState;
use crate::vm::status::Status;
use crate::vm::tree::{Provider, session_status, session_title, short_model};
use core_vm::chat::model::ChatBody;
use gpui::{AnyElement, App, ClickEvent, Div, Entity, Focusable, FontWeight, Pixels, ScrollHandle, SharedString, Window, div, prelude::*, relative};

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

pub struct ChatLook<'a> {
    pub rows: &'a [Row],
    pub field: Entity<TextArea>,
    pub scroll: &'a ScrollHandle,
    pub note: Option<&'static str>,
    pub ready: bool,
}

type OnSend = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

fn composer(agent: SharedString, model: Option<String>, margin: Pixels, look: &ChatLook, send: OnSend, cx: &App) -> Div {
    let th = theme(cx);
    let button = kit::icon_button("chat-send", Icon::Send, cx)
        .debug_selector(|| "chat-send".into())
        .tooltip(kit::tip(t(cx, "chat.send")))
        .when(!look.ready, |d| d.opacity(Composer::SEND_OFF))
        .on_click(send);
    let handle = look.field.focus_handle(cx);
    let field = div().min_h(Composer::FIELD_MIN_H).px(Composer::FIELD_PAD_X).py(Composer::FIELD_PAD_Y).text_size(Composer::TEXT).child(look.field.clone());
    let actions = div()
        .flex()
        .items_center()
        .gap(Composer::GAP)
        .child(div().flex_1().min_w_0().px(Composer::FIELD_PAD_X).when_some(look.note, |d, key| {
            d.child(
                div()
                    .debug_selector(|| "chat-note".into())
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .text_size(Chat::RULE_TEXT)
                    .text_color(th.waiting)
                    .child(kit::icon(Icon::Error, Tone::Secondary, cx).size(Chat::TOOL_ICON))
                    .child(div().min_w_0().child(t_args(cx, key, &[("agent", agent.to_string())]))),
            )
        }))
        .when_some(model, |d, m| d.child(kit::chip("chip-model", Some(Icon::Claude), SharedString::from(m), cx)))
        .child(button);
    let frame = div()
        .id("chat-composer")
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
        .cursor_text()
        .on_click(move |_, window, cx| window.focus(&handle, cx))
        .child(field)
        .child(actions);
    div().flex_none().flex().justify_center().px(margin).pt(Composer::DOCK_PAD_TOP).pb(Composer::DOCK_PAD_BOTTOM).bg(th.extra.chat_bg).child(frame)
}

fn bubble(cx: &App) -> Div {
    let th = theme(cx);
    div()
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
}

fn line(icon: Icon, text: SharedString, cx: &App) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(Chat::TOOL_GAP)
        .min_h(Chat::TOOL_MIN_H)
        .max_w_full()
        .text_size(Chat::TOOL_TEXT)
        .text_color(theme(cx).extra.chat_faint)
        .child(kit::icon(icon, Tone::Tertiary, cx).size(Chat::TOOL_ICON))
        .child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(text))
        .into_any_element()
}

fn count(cx: &App, key: &str, n: usize) -> SharedString {
    t_args(cx, key, &[("n", n.to_string())])
}

fn render_row(row: &Row, cx: &App) -> Option<AnyElement> {
    let cut_note = |cut: bool| cut.then(|| kit::caption(t(cx, "chat.cut"), cx));
    Some(match &row.item.body {
        ChatBody::Me { text, cut } => bubble(cx).child(SharedString::from(text.clone())).children(cut_note(*cut)).into_any_element(),
        ChatBody::Ai { cut, .. } => {
            let md = kit::Markdown::new(format!("chat-{}", row.item.id), row.blocks.clone()?);
            div().w_full().min_w_0().flex().flex_col().gap(Space::SM).child(md).children(cut_note(*cut)).into_any_element()
        }
        ChatBody::Tools { items, more, .. } => {
            let total = items.len() + more.unwrap_or(0) as usize;
            match items.as_slice() {
                [one] if total == 1 => line(tool_icon(&one.tool), format!("{} {}", one.tool, one.target.clone().unwrap_or_default()).trim_end().to_owned().into(), cx),
                _ => line(Icon::Terminal, count(cx, "chat.tools", total), cx),
            }
        }
        ChatBody::Files { files, more, .. } => line(Icon::Edit, count(cx, "chat.files", files.len() + more.unwrap_or(0) as usize), cx),
        ChatBody::Plan { .. } => return None,
        ChatBody::Sys { kind, text } => {
            let key = match kind.as_str() {
                "stop" => "chat.sysStop",
                "limit" => "chat.sysLimit",
                "compact" => "chat.sysCompact",
                _ => "chat.sysError",
            };
            let label = text.as_ref().map_or_else(|| t(cx, key), |x| format!("{}: {x}", t(cx, key)).into());
            line(Icon::Error, label, cx)
        }
    })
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

pub fn chat_view(state: Option<&MonitorState>, terminal_id: &str, viewport: Pixels, look: ChatLook, send: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Div {
    let margin = chat_margin(viewport);
    let Some((state, term)) = state.and_then(|s| Some((s, s.terminal(terminal_id)?))) else {
        return kit::empty_state(Icon::Chat, t(cx, "ws.sessionGone"), SharedString::default(), cx);
    };
    let codex = Provider::of(term.provider.as_deref()) == Provider::Codex;
    let agent = if codex { t(cx, "sbar.codex") } else { t(cx, "sbar.claude") };
    let model = state.main_agent(terminal_id).and_then(|a| a.model.clone()).map(|m| short_model(&m));
    let mut col = div().debug_selector(|| "chat-column".into()).w_full().max_w(Chat::COLUMN).flex().flex_col().gap(Chat::ROW_GAP).min_w_0();
    if look.rows.is_empty() {
        col = col.child(bubble(cx).debug_selector(|| "chat-user".into()).child(crate::vm::share::name(cx, &session_title(term))));
        let acts: Vec<&Activity> = state.activity_for(terminal_id).collect();
        let list = turns(&acts);
        if list.is_empty() {
            col = col.child(empty_note(cx));
        }
        col = col.children(list.iter().map(|turn| render_turn(turn, cx)));
    } else {
        col = col.children(look.rows.iter().filter_map(|r| render_row(r, cx)));
    }
    if session_status(term).needs_owner() {
        col = col.child(waiting_card(term.waiting_for.clone(), cx));
    }
    let body = div()
        .id("chat-turns")
        .debug_selector(|| "chat-turns".into())
        .track_scroll(look.scroll)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(margin)
        .py(Chat::ROW_GAP)
        .flex()
        .flex_col()
        .items_center()
        .child(col.flex_none());
    div().size_full().flex().flex_col().bg(theme(cx).extra.chat_bg).child(body).child(composer(agent, model, margin, &look, Box::new(send), cx))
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
