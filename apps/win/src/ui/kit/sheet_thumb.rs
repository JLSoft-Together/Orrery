use super::sheet::{SheetModel, SheetView};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use crate::vm::file_view::{FileKind, kind_of};
use crate::vm::image_load::thumbnail;
use gpui::{AnyElement, App, AppContext, Context, ExternalPaths, ObjectFit, RenderImage, div, img, prelude::*};
use std::collections::BTreeMap;
use std::sync::Arc;

const THUMB_SIDE: u32 = 256;

#[derive(Default)]
pub(super) struct Thumbs(BTreeMap<String, Option<Arc<RenderImage>>>);

impl Thumbs {
    pub(super) fn release(&mut self, cx: &mut App) {
        for image in std::mem::take(&mut self.0).into_values().flatten() {
            cx.drop_image(image, None);
        }
    }
}

impl<M: SheetModel> SheetView<M> {
    pub fn thumb(&self, path: &str) -> Option<&Arc<RenderImage>> {
        self.thumbs.0.get(path)?.as_ref()
    }

    pub fn drop_files(&mut self, paths: &ExternalPaths, cx: &mut Context<Self>) {
        let paths = paths.paths().iter().map(|p| p.to_string_lossy().into_owned()).collect();
        let step = self.model.dropped(paths, cx);
        self.run(step, None, cx);
    }

    pub(super) fn sync_thumbs(&mut self, cx: &mut Context<Self>) {
        let Some(files) = self.model.files() else { return };
        let gone: Vec<String> = self.thumbs.0.keys().filter(|k| !files.contains(k)).cloned().collect();
        let fresh: Vec<String> = files.iter().filter(|p| kind_of(p) == FileKind::Image && !self.thumbs.0.contains_key(*p)).cloned().collect();
        for image in gone.iter().filter_map(|k| self.thumbs.0.remove(k)).flatten() {
            cx.drop_image(image, None);
        }
        if fresh.is_empty() {
            return;
        }
        self.thumbs.0.extend(fresh.iter().map(|p| (p.clone(), None)));
        cx.spawn(async move |this, cx| {
            for path in fresh {
                let source = path.clone();
                let Some(image) = cx.background_spawn(async move { thumbnail(&source, THUMB_SIDE) }).await else { continue };
                let shown = this.update(cx, |v, cx| {
                    let Some(slot) = v.thumbs.0.get_mut(&path) else { return };
                    if let Some(old) = slot.replace(image) {
                        cx.drop_image(old, None);
                    }
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    pub(super) fn thumb_el(&self, path: &str, cx: &App) -> AnyElement {
        let tile = div().flex_none().size(Size::THUMB).rounded(shape::radius(Corner::Control, cx)).bg(theme(cx).well).overflow_hidden().flex().items_center().justify_center();
        match self.thumb(path) {
            Some(image) => tile.child(img(image.clone()).object_fit(ObjectFit::Contain).size_full()),
            None => tile.child(icon(Icon::for_file(path), Tone::Tertiary, cx).size(Size::ICON_LG)),
        }
        .into_any_element()
    }
}
