use super::extras::{DraftError, TemplateDraft, remove_template, save_template};
use super::view::{LaunchEvent, NewSessionView};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, InputEvent, TextArea, TextAreaEvent, TextInput, Tone};
use crate::ui::tokens::Space;
use crate::vm::launch::LaunchAgent;
use crate::vm::status::Status;
use core_vm::workspace::templates::template_args_preview;
use gpui::{AppContext, Context, Focusable, Entity, IntoElement, KeyDownEvent, SharedString, Subscription, Window, div, prelude::*};

pub struct FormState {
    pub(super) draft: TemplateDraft,
    pub(super) name: Entity<TextInput>,
    pub(super) model: Entity<TextInput>,
    pub(super) prompt: Entity<TextArea>,
    pub(super) error: Option<DraftError>,
    _subs: Vec<Subscription>,
}

impl FormState {
    pub fn draft(&self) -> &TemplateDraft {
        &self.draft
    }

    pub fn error(&self) -> Option<DraftError> {
        self.error
    }

    pub fn composing(&self, cx: &gpui::App) -> bool {
        self.name.read(cx).is_composing() || self.model.read(cx).is_composing() || self.prompt.read(cx).is_composing()
    }
}

fn now_ms() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

impl NewSessionView {
    pub fn form(&self) -> Option<&FormState> {
        self.form.as_ref()
    }

    pub fn open_form(&mut self, edit: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let draft = edit
            .and_then(|id| self.model.extras.templates.iter().find(|t| t.id == id))
            .map(TemplateDraft::from_template)
            .unwrap_or_else(|| TemplateDraft::blank(self.model.agent));
        let draft = if draft.agent == LaunchAgent::Shell { TemplateDraft::blank(LaunchAgent::Claude) } else { draft };
        let name = cx.new(|cx| TextInput::new(t(cx, "tpl.name.hint"), Some(Icon::Edit), cx));
        let model = cx.new(|cx| TextInput::new(t(cx, "tpl.model.hint"), None, cx));
        let prompt = cx.new(|cx| TextArea::new("tpl-prompt", t(cx, "tpl.prompt.hint"), cx).max_lines(6));
        name.update(cx, |i, cx| i.set_text(&draft.name, cx));
        model.update(cx, |i, cx| i.set_text(&draft.model, cx));
        prompt.update(cx, |i, cx| i.set_text(&draft.prompt, cx));
        let subs = vec![
            cx.subscribe(&name, |this, _, ev: &InputEvent, cx| {
                let InputEvent::Changed(v) = ev;
                this.edit_draft(cx, |d| v.clone_into(&mut d.name));
            }),
            cx.subscribe(&model, |this, _, ev: &InputEvent, cx| {
                let InputEvent::Changed(v) = ev;
                this.edit_draft(cx, |d| v.clone_into(&mut d.model));
            }),
            cx.subscribe(&prompt, |this, _, ev: &TextAreaEvent, cx| match ev {
                TextAreaEvent::Changed(v) => this.edit_draft(cx, |d| v.clone_into(&mut d.prompt)),
                TextAreaEvent::Submit => this.save_form(cx),
            }),
        ];
        let focus = name.focus_handle(cx);
        self.form = Some(FormState { draft, name, model, prompt, error: None, _subs: subs });
        window.focus(&focus, cx);
        cx.notify();
    }

