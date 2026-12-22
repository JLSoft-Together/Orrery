use super::DEADLINE;
use super::model::{Pair, Side, Target, is_compared, load_pair};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, CompareMode, CompareModel, ImageCompare, Timer, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::ChannelHub;
use crate::vm::git::GitFileChange;
use crate::vm::image_load::ImageInfo;
use gpui::{AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ObjectFit, Render, RenderImage, SharedString, Subscription, Window, div, img, prelude::*};
use std::rc::Rc;
use std::sync::Arc;

pub enum ImageState {
    Loading,
    Ready(Box<Pair>),
    Failed(&'static str),
}

pub struct ImageDiff {
    target: Target,
    state: ImageState,
    model: CompareModel,
    focus: FocusHandle,
    token: u64,
    busy: bool,
    dirty: bool,
    timer: Timer,
    _release: Subscription,
}

fn drop_pair(pair: &Pair, cx: &mut App) {
    for side in [&pair.old, &pair.new] {
        if let Side::Shown(image, _) = side {
            cx.drop_image(image.clone(), None);
        }
    }
}

impl ImageDiff {
    pub fn new(target: Target, cx: &mut Context<Self>) -> ImageDiff {
        let release = cx.on_release(|v: &mut ImageDiff, cx| {
            if let ImageState::Ready(p) = &v.state {
                drop_pair(p, cx);
            }
        });
        let mut v = ImageDiff { target, state: ImageState::Loading, model: CompareModel::new(CompareMode::Slider), focus: cx.focus_handle(), token: 0, busy: false, dirty: false, timer: Timer::default(), _release: release };
        v.load(cx);
        v
    }

    pub fn state(&self) -> &ImageState {
        &self.state
    }

    pub fn model(&self) -> CompareModel {
        self.model
    }

    pub fn path(&self) -> &str {
        &self.target.path
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        self.put(ImageState::Loading, cx);
        self.busy = false;
        self.load(cx);
    }

    pub fn set_model(&mut self, model: CompareModel, cx: &mut Context<Self>) {
        self.model = model;
        cx.notify();
    }

    pub fn time_out(&mut self, cx: &mut Context<Self>) {
        self.token += 1;
        self.busy = false;
        self.dirty = false;
        self.timer.cancel();
        self.put(ImageState::Failed("filehist.timeout"), cx);
    }

    fn put(&mut self, next: ImageState, cx: &mut Context<Self>) {
        if let ImageState::Ready(old) = std::mem::replace(&mut self.state, next) {
            drop_pair(&old, cx);
        }
        cx.notify();
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            self.dirty = true;
            return;
        }
        self.token += 1;
        let mine = self.token;
        let Some(hub) = cx.try_global::<ChannelHub>().map(|h| h.0.clone()) else { return self.put(ImageState::Failed("filehist.image.err.failed"), cx) };
        if matches!(self.state, ImageState::Loading) {
            self.timer.set(cx, DEADLINE, move |v: &mut ImageDiff, cx| {
                if v.token == mine {
                    v.time_out(cx);
                }
            });
        }
        self.busy = true;
        self.dirty = false;
        let target = self.target.clone();
        let known = match &self.state {
            ImageState::Ready(p) => Some(p.stamp),
            _ => None,
        };
        let task = cx.background_spawn(async move { load_pair(&*hub, &target, known) });
        cx.spawn(async move |this, cx| {
            let pair = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.token != mine {
                    return;
                }
                v.timer.cancel();
                v.busy = false;
                if let Some(pair) = pair {
                    v.put(ImageState::Ready(Box::new(pair)), cx);
                }
                if v.dirty {
                    v.load(cx);
                }
            });
        })
        .detach();
    }

    fn retry_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        kit::button("img-retry", Some(Icon::Refresh), t(cx, "filehist.retry"), ButtonKind::Secondary, true, cx).debug_selector(|| "img-retry".into()).on_click(cx.listener(|this, _, _, cx| this.retry(cx)))
    }

    fn single(&self, label: &'static str, image: Arc<RenderImage>, info: &ImageInfo, cx: &App) -> AnyElement {
        let size = t_args(cx, "filehist.image.size", &[("w", info.width.to_string()), ("h", info.height.to_string())]);
        div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .child(div().flex().items_center().gap(Space::SM).child(kit::icon(Icon::FileImage, Tone::Tertiary, cx)).child(kit::body(t(cx, label), cx)).child(kit::caption(size, cx)))
            .child(div().w_full().h(Size::SHOT_H).child(img(image).object_fit(ObjectFit::Contain).size_full()))
            .into_any_element()
    }

    fn both(&self, pair: &Pair, a: Arc<RenderImage>, b: Arc<RenderImage>, info: &ImageInfo, cx: &mut Context<Self>) -> AnyElement {
        let mut seg = kit::segmented(cx);
        for (mode, id, key) in [(CompareMode::Slider, "img-slider", "filehist.image.slider"), (CompareMode::Onion, "img-onion", "filehist.image.onion"), (CompareMode::Diff, "img-diff", "filehist.image.diff")] {
            seg = seg.child(kit::segment(id, t(cx, key), self.model.mode == mode, cx).debug_selector(move || id.into()).on_click(cx.listener(move |this, _, _, cx| {
                let next = CompareModel { mode, ..this.model };
                this.set_model(next, cx);
            })));
        }
        let note = (self.model.mode == CompareMode::Diff).then(|| match &pair.diff {
            None => Some("filehist.image.sizes"),
            Some(d) if d.identical() => Some("filehist.image.identical"),
            Some(_) => None,
        });
        let report = Rc::new(pair.diff.clone().unwrap_or_default());
        let entity = cx.entity().downgrade();
        let compare = ImageCompare::new("changes", self.model, a.into(), b.into())
            .diff(report, info.width, info.height)
            .focus(self.focus.clone())
            .on_change(move |m, _, cx| {
                let _ = entity.update(cx, |v, cx| v.set_model(m, cx));
            });
        div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .child(div().flex().items_center().gap(Space::MD).child(seg).child(kit::caption(t(cx, "filehist.image.sides"), cx)))
            .children(note.flatten().map(|k| kit::notice(t(cx, k), cx)))
            .child(compare)
            .into_any_element()
    }
}

