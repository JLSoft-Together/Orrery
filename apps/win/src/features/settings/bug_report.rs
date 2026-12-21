use super::view::SettingsView;
use crate::ui::i18n::{I18n, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Button, ButtonKind, Dialog, DialogSize, Tone};
use crate::ui::tokens::Space;
use crate::vm::bug_report::{self, BugError, Info, Preview, Saved};
use crate::vm::channels;
use core_vm::settings::bug_report::format_bytes;
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*};
use ui_base::i18n::Locale;

#[derive(Default)]
pub struct Bug {
    pub(super) loading: bool,
    pub(super) saving: bool,
    pub(super) preview: Option<Preview>,
    pub(super) page: String,
    pub(super) dumps: bool,
    pub(super) failure: Option<&'static str>,
    pub(super) saved: Option<Saved>,
}

fn platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    }
}

impl SettingsView {
    pub fn bug_open(&self) -> bool {
        self.bug.preview.is_some()
    }

    pub fn bug_preview(&self) -> Option<&Preview> {
        self.bug.preview.as_ref()
    }

    pub fn bug_saved(&self) -> Option<&Saved> {
        self.bug.saved.as_ref()
    }

    pub fn bug_failure(&self) -> Option<&'static str> {
        self.bug.failure
    }

    pub fn bug_page(&self) -> &str {
        &self.bug.page
    }

    pub fn bug_dumps(&self) -> bool {
        self.bug.dumps
    }

    pub fn open_bug(&mut self, cx: &mut Context<Self>) {
        if self.bug.loading || self.bug.saving {
            return;
        }
        self.bug.loading = true;
        self.bug.failure = None;
        self.bug.saved = None;
        let vi = cx.global::<I18n>().locale() == Locale::Vi;
        let info = Info {
            version: self.about.version.clone(),
            build: self.about.build.clone(),
            os: std::env::consts::OS.to_owned(),
            locale: if vi { "vi" } else { "en" }.to_owned(),
            prefs_dir: self.about.prefs_dir.clone(),
        };
        let home = dirs::home_dir().map(|h| h.to_string_lossy().into_owned()).unwrap_or_default();
        self.bug.page = bug_report::diagnostics(&info, &home, platform());
        cx.notify();
        channels::request(cx, bug_report::PREVIEW, Vec::new(), |this, r, cx| {
            this.bug.loading = false;
            match r.map(|v| bug_report::parse_preview(&v)) {
                Ok(Ok(p)) => {
                    this.bug.dumps = false;
                    this.bug.preview = Some(p);
                }
                Ok(Err(e)) => this.bug.failure = e.key(),
                Err(e) => this.error = Some(e),
            }
            cx.notify();
        });
    }

    pub fn close_bug(&mut self, cx: &mut Context<Self>) {
        if self.bug.saving {
            return;
        }
        self.bug.preview = None;
        cx.notify();
    }

    pub fn toggle_bug_dumps(&mut self, cx: &mut Context<Self>) {
        self.bug.dumps = !self.bug.dumps;
        cx.notify();
    }

    pub fn save_bug(&mut self, cx: &mut Context<Self>) {
        if self.bug.saving || self.bug.preview.is_none() {
            return;
        }
        self.bug.saving = true;
        self.bug.failure = None;
        cx.notify();
        let args = bug_report::save_args(&self.bug.page, self.bug.dumps);
        channels::request(cx, bug_report::SAVE, args, |this, r, cx| {
            this.bug.saving = false;
            match r.map(|v| bug_report::parse_saved(&v)) {
                Ok(Ok(s)) => {
                    this.bug.saved = Some(s);
                    this.bug.preview = None;
                }
                Ok(Err(BugError::Cancelled)) => {}
                Ok(Err(e)) => this.bug.failure = e.key(),
                Err(e) => this.error = Some(e),
            }
            cx.notify();
        });
    }

    pub(super) fn bug_row(&self, cx: &mut Context<Self>) -> Div {
        let go = kit::button("settings-bug-report", Some(Icon::Download), t(cx, "w6.bug.create"), ButtonKind::Secondary, !(self.bug.loading || self.bug.saving), cx).on_click(cx.listener(|this, _, _, cx| this.open_bug(cx)));
        let mut col = div().flex().flex_col().gap(Space::SM).child(kit::setting_row(t(cx, "w6.bug.title"), Some(t(cx, "w6.bug.hint")), go, cx));
        if let Some(key) = self.bug.failure {
            col = col.child(kit::notice(t(cx, key), cx));
        }
        if let Some(s) = &self.bug.saved {
            let mut text = t_args(cx, "w6.bug.saved", &[("path", s.path.clone()), ("files", s.files.to_string())]).to_string();
            if s.cut + s.skipped > 0 {
                text = format!("{text} {}", t_args(cx, "w6.bug.trimmed", &[("cut", s.cut.to_string()), ("skipped", s.skipped.to_string())]));
            }
            col = col.child(kit::notice(SharedString::from(text), cx));
        }
        col
    }

    pub(super) fn bug_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.bug.preview.clone()?;
        let vi = cx.global::<I18n>().locale() == Locale::Vi;
        let locale = if vi { "vi" } else { "en" };
        let dumps = self.bug.dumps;
        let mut body = div().flex().flex_col().gap(Space::MD).child(kit::body(t(cx, "w6.bug.explain"), cx));
        for g in p.groups().into_iter().filter(|g| dumps || g.kind != "dump") {
            let label = t_args(cx, &format!("w6.bug.kind.{}", g.kind), &[("count", g.items.len().to_string())]);
            body = body.child(kit::setting_row(label, None, kit::mono(SharedString::from(format_bytes(g.bytes, locale)), Tone::Secondary, cx), cx));
        }
        body = body.child(kit::setting_row(t(cx, "w6.bug.total"), None, kit::mono(SharedString::from(format_bytes(p.total(dumps), locale)), Tone::Primary, cx), cx));
        if p.over(dumps) {
            body = body.child(kit::notice(t_args(cx, "w6.bug.over", &[("limit", format_bytes(p.limit, locale))]), cx));
        }
        if p.items.iter().any(|i| i.kind == "dump") {
            let on = dumps;
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .child(kit::checkbox("bug-dumps", on, true, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_bug_dumps(cx))))
                    .child(kit::body(t(cx, "w6.bug.dumps"), cx)),
            );
        }
        body = body.child(kit::caption(t(cx, "w6.bug.masked"), cx)).child(kit::code_block(SharedString::from(self.bug.page.clone()), cx));
        if let Some(key) = self.bug.failure {
            body = body.child(kit::notice(t(cx, key), cx));
        }
        let saving = self.bug.saving;
        let (a, b, c) = (cx.entity(), cx.entity(), cx.entity());
        let cancel = Button::new("bug-cancel", t(cx, "w6.bug.cancel")).kind(ButtonKind::Secondary).disabled(saving).on_click(move |_, cx| a.update(cx, |v, cx| v.close_bug(cx)));
        let save = Button::new("bug-save", t(cx, "w6.bug.save")).kind(ButtonKind::Primary).disabled(saving).on_click(move |_, cx| b.update(cx, |v, cx| v.save_bug(cx)));
        let footer = div().flex().items_center().gap(Space::MD).child(cancel).child(save);
        let d = Dialog::new("bug-report", Icon::Download, t(cx, "w6.bug.dialogTitle"), body, footer).size(DialogSize::Md).busy(saving).on_close(move |_, cx| c.update(cx, |v, cx| v.close_bug(cx)));
        Some(d.into_any_element())
    }
}
