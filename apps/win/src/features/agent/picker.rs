use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::ButtonKind;
use crate::ui::kit::{self, Dismiss, InputEvent, TextInput, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::{self, Load};
use crate::vm::fold::{fold, matches};
use crate::vm::prompt_io::{DupMode, ImportPlan, ops, plan};
use crate::vm::prompts::{Prompt, VarContext, expand_vars, export_text, looks_secret, parse_import, parse_list, scope_matches};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub enum PickerEvent {
    Insert(String),
    New,
}

pub struct PromptPickerView {
    input: Entity<TextInput>,
    query: String,
    prompts: Load<Vec<Prompt>>,
    vars: VarContext,
    selected: usize,
    missing: Vec<String>,
    pending: Option<ImportPlan>,
    note: Option<SharedString>,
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
        let mut v = PromptPickerView { input, query: String::new(), prompts: Load::Loading, vars, selected: 0, missing: Vec::new(), pending: None, note: None, _sub: sub };
        v.reload(cx);
        v
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        channels::request(cx, "ccm:prompts-get", Vec::new(), |this, r, cx| {
            this.prompts = Load::from_reply(r, parse_list);
            cx.notify();
        });
    }

    pub fn pending(&self) -> Option<&ImportPlan> {
        self.pending.as_ref()
    }

    pub fn note(&self) -> Option<&SharedString> {
        self.note.as_ref()
    }

    pub fn import(&mut self, cx: &mut Context<Self>) {
        self.note = None;
        channels::request(cx, "ccm:prompts-import", Vec::new(), |this, r, cx| {
            let have = this.prompts.ready().cloned().unwrap_or_default();
            match r {
                Ok(v) if v.get("ok") == Some(&serde_json::Value::Bool(true)) => match parse_import(v.get("data").unwrap_or(&serde_json::Value::Null)) {
                    Some((drafts, skipped)) => {
                        let p = plan(&have, drafts, skipped);
                        if p.dups > 0 {
                            this.pending = Some(p);
                        } else {
                            this.apply(p, DupMode::Both, cx);
                        }
                    }
                    None => this.note = Some(t(cx, "prompts.importInvalid")),
                },
                Ok(v) => this.note = Some(t_args(cx, "prompts.ioFailed", &[("error", v.get("error").and_then(|e| e.as_str()).unwrap_or("failed").to_owned())])),
                Err(e) => this.note = Some(t_args(cx, e.key(), &[("detail", e.detail())])),
            }
            cx.notify();
        });
    }

    pub fn apply(&mut self, p: ImportPlan, mode: DupMode, cx: &mut Context<Self>) {
        let have = self.prompts.ready().cloned().unwrap_or_default();
        let list = ops(&have, &p, mode);
        self.pending = None;
        let hub = channels::hub(cx);
        let n = p.drafts.len();
        let task = cx.background_spawn(async move { list.iter().filter(|op| hub.call("ccm:prompts-set", &[(*op).clone()]).is_ok()).count() });
        cx.spawn(async move |this, cx| {
            let _ = task.await;
            let _ = this.update(cx, |v, cx| {
                v.note = Some(t_args(cx, "prompts.imported", &[("count", n.to_string())]));
                v.reload(cx);
            });
        })
        .detach();
        cx.notify();
    }

    pub fn resolve(&mut self, mode: DupMode, cx: &mut Context<Self>) {
        if let Some(p) = self.pending.take() {
            self.apply(p, mode, cx);
        }
    }

    pub fn export(&mut self, cx: &mut Context<Self>) {
        let Some(items) = self.prompts.ready().cloned() else { return };
        let text = export_text(&items, &jiff::Timestamp::now().to_string());
        channels::request(cx, "ccm:prompts-export", vec![serde_json::Value::String(text)], |this, r, cx| {
            this.note = Some(match r {
                Ok(v) if v.get("ok") == Some(&serde_json::Value::Bool(true)) => {
                    t_args(cx, "prompts.exported", &[("count", v.get("count").and_then(|c| c.as_u64()).unwrap_or(0).to_string())])
                }
                Ok(v) => t_args(cx, "prompts.ioFailed", &[("error", v.get("error").and_then(|e| e.as_str()).unwrap_or("failed").to_owned())]),
                Err(e) => t_args(cx, e.key(), &[("detail", e.detail())]),
            });
            cx.notify();
        });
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
            .children(self.io_bar(cx))
            .child(kit::caption(t(cx, "prompts.hint"), cx).p(Space::MD))
    }
}

impl PromptPickerView {
    fn io_bar(&self, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let mut out = Vec::new();
        if let Some(p) = &self.pending {
            let row = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(Space::SM)
                .px(Space::MD)
                .child(kit::caption(t_args(cx, "prompts.dups", &[("count", p.dups.to_string())]), cx))
                .child(
                    kit::button("prompt-dup-both", None, t(cx, "prompts.dupBoth"), ButtonKind::Secondary, true, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.resolve(DupMode::Both, cx))),
                )
                .child(
                    kit::button("prompt-dup-over", None, t(cx, "prompts.dupOverwrite"), ButtonKind::Secondary, true, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.resolve(DupMode::Overwrite, cx))),
                )
                .child(
                    kit::button("prompt-dup-skip", None, t(cx, "prompts.dupSkip"), ButtonKind::Primary, true, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.resolve(DupMode::Skip, cx))),
                );
            out.push(row.into_any_element());
        }
        if let Some(n) = &self.note {
            out.push(kit::notice(n.clone(), cx).mx(Space::MD).into_any_element());
        }
        let ready = self.prompts.ready().is_some();
        let bar = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::MD)
            .pt(Space::SM)
            .child(kit::button("prompt-import", Some(Icon::Download), t(cx, "prompts.import"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.import(cx))))
            .child(kit::button("prompt-export", Some(Icon::Upload), t(cx, "prompts.export"), ButtonKind::Ghost, ready, cx).on_click(cx.listener(|this, _, _, cx| this.export(cx))))
            .child(div().flex_1())
            .child(kit::button("prompt-new", Some(Icon::Plus), t(cx, "prompts.new"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| {
                cx.emit(PickerEvent::New);
                cx.emit(Dismiss);
            })));
        out.push(bar.into_any_element());
        out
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
