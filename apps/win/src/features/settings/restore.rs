use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Button, ButtonKind, Dialog, DialogSize, Tone};
use crate::ui::tokens::Space;
use crate::vm::channels;
use crate::vm::prefs_store;
use crate::vm::restore::{self, Preview, RestoreError};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*};

#[derive(Default)]
pub struct Restore {
    pub(super) picking: bool,
    pub(super) applying: bool,
    pub(super) preview: Option<Preview>,
    pub(super) selected: Vec<String>,
    pub(super) failure: Option<&'static str>,
    pub(super) relaunch: bool,
}

impl SettingsView {
    pub fn restore_open(&self) -> bool {
        self.restore.preview.is_some()
    }

    pub fn restore_preview(&self) -> Option<&Preview> {
        self.restore.preview.as_ref()
    }

    pub fn restore_selected(&self) -> &[String] {
        &self.restore.selected
    }

    pub fn restore_failure(&self) -> Option<&'static str> {
        self.restore.failure
    }

    pub fn restore_relaunch(&self) -> bool {
        self.restore.relaunch
    }

    pub fn note_key(&self) -> Option<&'static str> {
        self.note
    }

    pub fn start_restore(&mut self, cx: &mut Context<Self>) {
        if self.restore.picking || self.restore.applying {
            return;
        }
        self.restore.picking = true;
        self.restore.failure = None;
        self.restore.relaunch = false;
        self.error = None;
        cx.notify();
        channels::request(cx, restore::PICK, Vec::new(), |this, r, cx| {
            this.restore.picking = false;
            match r.map(|v| restore::parse_preview(&v)) {
                Ok(Ok(p)) => {
                    this.restore.selected = p.all_ids();
                    this.restore.preview = Some(p);
                }
                Ok(Err(e)) => this.restore.failure = e.key(),
                Err(e) => this.error = Some(e),
            }
            cx.notify();
        });
    }

    pub fn toggle_restore_section(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(p) = &self.restore.preview {
            self.restore.selected = p.toggled(&self.restore.selected, id);
            cx.notify();
        }
    }

    pub fn cancel_restore(&mut self, cx: &mut Context<Self>) {
        if self.restore.applying {
            return;
        }
        self.restore.preview = None;
        self.restore.selected.clear();
        cx.notify();
    }

    pub fn apply_restore(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.restore.preview.clone() else { return };
        if self.restore.applying || self.restore.selected.is_empty() {
            return;
        }
        self.restore.applying = true;
        self.restore.failure = None;
        cx.notify();
        channels::request(cx, restore::APPLY, p.apply_args(&self.restore.selected), |this, r, cx| {
            this.restore.applying = false;
            match r.map(|v| restore::parse_applied(&v)) {
                Ok(Ok(a)) => {
                    prefs_store::update(cx, |prefs| {
                        restore::apply_local(prefs, &a.local);
                    });
                    cx.refresh_windows();
                    this.restore.preview = None;
                    this.restore.selected.clear();
                    this.restore.relaunch = true;
                    this.note = Some("w6.restore.done");
                }
                Ok(Err(RestoreError::Cancelled)) => {}
                Ok(Err(e)) => this.restore.failure = e.key(),
                Err(e) => this.error = Some(e),
            }
            cx.notify();
        });
    }

    pub fn relaunch_app(&mut self, cx: &mut Context<Self>) {
        channels::request(cx, restore::RELAUNCH, Vec::new(), |_, _, _| {});
    }

    pub(super) fn restore_row(&self, cx: &mut Context<Self>) -> Div {
        let busy = self.restore.picking || self.restore.applying;
        let pick = kit::button("settings-backup-restore", Some(Icon::Upload), t(cx, "w6.restore.pick"), ButtonKind::Secondary, !busy, cx).on_click(cx.listener(|this, _, _, cx| this.start_restore(cx)));
        let mut col = div().flex().flex_col().gap(Space::SM).child(kit::setting_row(t(cx, "w6.restore.title.row"), Some(t(cx, "w6.restore.hint")), pick, cx));
        if let Some(key) = self.restore.failure {
            col = col.child(kit::notice(t(cx, key), cx));
        }
        if self.restore.relaunch {
            let go = kit::button("settings-backup-relaunch", Some(Icon::Refresh), t(cx, "w6.restore.relaunch"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.relaunch_app(cx)));
            col = col.child(kit::setting_row(t(cx, "w6.restore.doneTitle"), Some(t(cx, "w6.restore.doneHint")), go, cx));
        }
        col
    }

    fn restore_section_row(&self, s: &restore::Section, cx: &mut Context<Self>) -> Div {
        let on = self.restore.selected.contains(&s.id);
        let id = s.id.clone();
        let mut text = div().flex_1().min_w_0().flex().flex_col().child(kit::truncate(t(cx, &format!("w6.restore.section.{}", s.id))));
        if !s.missing.is_empty() {
            text = text.child(kit::caption(t_args(cx, "w6.restore.missing", &[("count", s.missing.len().to_string())]), cx));
        }
        div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::checkbox(SharedString::from(format!("restore-sec-{}", s.id)), on, true, cx).on_click(cx.listener(move |this, _, _, cx| this.toggle_restore_section(&id, cx))))
            .child(text)
            .child(kit::mono(SharedString::from(s.count.to_string()), Tone::Secondary, cx))
    }

    pub(super) fn restore_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.restore.preview.clone()?;
        let applying = self.restore.applying;
        let meta = [p.app.clone(), p.platform.clone(), restore::when(&p.created_at)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        let mut body = div().flex().flex_col().gap(Space::MD).child(kit::body(t_args(cx, "w6.restore.confirm", &[("file", p.file.clone())]), cx));
        if !meta.is_empty() {
            body = body.child(kit::caption(SharedString::from(meta), cx));
        }
        for s in &p.sections {
            body = body.child(self.restore_section_row(s, cx));
        }
        if !p.github.is_empty() {
            body = body.child(kit::caption(t_args(cx, "w6.restore.github", &[("names", p.github.join(", "))]), cx));
        }
        body = body.child(kit::caption(t(cx, "w6.restore.safety"), cx));
        if let Some(key) = self.restore.failure {
            body = body.child(kit::notice(t(cx, key), cx));
        }
        let (this_cancel, this_ok, this_close) = (cx.entity(), cx.entity(), cx.entity());
        let cancel = Button::new("restore-cancel", t(cx, "w6.restore.cancel")).kind(ButtonKind::Secondary).disabled(applying).on_click(move |_, cx| this_cancel.update(cx, |v, cx| v.cancel_restore(cx)));
        let ok = Button::new("restore-ok", t(cx, "w6.restore.ok")).kind(ButtonKind::Primary).disabled(applying || self.restore.selected.is_empty()).on_click(move |_, cx| this_ok.update(cx, |v, cx| v.apply_restore(cx)));
        let footer = div().flex().items_center().gap(Space::MD).child(cancel).child(ok);
        let title = t_args(cx, "w6.restore.title", &[("file", p.file)]);
        let d = Dialog::new("restore", Icon::Upload, title, body, footer).size(DialogSize::Md).busy(applying).on_close(move |_, cx| this_close.update(cx, |v, cx| v.cancel_restore(cx)));
        Some(d.into_any_element())
    }
}
