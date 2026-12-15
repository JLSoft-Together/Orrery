use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Dismiss, InputEvent, TextInput, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::{self, Load};
use crate::vm::fold::{fold, matches};
use crate::vm::prompts::{Prompt, VarContext, expand_vars, looks_secret, parse_list, scope_matches};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub enum PickerEvent {
    Insert(String),
}

pub struct PromptPickerView {
    input: Entity<TextInput>,
    query: String,
    prompts: Load<Vec<Prompt>>,
    vars: VarContext,
    selected: usize,
    missing: Vec<String>,
    _sub: Subscription,
}

impl EventEmitter<Dismiss> for PromptPickerView {}
impl EventEmitter<PickerEvent> for PromptPickerView {}

impl Focusable for PromptPickerView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

pub fn visible(prompts: &[Prompt], query: &str, cwd: Option<&str>) -> Vec<usize> {
    let q = fold(query.trim());
    prompts.iter().enumerate().filter(|(_, p)| scope_matches(&p.scope, cwd) && matches(&q, &fold(&format!("{} {}", p.title, p.body)))).map(|(i, _)| i).collect()
}

impl PromptPickerView {
    pub fn new(vars: VarContext, cx: &mut Context<Self>) -> PromptPickerView {
        let input = cx.new(|cx| TextInput::new(t(cx, "prompts.search"), Some(Icon::Search), cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => {
                this.query = q.clone();
                this.selected = 0;
                cx.notify();
            }
        });
        let mut v = PromptPickerView { input, query: String::new(), prompts: Load::Loading, vars, selected: 0, missing: Vec::new(), _sub: sub };
        channels::request(cx, "ccm:prompts-get", Vec::new(), |this, r, cx| {
            this.prompts = Load::from_reply(r, parse_list);
            cx.notify();
        });
        v.selected = 0;
        v
    }

    pub fn rows(&self) -> Vec<usize> {
        self.prompts.ready().map(|p| visible(p, &self.query, self.vars.cwd.as_deref())).unwrap_or_default()
    }

    pub fn pick(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(p) = self.prompts.ready().and_then(|ps| ps.get(ix)) else { return };
        let (text, missing) = expand_vars(&p.body, &self.vars);
        self.missing = missing;
        cx.emit(PickerEvent::Insert(text));
        cx.emit(Dismiss);
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let rows = self.rows();
        let n = rows.len();
        match ev.keystroke.key.as_str() {
            "escape" => cx.emit(Dismiss),
            "down" if n > 0 => self.selected = (self.selected + 1) % n,
            "up" if n > 0 => self.selected = (self.selected + n - 1) % n,
            "enter" => {
                if let Some(ix) = rows.get(self.selected) {
                    self.pick(*ix, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Render for PromptPickerView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div().id("prompt-list").max_h(Size::PALETTE_LIST).overflow_y_scroll().flex().flex_col();
        match &self.prompts {
            Load::Failed(e) => list = list.child(kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)),
            Load::Loading | Load::Idle => list = list.child(kit::shimmer(3, cx)),
            Load::Ready(ps) => {
                let rows = visible(ps, &self.query, self.vars.cwd.as_deref());
                if rows.is_empty() {
                    list = list.child(kit::caption(t(cx, if ps.is_empty() { "prompts.none" } else { "palette.empty" }), cx).p(Space::MD));
                }
                for (pos, ix) in rows.into_iter().enumerate() {
                    let p = &ps[ix];
                    let preview: String = p.body.chars().take(90).collect();
                    list = list.child(
                        kit::menu_item(("prompt-row", ix), pos == self.selected, cx)
                            .child(kit::icon(Icon::Prompt, Tone::Secondary, cx))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(kit::truncate(SharedString::from(p.title.clone())))
                                    .child(kit::caption(SharedString::from(preview), cx)),
                            )
                            .when(looks_secret(&p.body), |r| r.child(kit::tag(t(cx, "prompts.desktopOnly"), cx)))
                            .on_click(cx.listener(move |this, _, _, cx| this.pick(ix, cx))),
                    );
                }
            }
        }
        kit::popover(cx)
            .id("prompt-picker")
            .key_context("PromptPicker")
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::PALETTE_W)
            .child(div().px(Space::MD).child(self.input.clone()))
            .child(kit::rule(cx).my(Space::XS))
            .child(list)
            .child(kit::caption(t(cx, "prompts.hint"), cx).p(Space::MD))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(title: &str, body: &str, scope: &str) -> Prompt {
        Prompt { id: title.into(), title: title.into(), body: body.into(), scope: scope.into(), updated_at: 0 }
    }

    #[test]
    fn filters_by_folded_text_and_project_scope() {
        let ps = vec![p("Đăng nhập", "fix login", "all"), p("Review", "review {branch}", "/w/app"), p("Other", "x", "/w/other")];
        assert_eq!(visible(&ps, "dang", Some("/w/app")), vec![0]);
        assert_eq!(visible(&ps, "", Some("/w/app/src")), vec![0, 1]);
        assert_eq!(visible(&ps, "", None), vec![0]);
    }
}