impl Render for ImageDiff {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body: AnyElement = match &self.state {
            ImageState::Loading => kit::shimmer(8, cx).into_any_element(),
            ImageState::Failed(k) => kit::empty_state(Icon::Error, t(cx, "filehist.image.err.title"), t(cx, k), cx).child(self.retry_button(cx)).into_any_element(),
            ImageState::Ready(p) => match (p.old.clone(), p.new.clone()) {
                (Side::Shown(a, _), Side::Shown(b, info)) => {
                    self.both(p, a, b, &info, cx)
                }
                (Side::Absent, Side::Shown(b, info)) => self.single("filehist.image.added", b, &info, cx),
                (Side::Shown(a, info), Side::Absent) => self.single("filehist.image.deleted", a, &info, cx),
                (Side::Absent, Side::Absent) => kit::empty_state(Icon::FileImage, t(cx, "filehist.image.none"), SharedString::default(), cx).into_any_element(),
                (old, new) => {
                    let mut col = div().flex().flex_col().gap(Space::MD);
                    for (side, label, only) in [(old, "filehist.image.old", "filehist.image.old"), (new, "filehist.image.new", "filehist.image.new")] {
                        col = match side {
                            Side::Failed(k) => col.child(kit::notice(t_args(cx, "filehist.image.sideFailed", &[("side", t(cx, label).to_string()), ("why", t(cx, k).to_string())]), cx)),
                            Side::Shown(image, info) => col.child(self.single(only, image, &info, cx)),
                            Side::Absent => col,
                        };
                    }
                    col.child(div().flex().child(self.retry_button(cx))).into_any_element()
                }
            },
        };
        div().id("img-diff-root").debug_selector(|| "img-diff-root".into()).size_full().overflow_y_scroll().p(Space::MD).child(body).into_any_element()
    }
}

#[derive(Default)]
pub struct ImageSlot {
    view: Option<Entity<ImageDiff>>,
    seen: usize,
}

impl ImageSlot {
    pub fn view(&self) -> Option<&Entity<ImageDiff>> {
        self.view.as_ref()
    }

    pub fn show<V: 'static>(&mut self, root: &str, file: Option<&GitFileChange>, refreshes: usize, cx: &mut Context<V>) -> Option<AnyElement> {
        let Some(file) = file.filter(|f| is_compared(&f.path)) else {
            self.view = None;
            return None;
        };
        let target = Target::of(root, file);
        match &self.view {
            Some(v) if v.read(cx).target == target => {
                if self.seen != refreshes {
                    v.update(cx, ImageDiff::load);
                }
            }
            _ => self.view = Some(cx.new(|cx| ImageDiff::new(target, cx))),
        }
        self.seen = refreshes;
        self.view.clone().map(IntoElement::into_any_element)
    }
}
