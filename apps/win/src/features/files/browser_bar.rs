use super::view::{FilesView, Viewer};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::parts::Editor;
use crate::ui::tokens::{Space, Type};
use crate::vm::browsers::{Browser, BrowserHub};
use crate::vm::channels::request;
use crate::vm::file_view::ext_of;
use crate::vm::status::Status;
use gpui::{AnyElement, AppContext, Context, SharedString, div, prelude::*};
use serde_json::{Value, json};

#[derive(Default)]
pub(super) struct BrowserBar {
    list: Vec<Browser>,
    loaded: bool,
    note: Option<&'static str>,
    token: u64,
}

pub fn is_html(path: &str) -> bool {
    matches!(ext_of(path).as_str(), "html" | "htm")
}

impl FilesView {
    pub fn browser_names(&self) -> Vec<String> {
        self.browsers.list.iter().map(|b| b.name.clone()).collect()
    }

    pub fn browser_note(&self) -> Option<&'static str> {
        self.browsers.note
    }

    pub(super) fn browsers_file_changed(&mut self, path: &str, cx: &mut Context<Self>) {
        self.browsers.token += 1;
        self.browsers.note = None;
        if is_html(path) && !self.browsers.loaded {
            self.load_browsers(cx);
        }
    }

    fn load_browsers(&mut self, cx: &mut Context<Self>) {
        let Some(BrowserHub(host)) = cx.try_global::<BrowserHub>().cloned() else { return };
        self.browsers.loaded = true;
        let task = cx.background_spawn(async move { host.list() });
        cx.spawn(async move |this, cx| {
            let list = task.await;
            let _ = this.update(cx, |v, cx| {
                v.browsers.list = list;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_in_browser(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(path) = self.open.clone() else { return };
        self.browsers.token += 1;
        self.browsers.note = None;
        let (mine, id, this) = (self.browsers.token, id.to_owned(), cx.weak_entity());
        self.save_then(
            Box::new(move |saved, cx| {
                cx.defer(move |cx| {
                    let _ = this.update(cx, |v, cx| {
                        if saved && v.browsers.token == mine {
                            v.ask_page(mine, path, id, cx);
                        }
                        cx.notify();
                    });
                });
            }),
            cx,
        );
        cx.notify();
    }

    fn ask_page(&mut self, mine: u64, path: String, id: String, cx: &mut Context<Self>) {
        request(cx, "ccm:preview-url", vec![json!(path), json!(self.root())], move |v: &mut FilesView, reply, cx| {
            if v.browsers.token != mine {
                return;
            }
            match reply.ok().as_ref().and_then(|r| r.get("url")).and_then(Value::as_str) {
                Some(url) => v.start_browser(mine, id, url.to_owned(), cx),
                None => v.browsers.note = Some("files.browser.denied"),
            }
            cx.notify();
        });
    }

    fn start_browser(&mut self, mine: u64, id: String, url: String, cx: &mut Context<Self>) {
        let Some(BrowserHub(host)) = cx.try_global::<BrowserHub>().cloned() else { return };
        let task = cx.background_spawn(async move { host.open(&id, &url) });
        cx.spawn(async move |this, cx| {
            let started = task.await;
            let _ = this.update(cx, |v, cx| {
                if !started && v.browsers.token == mine {
                    v.browsers.note = Some("files.browser.failed");
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn browser_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let html = self.viewer == Viewer::Text && self.open.as_deref().is_some_and(is_html);
        if !html || self.browsers.list.is_empty() {
            return None;
        }
        let buttons: Vec<AnyElement> = self
            .browsers
            .list
            .iter()
            .enumerate()
            .map(|(ix, b)| {
                let (id, name) = (b.id.clone(), SharedString::from(b.name.clone()));
                kit::image_button(("files-browser", ix), b.icon.clone(), Icon::Globe, name.clone(), cx)
                    .debug_selector(move || format!("files-browser-{ix}"))
                    .tooltip(kit::tip(name))
                    .on_click(cx.listener(move |this, _, _, cx| this.open_in_browser(&id, cx)))
                    .into_any_element()
            })
            .collect();
        let bar = kit::popover(cx).debug_selector(|| "files-browser-bar".into()).flex_row().gap(Space::XS).occlude().children(buttons);
        let note = self.browsers.note.map(|key| {
            let tone = Tone::Status(Status::Error);
            kit::popover(cx)
                .debug_selector(|| "files-browser-note".into())
                .flex_row()
                .items_center()
                .gap(Space::SM)
                .px(Space::MD)
                .occlude()
                .child(kit::icon(Icon::Error, tone, cx))
                .child(kit::text(t(cx, key), Type::SM, tone, cx))
        });
        let place = div().absolute().top(Space::MD).right(Editor::SCROLLBAR + Space::SM).flex().flex_col().items_end().gap(Space::SM);
        Some(place.child(bar).children(note).into_any_element())
    }
}
