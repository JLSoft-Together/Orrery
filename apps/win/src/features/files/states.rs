use super::doc::{Ask, Gate, ViewMode};
use super::render::{error_key, size_label};
use super::view::{FilesView, Viewer};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::file_view::FileKind;
use crate::vm::files::FileError;
use crate::vm::image_load::ImageInfo;
use crate::vm::tree::project_name;
use gpui::{AnyElement, Context, IntoElement, ObjectFit, SharedString, div, img, prelude::*};
use std::path::Path;

pub fn image_label(info: &ImageInfo) -> String {
    if info.width > 0 { format!("{} x {}, {}", info.width, info.height, size_label(info.bytes)) } else { size_label(info.bytes) }
}

impl FilesView {
    pub(super) fn viewer_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let msg = |icon, title: SharedString, body: SharedString, cx: &mut Context<Self>| kit::empty_state(icon, title, body, cx).into_any_element();
        match self.viewer.clone() {
            Viewer::None => msg(Icon::File, t(cx, "files.pick.title"), t(cx, "files.pick.body"), cx),
            Viewer::Loading => kit::shimmer(10, cx).p(Space::XL).into_any_element(),
            Viewer::Binary(n) => self.blocked_panel(Icon::File, t(cx, "files.binary"), SharedString::from(size_label(n)), cx),
            Viewer::TooLarge(n) => self.blocked_panel(Icon::File, t(cx, "files.tooLarge"), SharedString::from(size_label(n)), cx),
            Viewer::ImageLimit { bytes, width, height } => {
                let info = ImageInfo { width, height, bytes, still: false };
                self.blocked_panel(Icon::File, t(cx, "files.image.limit"), SharedString::from(image_label(&info)), cx)
            }
            Viewer::ImageUnsupported(bytes) => self.blocked_panel(Icon::File, t(cx, "files.image.unsupported"), SharedString::from(size_label(bytes)), cx),
            Viewer::Image(info) => self.image_panel(&info, cx),
            Viewer::NotReady => self.not_ready_panel(true, cx),
            Viewer::Failed(FileError::Denied) => self.denied_panel(cx),
            Viewer::Failed(e) => msg(Icon::Error, t(cx, "files.err.title"), t(cx, error_key(e)), cx),
            Viewer::Text => self.text_panel(cx),
        }
    }

    fn blocked_panel(&self, icon: Icon, title: SharedString, body: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let note = self.doc.external.map(|k| kit::caption(t(cx, k), cx));
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(Space::MD)
            .p(Space::X4L)
            .child(kit::icon_lg(icon, Tone::Tertiary, cx))
            .child(kit::heading(title, cx))
            .child(kit::caption(body, cx).text_center())
            .child(kit::button("files-external", Some(Icon::Jump), t(cx, "files.external"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.open_external(cx))))
            .children(note)
            .into_any_element()
    }

    fn not_ready_panel(&self, retry: bool, cx: &mut Context<Self>) -> AnyElement {
        let body = if retry { t(cx, "files.access.notReady") } else { t(cx, "files.access.checking") };
        let mut d = div().size_full().flex().flex_col().items_center().justify_center().gap(Space::MD).p(Space::X4L).child(kit::icon_lg(Icon::Error, Tone::Tertiary, cx)).child(kit::heading(t(cx, "files.err.title"), cx)).child(kit::caption(body, cx).text_center());
        if retry {
            d = d.child(kit::button("files-retry", Some(Icon::Refresh), t(cx, "files.retry"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.retry(cx))));
        }
        d.into_any_element()
    }

    fn denied_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let folder = self
            .open
            .as_deref()
            .and_then(|p| Path::new(p).parent())
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| project_name(&self.tree.root).to_owned());
        let busy = self.doc.ask == Ask::Asking;
        let note = (self.doc.ask == Ask::Refused).then(|| kit::caption(t(cx, "files.access.refused"), cx));
        if self.doc.gate != Gate::Ready {
            return self.not_ready_panel(self.doc.gate == Gate::NotReady, cx);
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(Space::MD)
            .p(Space::X4L)
            .child(kit::icon_lg(Icon::Shield, Tone::Tertiary, cx))
            .child(kit::heading(t(cx, "files.err.title"), cx))
            .child(kit::caption(t(cx, "files.access.denied"), cx).text_center())
            .child(kit::button("files-allow", Some(Icon::Shield), t_args(cx, "files.access.allow", &[("folder", folder)]), ButtonKind::Primary, !busy, cx).on_click(cx.listener(|this, _, _, cx| this.ask_access(cx))))
            .children(note)
            .into_any_element()
    }

    fn image_panel(&self, info: &ImageInfo, cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx).clone();
        let frame = div()
            .flex_1()
            .min_h_0()
            .mx(Space::MD)
            .mb(Space::MD)
            .rounded(shape::radius(Corner::Control, cx))
            .bg(th.well)
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .children(self.picture.clone().map(|p| img(p).object_fit(ObjectFit::Contain).w(Size::HAIRLINE * info.width as f32).max_w_full().max_h_full()));
        div().size_full().flex().flex_col().child(div().flex_none().flex().gap(Space::MD).px(Space::LG).py(Space::XS).child(kit::caption(image_label(info), cx)).children(info.still.then(|| kit::caption(t(cx, "files.image.still"), cx)))).child(frame).into_any_element()
    }

    fn text_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let strip = self.mode_strip(cx);
        let body = if self.doc.md_on() {
            self.md_panel(cx)
        } else if self.doc.tree_on() {
            self.json_panel(cx)
        } else {
            self.code_panel(cx)
        };
        div().size_full().flex().flex_col().children(strip).child(body).into_any_element()
    }

    pub(super) fn tree_state(&self, text: SharedString, retry: bool, cx: &mut Context<Self>) -> AnyElement {
        let again = retry.then(|| kit::button("files-tree-retry", Some(Icon::Refresh), t(cx, "files.retry"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.retry_tree(cx))));
        div().flex().flex_col().items_start().gap(Space::MD).p(Space::MD).child(kit::caption(text, cx)).children(again).into_any_element()
    }

    pub(super) fn tree_denied(&self, cx: &mut Context<Self>) -> AnyElement {
        let folder = project_name(&self.tree.root).to_owned();
        let text = if self.tree_ask == Ask::Refused { "files.access.refused" } else { "files.access.denied" };
        let ask = kit::button("files-tree-allow", Some(Icon::Shield), t_args(cx, "files.access.allow", &[("folder", folder)]), ButtonKind::Secondary, self.tree_ask != Ask::Asking, cx).on_click(cx.listener(|this, _, _, cx| this.allow_root(cx)));
        div().flex().flex_col().items_start().gap(Space::MD).p(Space::MD).child(kit::caption(t(cx, text), cx)).child(ask).into_any_element()
    }

    fn mode_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.doc.can_toggle() {
            return None;
        }
        let md = self.doc.kind == FileKind::Markdown;
        let (first, second) = if md { ("files.mode.preview", "files.mode.source") } else { ("files.mode.tree", "files.mode.code") };
        let preview = if md { self.doc.md_on() } else { self.doc.tree_on() };
        let seg = kit::segmented(cx)
            .child(kit::segment("files-mode-preview", t(cx, first), preview, cx).on_click(cx.listener(|this, _, _, cx| this.set_doc_mode(ViewMode::Preview, cx))))
            .child(kit::segment("files-mode-source", t(cx, second), !preview, cx).on_click(cx.listener(|this, _, _, cx| this.set_doc_mode(ViewMode::Source, cx))));
        let mut row = div().flex_none().flex().items_center().gap(Space::MD).px(Space::LG).py(Space::XS).child(seg);
        if self.doc.tree_on() {
            row = row
                .child(kit::button("files-expand", Some(Icon::Expand), t(cx, "files.tree.expandAll"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.json_expand_all(cx))))
                .child(kit::button("files-collapse", Some(Icon::Minus), t(cx, "files.tree.collapseAll"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.json_collapse_all(cx))));
        }
        let fmt = if self.doc.kind == FileKind::Yaml { "YAML" } else { "JSON" };
        let error = self.doc.show_error.then(|| {
            let detail = self.doc.parse_error.clone().unwrap_or_default();
            kit::notice(t_args(cx, "files.tree.failed", &[("format", fmt.to_owned()), ("detail", detail)]), cx).mx(Space::LG)
        });
        Some(div().flex_none().flex().flex_col().gap(Space::XS).child(row).children(error).into_any_element())
    }

    fn code_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (widest, wrap) = (self.widest, self.wrap(cx));
        let mut scroll = std::mem::take(&mut self.code);
        let view = kit::code_view("files-code", widest, wrap, &mut scroll, cx, |this, ix, _, cx| this.code_row(ix, cx));
        self.code = scroll;
        let notice = self.syntax.is_limited().then(|| kit::caption(t(cx, "files.plain"), cx).px(Space::LG).py(Space::XS));
        let (visible, entity) = (self.code.visible(wrap), cx.entity());
        let map = kit::Minimap::new("files-minimap", self.mini.clone(), visible).on_seek(move |line, _, cx| entity.update(cx, |v, cx| v.seek(line, cx)));
        let code = div().flex_1().min_h_0().flex().child(div().flex_1().min_w_0().child(self.code_stage(view, cx))).child(map);
        div().flex_1().min_h_0().w_full().flex().flex_col().py(Space::SM).children(notice).child(code).into_any_element()
    }
}
