use super::accounts_setup::{Note, Section};
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, FieldSize, TextInput, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::parts::SettingsPage as Page;
use crate::vm::setup_tele_routes::{self as tr, Chat};
use crate::vm::setup_telegram as tele;
use crate::vm::status::Status;
use gpui::{AppContext, Context, Div, Entity, PathPromptOptions, SharedString, div, prelude::*};
use serde_json::Value;

pub struct TeleRoutes {
    pub(super) project: Option<String>,
    pub(super) link: Entity<TextInput>,
    pub(super) tpl_label: Entity<TextInput>,
    pub(super) tpl_text: Entity<TextInput>,
    pub(super) chats: Option<Vec<Chat>>,
}

fn input(placeholder: &str, name: &'static str, cx: &mut Context<SettingsView>) -> Entity<TextInput> {
    cx.new(|cx| TextInput::new(t(cx, placeholder), None, cx).named(name).framed(FieldSize::Md))
}

impl TeleRoutes {
    pub fn new(cx: &mut Context<SettingsView>) -> TeleRoutes {
        TeleRoutes {
            project: None,
            link: input("w9.tele.route.linkHint", "w9-tele-link", cx),
            tpl_label: input("w9.tele.tpl.labelHint", "w9-tele-tpl-label", cx),
            tpl_text: input("w9.tele.tpl.textHint", "w9-tele-tpl-text", cx),
            chats: None,
        }
    }
}

fn row(i: usize, cx: &mut Context<SettingsView>) -> Div {
    div().flex().flex_wrap().items_center().gap(Space::MD).min_h(Page::ROW_MIN_H).py(Page::ROW_PAD_Y).when(i > 0, |d| d.border_t_1().border_color(theme(cx).line))
}

impl SettingsView {
    pub fn tele_routes(&self) -> &TeleRoutes {
        &self.tele_routes
    }

    fn tele_state(&self) -> Value {
        self.value(tele::STATE).cloned().unwrap_or_default()
    }

    fn local_note(&mut self, key: &'static str, cx: &mut Context<Self>) {
        self.set_note(Section::Telegram, Some(Note { key, ok: false, detail: None }));
        cx.notify();
    }

    pub fn set_route_project(&mut self, dir: Option<String>, cx: &mut Context<Self>) {
        self.tele_routes.project = dir.filter(|d| !d.trim().is_empty());
        cx.notify();
    }

