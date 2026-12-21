use super::http::HttpTab;
use super::http_model::{HttpOutcome, HttpReply};
use super::render::size_label;
use super::view::FilesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::shell::Files;
use crate::ui::tokens::{Space, Type};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};

impl FilesView {
    pub(super) fn http_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.http.open || !self.http_supported() {
            return None;
        }
        let th = theme(cx).clone();
        let head = self.http_head(cx);
        let mut body = div().id("files-http-body").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(Space::XS).pb(Space::MD);
        let file = self.http.parsed.clone();
        match file.as_ref().filter(|f| !f.requests.is_empty()) {
            None => body = body.child(kit::caption(t(cx, "files.http.none"), cx).p(Space::MD)),
            Some(f) => {
                for (ix, r) in f.requests.iter().enumerate().take(200) {
                    body = body.child(self.http_row(ix, &r.method, r.name.clone().unwrap_or_else(|| r.url.clone()), cx));
                }
            }
        }
        if let Some((_, missing)) = self.http.warn.clone() {
            body = body.child(kit::notice(t_args(cx, "files.http.missing", &[("names", missing.join(", "))]), cx).mx(Space::MD));
        }
        if let Some((_, outcome)) = self.http.result.clone() {
            body = body.child(self.http_outcome_el(&outcome, cx));
        }
        Some(
            div()
                .id("files-http-panel")
                .debug_selector(|| "files-http-panel".into())
                .w(Files::HTTP_W)
                .h_full()
                .flex_none()
                .flex()
                .flex_col()
                .border_l_1()
                .border_color(th.line)
                .bg(th.surface)
                .child(head)
                .child(body)
                .into_any_element(),
        )
    }

    fn http_head(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut chips = div().flex().flex_wrap().items_center().gap(Space::XS);
        let current = self.http.env.clone();
        for (ix, name) in self.http_envs().into_iter().enumerate() {
            let on = current.as_deref() == Some(name.as_str());
            let pick = name.clone();
            chips = chips.child(kit::filter_chip(("files-http-env", ix), None, SharedString::from(name), None, on, cx).on_click(cx.listener(move |this, _, _, cx| this.set_http_env(Some(pick.clone()), cx))));
        }
        let reload = kit::icon_button("files-http-reload", Icon::Refresh, cx).tooltip(kit::tip(t(cx, "files.http.reloadEnv"))).on_click(cx.listener(|this, _, _, cx| this.reload_envs(cx)));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(Space::XS)
            .px(Space::MD)
            .py(Space::XS)
            .child(div().flex().items_center().gap(Space::MD).child(kit::strong(t(cx, "files.http.title"), Tone::Primary, cx).flex_1()).child(reload))
            .child(kit::caption(t(cx, "files.http.env"), cx))
            .child(chips)
            .into_any_element()
    }

    fn http_row(&self, ix: usize, method: &str, label: String, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.http_sending() == Some(ix);
        let (icon, key) = if busy { (Icon::Stop, "files.http.cancel") } else { (Icon::Play, "files.http.send") };
        let act = kit::icon_button(("files-http-send", ix), icon, cx).debug_selector(move || format!("files-http-send-{ix}")).tooltip(kit::tip(t(cx, key))).on_click(cx.listener(move |this, _, _, cx| {
            if this.http_sending() == Some(ix) {
                this.cancel_http(cx);
            } else {
                this.send_http(ix, cx);
            }
        }));
        kit::list_row(("files-http-req", ix), self.http.at == Some(ix), cx)
            .h(Files::FIND_HIT_H)
            .child(kit::mono(SharedString::from(method.to_owned()), Tone::Accent, cx).flex_none().w(Files::HTTP_METHOD_W))
            .child(kit::truncate(SharedString::from(label)).flex_1().min_w_0())
            .child(act)
            .into_any_element()
    }

    fn http_outcome_el(&self, outcome: &HttpOutcome, cx: &mut Context<Self>) -> AnyElement {
        match outcome {
            HttpOutcome::Failed(key) => kit::banner(Icon::Error, Status::Error, cx).mx(Space::MD).child(div().flex_1().min_w_0().child(t(cx, key))).into_any_element(),
            HttpOutcome::Reply(r) => self.http_reply(r, cx),
        }
    }

    fn http_reply(&self, r: &HttpReply, cx: &mut Context<Self>) -> AnyElement {
        let tone = r.tone();
        let icon = if tone == Status::Error { Icon::Error } else { Icon::Check };
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .px(Space::MD)
            .child(kit::icon(icon, Tone::Status(tone), cx))
            .child(kit::text(SharedString::from(format!("{} {}", r.status, r.status_text)), Type::SM, Tone::Status(tone), cx))
            .child(kit::caption(SharedString::from(format!("{} ms, {}", r.time_ms, size_label(r.size))), cx))
            .children(r.truncated.then(|| kit::caption(t(cx, "files.http.truncated"), cx)));
        let tabs = kit::segmented(cx)
            .child(kit::segment("files-http-t-body", t(cx, "files.http.body"), self.http.tab == HttpTab::Body, cx).on_click(cx.listener(|this, _, _, cx| this.set_http_tab(HttpTab::Body, cx))))
            .child(kit::segment("files-http-t-headers", t_args(cx, "files.http.headers", &[("n", r.headers.len().to_string())]), self.http.tab == HttpTab::Headers, cx).on_click(cx.listener(|this, _, _, cx| this.set_http_tab(HttpTab::Headers, cx))));
        let copy = kit::icon_button("files-http-copy", Icon::Copy, cx).tooltip(kit::tip(t(cx, "files.http.copy"))).on_click(cx.listener(|this, _, _, cx| this.copy_http_body(cx)));
        let content: AnyElement = match self.http.tab {
            HttpTab::Headers => {
                let mut col = div().flex().flex_col().gap(Space::XXS);
                for (k, v) in r.shown_headers() {
                    col = col.child(kit::mono(SharedString::from(format!("{k}: {v}")), Tone::Secondary, cx));
                }
                col.into_any_element()
            }
            HttpTab::Body if r.binary => kit::caption(t_args(cx, "files.http.binary", &[("size", size_label(r.size))]), cx).into_any_element(),
            HttpTab::Body => kit::code_block(SharedString::from(r.shown_body()), cx).into_any_element(),
        };
        div()
            .id("files-http-result")
            .debug_selector(|| "files-http-result".into())
            .flex()
            .flex_col()
            .gap(Space::XS)
            .child(head)
            .child(div().flex().items_center().gap(Space::MD).px(Space::MD).child(tabs).child(div().flex_1()).child(copy))
            .child(div().px(Space::MD).child(content))
            .into_any_element()
    }
}
