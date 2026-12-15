use super::data::{Then, card_of, state_line};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::channels::list_of;
use crate::vm::prefs::Prefs;
use crate::vm::prefs_store;
use gpui::{AnyElement, App, Context, Div, IntoElement, SharedString, div, prelude::*};
use serde_json::{Value, json};

pub fn pref_switch(id: &'static str, get: fn(&Prefs) -> bool, set: fn(&mut Prefs, bool), cx: &mut Context<SettingsView>) -> gpui::Stateful<Div> {
    let on = prefs_store::get(cx).clone();
    let on = get(&on);
    kit::switch(id, on, true, cx).on_click(move |_, _, cx: &mut App| {
        prefs_store::update(cx, |p| set(p, !on));
        cx.refresh_windows();
    })
}

pub fn prompt_rows(v: &Value) -> Vec<(String, String, String)> {
    list_of(v, "items")
        .iter()
        .filter_map(|i| {
            let id = i.get("id")?.as_str()?.to_owned();
            let title = i.get("title").and_then(Value::as_str).unwrap_or("").to_owned();
            let body = i.get("body").and_then(Value::as_str).unwrap_or("").to_owned();
            Some((id, title, body))
        })
        .collect()
}

impl SettingsView {
    fn prompts_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:prompts-get");
        let mut col = kit::section(t(cx, "set.workspace.prompts"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let rows = load.ready().map(prompt_rows).unwrap_or_default();
        let mut card = kit::card(None, cx).gap(Space::XXS);
        if rows.is_empty() {
            card = card.child(kit::caption(t(cx, "set.prompts.empty"), cx));
        }
        for (i, (id, title, body)) in rows.into_iter().enumerate() {
            let preview: String = body.chars().take(80).collect();
            card =
                card.child(
                    div()
                        .id(("set-prompt", i))
                        .flex()
                        .items_center()
                        .gap(Space::MD)
                        .min_h(crate::ui::tokens::Size::ROW)
                        .child(kit::icon(Icon::Prompt, Tone::Tertiary, cx))
                        .child(div().flex_1().min_w_0().flex().flex_col().child(kit::truncate(SharedString::from(title))).child(kit::caption(SharedString::from(preview), cx)))
                        .child(kit::icon_button(("set-prompt-del", i), Icon::Trash, cx).tooltip(kit::tip(t(cx, "set.prompts.delete"))).on_click(
                            cx.listener(move |this, _, _, cx| this.act("ccm:prompts-set", vec![json!({ "op": "delete", "id": id })], Then::Refetch("ccm:prompts-get"), cx)),
                        )),
                );
        }
        let add = div().flex().items_center().gap(Space::MD).child(div().flex_1().child(self.prompt_title.clone())).child(div().flex_1().child(self.prompt_body.clone())).child(
            kit::button("set-prompt-add", Some(Icon::Plus), t(cx, "set.prompts.add"), ButtonKind::Secondary, self.busy.is_none(), cx)
                .on_click(cx.listener(|this, _, _, cx| this.save_prompt(cx))),
        );
        col = col.child(card).child(add);
        self.flash_row("prompts", col, cx)
    }

    pub fn save_prompt(&mut self, cx: &mut Context<Self>) {
        let title = self.prompt_title.read(cx).text().trim().to_owned();
        let body = self.prompt_body.read(cx).text().trim().to_owned();
        if body.is_empty() {
            self.note = Some("set.prompts.needBody");
            cx.notify();
            return;
        }
        let title = if title.is_empty() { body.lines().next().unwrap_or_default().chars().take(60).collect() } else { title };
        self.prompt_title.update(cx, |i, cx| i.set_text("", cx));
        self.prompt_body.update(cx, |i, cx| i.set_text("", cx));
        self.act("ccm:prompts-set", vec![json!({ "op": "upsert", "item": { "title": title, "body": body } })], Then::Refetch("ccm:prompts-get"), cx);
    }

    pub(super) fn workspace_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let guard = self.flash_row(
            "secretGuard",
            kit::setting_row(
                t(cx, "set.workspace.secretGuard"),
                Some(t(cx, "set.workspace.secretGuardHint")),
                pref_switch("set-secret-guard", |p| p.secret_guard, |p, v| p.secret_guard = v, cx),
                cx,
            ),
            cx,
        );
        let queue = self.flash_row(
            "queueAuto",
            kit::setting_row(
                t(cx, "set.workspace.queueAuto"),
                Some(t(cx, "set.workspace.queueAutoHint")),
                pref_switch("set-queue-auto", |p| p.queue_auto, |p, v| p.queue_auto = v, cx),
                cx,
            ),
            cx,
        );
        let n = prefs_store::get(cx).queues.values().map(|q| q.len()).sum::<usize>();
        let queued = kit::caption(t_args(cx, "set.workspace.queued", &[("count", n.to_string())]), cx);
        div()
            .flex()
            .flex_col()
            .gap(Space::XXL)
            .child(kit::field_group(t(cx, "set.workspace.agent"), card_of(vec![guard, queue, queued], cx), cx))
            .child(self.prompts_card(cx))
            .into_any_element()
    }
}
