use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, InputEvent, TextInput};
use crate::ui::tokens::{Size, Space};
use crate::vm::devtools::{self as dt, Rng, Tool, UuidKind};
use gpui::{
    App, AppContext, ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*,
};
use jiff::tz::TimeZone;

#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    Rows(Vec<(&'static str, String)>),
    Error(&'static str),
    Empty,
}

pub fn outputs(tool: Tool, input: &str, decode: bool, now_secs: i64, tz: &TimeZone, rng: &mut Rng) -> Out {
    let s = input.trim();
    if s.is_empty() && tool != Tool::Uuid && tool != Tool::Time {
        return Out::Empty;
    }
    match tool {
        Tool::Jwt => match dt::decode_jwt(s, now_secs) {
            Ok(j) => {
                let mut rows = vec![("devtools.jwt.header", j.header_pretty), ("devtools.jwt.payload", j.payload_pretty)];
                let state = match (j.expired, j.not_yet_valid) {
                    (_, true) => "devtools.jwt.notYet",
                    (Some(true), _) => "devtools.jwt.expired",
                    (Some(false), _) => "devtools.jwt.valid",
                    (None, _) => "devtools.jwt.noExp",
                };
                rows.push(("devtools.jwt.state", state.to_owned()));
                Out::Rows(rows)
            }
            Err(_) => Out::Error("devtools.jwt.invalid"),
        },
        Tool::Base64 if decode => dt::base64_decode(s).map_or(Out::Error("devtools.b64.invalid"), |d| Out::Rows(vec![("devtools.out.text", d)])),
        Tool::Base64 => Out::Rows(vec![("devtools.b64.std", dt::base64_encode(input, false)), ("devtools.b64.url", dt::base64_encode(input, true))]),
        Tool::Url if decode => dt::url_decode(s, true).map_or(Out::Error("devtools.url.invalid"), |d| Out::Rows(vec![("devtools.out.text", d)])),
        Tool::Url => Out::Rows(vec![("devtools.out.encoded", dt::url_encode(input))]),
        Tool::Time => {
            let ms = if s.is_empty() { Some(now_secs * 1000) } else { dt::parse_stamp(s, tz).map(|st| st.ms) };
            match ms.and_then(|ms| dt::stamp_views(ms, tz)) {
                Some(v) => Out::Rows(vec![
                    ("devtools.time.seconds", v.seconds),
                    ("devtools.time.millis", v.millis),
                    ("devtools.time.iso", v.iso),
                    ("devtools.time.utc", v.utc),
                    ("devtools.time.local", v.local),
                ]),
                None => Out::Error("devtools.time.invalid"),
            }
        }
        Tool::Count => {
            let c = dt::count_text(input);
            Out::Rows(vec![
                ("devtools.count.chars", c.chars.to_string()),
                ("devtools.count.words", c.words.to_string()),
                ("devtools.count.lines", c.lines.to_string()),
                ("devtools.count.bytes", c.bytes.to_string()),
            ])
        }
        Tool::Uuid => {
            let n = s.parse::<i64>().unwrap_or(5);
            let ms = u64::try_from(now_secs).unwrap_or(0) * 1000;
            let kind = if decode { UuidKind::V7 } else { UuidKind::V4 };
            Out::Rows(vec![("devtools.uuid.list", dt::uuids(n, kind, rng, ms).join("\n"))])
        }
    }
}

pub struct DevToolsView {
    focus: FocusHandle,
    tool: Tool,
    decode: bool,
    input: Entity<TextInput>,
    text: String,
    seed: u64,
    copied: Option<usize>,
    _sub: Subscription,
}

impl EventEmitter<Dismiss> for DevToolsView {}

impl Focusable for DevToolsView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

fn tool_key(tool: Tool) -> String {
    format!("devtools.tool.{}", tool.id())
}