    fn edit_draft(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut TemplateDraft)) {
        if let Some(form) = self.form.as_mut() {
            f(&mut form.draft);
            form.error = None;
            cx.notify();
        }
    }

    pub fn close_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.take().is_some() {
            window.focus(&self.focus.clone(), cx);
            cx.notify();
        }
    }

    pub fn save_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.form.as_mut() else { return };
        match save_template(&self.model.extras.templates, &form.draft, now_ms()) {
            Ok((list, id)) => {
                self.model.replace_templates(list.clone());
                self.model.set_agent(form.draft.agent);
                self.sel = None;
                self.model.set_template(Some(&id));
                self.form = None;
                cx.emit(LaunchEvent::Templates(list));
            }
            Err(e) => form.error = Some(e),
        }
        cx.notify();
    }

    pub fn delete_template(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.form.as_ref().and_then(|f| f.draft.id.clone()) else { return };
        let list = remove_template(&self.model.extras.templates, &id);
        self.model.replace_templates(list.clone());
        self.form = None;
        cx.emit(LaunchEvent::Templates(list));
        cx.notify();
    }

    pub(super) fn form_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.as_ref().is_some_and(|f| f.composing(cx)) {
            return;
        }
        match ev.keystroke.key.as_str() {
            "escape" => self.close_form(window, cx),
            "enter" => self.save_form(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    pub(super) fn form_body(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let form = self.form.as_ref()?;
        let d = &form.draft;
        let mut agents = div().flex().gap(Space::SM);
        for a in [LaunchAgent::Claude, LaunchAgent::Codex] {
            let on = d.agent == a;
            agents = agents.child(kit::filter_chip(SharedString::from(format!("tpl-agent-{}", a.id())), None, t(cx, a.key()), None, on, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.edit_draft(cx, |d| {
                    if d.agent != a {
                        d.toggle_agent();
                    }
                });
            })));
        }
        let perm = d.permission.clone().map_or_else(|| t(cx, "tpl.default"), SharedString::from);
        let mut options = div().flex().flex_wrap().items_center().gap(Space::SM).child(
            kit::filter_chip("tpl-permission", Some(Icon::Shield), perm, None, d.permission.is_some(), cx).on_click(cx.listener(|this, _, _, cx| this.edit_draft(cx, TemplateDraft::cycle_permission))),
        );
        if !d.effort_options().is_empty() {
            let eff = d.effort.clone().map_or_else(|| t(cx, "tpl.default"), SharedString::from);
            options = options.child(kit::filter_chip("tpl-effort", Some(Icon::Chart), eff, None, d.effort.is_some(), cx).on_click(cx.listener(|this, _, _, cx| this.edit_draft(cx, TemplateDraft::cycle_effort))));
        }
        let preview = d.build("preview").ok().map(|t| template_args_preview(&t)).unwrap_or_default();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(Space::XL)
            .child(kit::field_group(t(cx, "tpl.name"), kit::field_box(cx).child(div().flex_1().min_w_0().child(form.name.clone())), cx))
            .child(kit::field_group(t(cx, "launch.agent"), agents, cx))
            .child(kit::field_group(t(cx, "launch.model"), kit::field_box(cx).child(div().flex_1().min_w_0().child(form.model.clone())), cx))
            .child(kit::field_group(t(cx, "tpl.options"), options, cx))
            .child(kit::field_group(t(cx, "tpl.prompt"), kit::field_box(cx).child(div().flex_1().min_w_0().child(form.prompt.clone())), cx));
        if !preview.is_empty() {
            col = col.child(kit::caption(SharedString::from(preview), cx));
        }
        if let Some(e) = form.error {
            col = col.child(kit::status_label(Status::Error, t(cx, e.key()), cx));
        }
        Some(col.into_any_element())
    }

    pub(super) fn form_footer(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let form = self.form.as_ref()?;
        let mut row = div().flex().flex_none().gap(Space::MD);
        if form.draft.id.is_some() {
            row = row.child(kit::button("tpl-delete", Some(Icon::Trash), t(cx, "tpl.delete"), ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, _, cx| this.delete_template(cx))));
        }
        let row = row
            .child(kit::button("tpl-cancel", None, t(cx, "launch.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, window, cx| this.close_form(window, cx))))
            .child(kit::button("tpl-save", None, t(cx, "tpl.save"), ButtonKind::Primary, true, cx).child(kit::kbd("Enter", cx)).on_click(cx.listener(|this, _, _, cx| this.save_form(cx))));
        Some(div().flex().flex_1().items_center().justify_between().gap(Space::MD).child(kit::text(t(cx, "tpl.hint"), crate::ui::tokens::Type::SM, Tone::Tertiary, cx)).child(row).into_any_element())
    }
}