    pub fn pick_route_project(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some(t(cx, "w9.tele.route.pick")) });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut dirs))) = answer.await else { return };
            let dir = dirs.pop().map(|d| d.to_string_lossy().into_owned());
            let _ = this.update(cx, |v, cx| v.set_route_project(dir, cx));
        })
        .detach();
    }

    pub fn add_route(&mut self, cx: &mut Context<Self>) {
        let link = self.tele_routes.link.read(cx).text().to_owned();
        let args = match tr::route_args(self.tele_routes.project.as_deref().unwrap_or(""), &link) {
            Ok(a) => a,
            Err(k) => return self.local_note(k, cx),
        };
        self.setup_call(
            Section::Telegram,
            tr::ROUTE_SET,
            args,
            None,
            |this, v, cx| {
                this.store_tele(v, cx);
                this.tele_routes.link.update(cx, |i, cx| i.clear(cx));
                this.tele_routes.project = None;
                this.ok_note(Section::Telegram, "w9.tele.route.added");
            },
            cx,
        );
    }

    pub fn remove_route(&mut self, project: &str, cx: &mut Context<Self>) {
        self.setup_call(Section::Telegram, tr::ROUTE_REMOVE, tr::remove_args(project), None, |this, v, cx| this.store_tele(v, cx), cx);
    }

    pub fn find_groups(&mut self, cx: &mut Context<Self>) {
        self.setup_call(Section::Telegram, tr::DISCOVER, vec![Value::Bool(false)], None, |this, v, _| this.tele_routes.chats = Some(tr::forum_chats(v)), cx);
    }

    pub fn create_topic(&mut self, chat: &str, cx: &mut Context<Self>) {
        let args = match tr::topic_args(chat, self.tele_routes.project.as_deref().unwrap_or("")) {
            Ok(a) => a,
            Err(k) => return self.local_note(k, cx),
        };
        self.setup_call(
            Section::Telegram,
            tr::CREATE_TOPIC,
            args,
            None,
            |this, v, cx| {
                this.store_tele(v, cx);
                this.tele_routes.project = None;
                this.ok_note(Section::Telegram, "w9.tele.route.topicMade");
            },
            cx,
        );
    }

    pub fn add_template(&mut self, cx: &mut Context<Self>) {
        let label = self.tele_routes.tpl_label.read(cx).text().to_owned();
        let text = self.tele_routes.tpl_text.read(cx).text().to_owned();
        let args = match tr::template_add(&tr::templates(&self.tele_state()), &label, &text) {
            Ok(a) => a,
            Err(k) => return self.local_note(k, cx),
        };
        self.setup_call(
            Section::Telegram,
            tele::SET,
            args,
            None,
            |this, v, cx| {
                this.store_tele(v, cx);
                this.tele_routes.tpl_label.update(cx, |i, cx| i.clear(cx));
                this.tele_routes.tpl_text.update(cx, |i, cx| i.clear(cx));
            },
            cx,
        );
    }

    pub fn remove_template(&mut self, id: &str, cx: &mut Context<Self>) {
        let args = tr::template_remove(&tr::templates(&self.tele_state()), id);
        self.setup_call(Section::Telegram, tele::SET, args, None, |this, v, cx| this.store_tele(v, cx), cx);
    }

    fn route_rows(&self, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Telegram);
        let general = t(cx, "w9.tele.route.general").to_string();
        let list = tr::routes(&self.tele_state(), &general);
        let mut col = div().flex().flex_col();
        if list.is_empty() {
            return col.child(div().py(Space::SM).child(kit::caption(t(cx, "w9.tele.route.empty"), cx)));
        }
        for (i, r) in list.iter().enumerate() {
            let project = r.project.clone();
            let (st, key) = if r.broken { (Status::Error, "w9.tele.route.broken") } else { (Status::Done, "w9.tele.route.ok") };
            let mut meta = r.place.clone();
            if let Some(e) = &r.error {
                meta = format!("{meta}, {e}");
            }
            col = col.child(
                row(i, cx)
                    .child(div().flex_1().min_w_0().flex().flex_col().child(kit::truncate(SharedString::from(r.label.clone()))).child(kit::caption(SharedString::from(meta), cx)))
                    .child(kit::status_label(st, t(cx, key), cx))
                    .child(kit::button(("w9-tele-route-del", i), Some(Icon::Trash), t(cx, "w9.tele.route.remove"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(move |this, _, _, cx| this.remove_route(&project, cx)))),
            );
        }
        col
    }

    fn route_form(&self, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Telegram);
        let picked = self.tele_routes.project.clone();
        let label = picked.clone().map_or_else(|| t(cx, "w9.tele.route.noProject"), SharedString::from);
        let pick = kit::button("w9-tele-route-pick", Some(Icon::FolderOpen), t(cx, "w9.tele.route.pick"), ButtonKind::Secondary, idle, cx).on_click(cx.listener(|this, _, _, cx| this.pick_route_project(cx)));
        let add = kit::button("w9-tele-route-add", Some(Icon::Link), t(cx, "w9.tele.route.add"), ButtonKind::Primary, idle && picked.is_some(), cx).on_click(cx.listener(|this, _, _, cx| this.add_route(cx)));
        let find = kit::button("w9-tele-route-find", Some(Icon::Search), t(cx, "w9.tele.route.find"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(|this, _, _, cx| this.find_groups(cx)));
        let mut col = div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .py(Space::SM)
            .child(div().flex().items_center().gap(Space::MD).child(div().flex_1().min_w_0().child(kit::mono(label, Tone::Secondary, cx))).child(pick))
            .child(div().flex().items_center().gap(Space::MD).child(div().flex_1().min_w_0().child(self.tele_routes.link.clone())).child(add))
            .child(div().flex().items_center().gap(Space::MD).child(div().flex_1().child(kit::caption(t(cx, "w9.tele.route.topicHint"), cx))).child(find));
        if let Some(chats) = &self.tele_routes.chats {
            if chats.is_empty() {
                col = col.child(kit::caption(t(cx, "w9.tele.route.noGroups"), cx));
            }
            let mut chips = div().flex().flex_wrap().gap(Space::SM);
            for (i, c) in chats.iter().enumerate() {
                let id = c.id.clone();
                let enabled = idle && c.ready && picked.is_some();
                chips = chips.child(kit::button(("w9-tele-topic", i), Some(Icon::Plus), SharedString::from(c.title.clone()), ButtonKind::Secondary, enabled, cx).on_click(cx.listener(move |this, _, _, cx| this.create_topic(&id, cx))));
            }
            col = col.child(chips);
            if chats.iter().any(|c| !c.ready) {
                col = col.child(kit::caption(t(cx, "w9.tele.route.needRights"), cx));
            }
        }
        col
    }

    fn template_rows(&self, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Telegram);
        let list = tr::templates(&self.tele_state());
        let mut col = div().flex().flex_col().child(div().pt(Space::MD).child(kit::body(t(cx, "w9.tele.tpl.title"), cx))).child(kit::caption(t(cx, "w9.tele.tpl.hint"), cx));
        for (i, tp) in list.iter().enumerate() {
            let id = tp.id.clone();
            col = col.child(
                row(i, cx)
                    .child(div().flex_1().min_w_0().flex().flex_col().child(kit::truncate(SharedString::from(tp.label.clone()))).child(kit::caption(SharedString::from(tp.text.replace('\n', " ")), cx)))
                    .child(kit::button(("w9-tele-tpl-del", i), Some(Icon::Trash), t(cx, "w9.tele.tpl.remove"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(move |this, _, _, cx| this.remove_template(&id, cx)))),
            );
        }
        let add = kit::button("w9-tele-tpl-add", Some(Icon::Plus), t(cx, "w9.tele.tpl.add"), ButtonKind::Secondary, idle && list.len() < tr::TEMPLATES_MAX, cx).on_click(cx.listener(|this, _, _, cx| this.add_template(cx)));
        col.child(div().py(Space::SM).child(self.tele_routes.tpl_label.clone()))
            .child(div().flex().items_center().gap(Space::MD).child(div().flex_1().min_w_0().child(self.tele_routes.tpl_text.clone())).child(add))
    }

    pub(super) fn telegram_routes(&self, cx: &mut Context<Self>) -> Option<Div> {
        let tv = self.tele();
        if !tv.configured {
            return None;
        }
        let col = div()
            .flex()
            .flex_col()
            .py(Space::SM)
            .child(kit::body(t(cx, "w9.tele.route.title"), cx))
            .child(kit::caption(t(cx, "w9.tele.route.hint"), cx))
            .child(self.route_rows(cx))
            .child(self.route_form(cx))
            .child(self.template_rows(cx));
        Some(col)
    }
}

#[cfg(test)]
#[path = "telegram_routes_flows.rs"]
mod flows;