impl DevToolsView {
    pub fn new(cx: &mut Context<Self>) -> DevToolsView {
        let input = cx.new(|cx| TextInput::new(t(cx, "devtools.input"), None, cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => {
                this.text = q.clone();
                this.copied = None;
                cx.notify();
            }
        });
        DevToolsView { focus: cx.focus_handle(), tool: Tool::Jwt, decode: false, input, text: String::new(), seed: Rng::from_entropy().next_u64(), copied: None, _sub: sub }
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    pub fn set_tool(&mut self, tool: Tool, cx: &mut Context<Self>) {
        self.tool = tool;
        self.decode = false;
        self.copied = None;
        cx.notify();
    }

    pub fn set_input(&mut self, text: &str, cx: &mut Context<Self>) {
        self.input.update(cx, |i, cx| i.set_text(text, cx));
        self.text = text.to_owned();
        cx.notify();
    }

    pub fn current(&self) -> Out {
        outputs(self.tool, &self.text, self.decode, jiff::Timestamp::now().as_second(), &TimeZone::system(), &mut Rng::new(self.seed))
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let i = Tool::ALL.iter().position(|x| *x == self.tool).unwrap_or(0) as isize;
        let n = Tool::ALL.len() as isize;
        self.set_tool(Tool::ALL[(i + delta).rem_euclid(n) as usize], cx);
    }

    fn mode_toggle(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let (a, b) = match self.tool {
            Tool::Base64 | Tool::Url => ("devtools.encode", "devtools.decode"),
            Tool::Uuid => ("devtools.uuid.v4", "devtools.uuid.v7"),
            _ => return None,
        };
        let seg = kit::segmented(cx)
            .child(kit::segment("devtools-mode-a", t(cx, a), !self.decode, cx).on_click(cx.listener(|this, _, _, cx| {
                this.decode = false;
                cx.notify();
            })))
            .child(kit::segment("devtools-mode-b", t(cx, b), self.decode, cx).on_click(cx.listener(|this, _, _, cx| {
                this.decode = true;
                cx.notify();
            })));
        Some(div().flex().items_center().gap(Space::MD).child(seg))
    }

    fn output(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut col = div().flex().flex_col().gap(Space::MD);
        match self.current() {
            Out::Empty => col = col.child(kit::caption(t(cx, &format!("devtools.hint.{}", self.tool.id())), cx)),
            Out::Error(k) => col = col.child(kit::banner(Icon::Error, crate::vm::status::Status::Error, cx).child(t(cx, k))),
            Out::Rows(rows) => {
                for (i, (k, v)) in rows.into_iter().enumerate() {
                    let shown = if k.ends_with(".state") { t(cx, &v).to_string() } else { v.clone() };
                    let copy = kit::icon_button(("devtools-copy", i), if self.copied == Some(i) { Icon::Check } else { Icon::Copy }, cx)
                        .tooltip(kit::tip(t(cx, "devtools.copy")))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(v.clone()));
                            this.copied = Some(i);
                            cx.notify();
                        }));
                    col = col.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Space::XS)
                            .child(div().flex().items_center().justify_between().child(kit::caption(t(cx, k), cx)).child(copy))
                            .child(kit::code_block(SharedString::from(shown), cx)),
                    );
                }
            }
        }
        col
    }
}

impl Render for DevToolsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tabs = kit::segmented(cx);
        for tool in Tool::ALL {
            tabs = tabs.child(
                kit::segment(SharedString::from(format!("devtools-tab-{}", tool.id())), t(cx, &tool_key(tool)), tool == self.tool, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_tool(tool, cx))),
            );
        }
        let foot = kit::modal_foot(cx)
            .child(kit::caption(t(cx, "devtools.local"), cx).flex_1())
            .when(self.tool == Tool::Uuid, |d| {
                d.child(kit::button("devtools-regen", Some(Icon::Refresh), t(cx, "devtools.uuid.again"), ButtonKind::Secondary, true, cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.seed = Rng::from_entropy().next_u64();
                        cx.notify();
                    },
                )))
            })
            .child(kit::button("devtools-close", None, t(cx, "res.close"), ButtonKind::Primary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))));
        kit::modal(cx)
            .id("devtools")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| match (ev.keystroke.key.as_str(), ev.keystroke.modifiers.alt) {
                ("escape", _) => cx.emit(Dismiss),
                ("left", true) => this.step(-1, cx),
                ("right", true) => this.step(1, cx),
                _ => {}
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_W)
            .max_h(Size::MODAL_H)
            .child(kit::modal_head(Icon::Tool, t(cx, "devtools.title"), cx))
            .child(
                div()
                    .id("devtools-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(Space::X3L)
                    .flex()
                    .flex_col()
                    .gap(Space::XL)
                    .child(tabs)
                    .children(self.mode_toggle(cx))
                    .child(kit::field_box(cx).child(div().flex_1().min_w_0().child(self.input.clone())))
                    .child(self.output(cx))
                    .child(kit::caption(t(cx, "devtools.keys"), cx)),
            )
            .child(foot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(tool: Tool, s: &str, decode: bool) -> Out {
        outputs(tool, s, decode, 1_700_000_000, &TimeZone::UTC, &mut Rng::new(7))
    }

    #[test]
    fn every_tool_produces_rows_or_a_keyed_error() {
        assert_eq!(run(Tool::Base64, "", false), Out::Empty);
        assert_eq!(run(Tool::Base64, "hi", false), Out::Rows(vec![("devtools.b64.std", "aGk=".into()), ("devtools.b64.url", "aGk".into())]));
        assert_eq!(run(Tool::Base64, "aGk=", true), Out::Rows(vec![("devtools.out.text", "hi".into())]));
        assert_eq!(run(Tool::Base64, "@@@", true), Out::Error("devtools.b64.invalid"));
        assert_eq!(run(Tool::Url, "a b", false), Out::Rows(vec![("devtools.out.encoded", "a%20b".into())]));
        assert_eq!(run(Tool::Jwt, "nope", false), Out::Error("devtools.jwt.invalid"));
        let Out::Rows(c) = run(Tool::Count, "a b\nc", false) else { panic!() };
        assert_eq!(c[1], ("devtools.count.words", "3".into()));
        let Out::Rows(u) = run(Tool::Uuid, "3", true) else { panic!() };
        assert_eq!(u[0].1.lines().count(), 3);
        let Out::Rows(tm) = run(Tool::Time, "", false) else { panic!() };
        assert_eq!(tm[0].1, "1700000000");
    }
}
