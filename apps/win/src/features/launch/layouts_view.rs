use super::layouts_dialog::{Nav, RenameError, after_remove, after_rename, remove_at, rename, toggle_start};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, InputEvent, TextInput, Tone};
use crate::ui::tokens::Space;
use crate::vm::layouts::SavedLayout;
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutsEvent {
    Open(String),
    Changed { layouts: Vec<SavedLayout>, start: Option<String> },
}

struct Renaming {
    from: String,
    input: Entity<TextInput>,
    _sub: Subscription,
}

pub struct LayoutsDialogView {
    layouts: Vec<SavedLayout>,
    start: Option<String>,
    nav: Nav,
    renaming: Option<Renaming>,
    error: Option<RenameError>,
    focus: FocusHandle,
}

impl EventEmitter<Dismiss> for LayoutsDialogView {}
impl EventEmitter<LayoutsEvent> for LayoutsDialogView {}

impl Focusable for LayoutsDialogView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.renaming {
            Some(r) => r.input.focus_handle(cx),
            None => self.focus.clone(),
        }
    }
}

impl LayoutsDialogView {
    pub fn new(layouts: Vec<SavedLayout>, start: Option<String>, cx: &mut Context<Self>) -> LayoutsDialogView {
        LayoutsDialogView { layouts, start, nav: Nav::default(), renaming: None, error: None, focus: cx.focus_handle() }
    }

    pub fn layouts(&self) -> &[SavedLayout] {
        &self.layouts
    }

    pub fn start(&self) -> Option<&str> {
        self.start.as_deref()
    }

    pub fn selected(&self) -> usize {
        self.nav.selected
    }

    pub fn armed(&self) -> Option<&str> {
        self.nav.armed.and_then(|i| self.layouts.get(i)).map(|l| l.name.as_str())
    }

    pub fn error(&self) -> Option<RenameError> {
        self.error
    }

    pub fn is_renaming(&self) -> bool {
        self.renaming.is_some()
    }

    fn current(&self) -> Option<&SavedLayout> {
        self.layouts.get(self.nav.selected)
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.nav.clamp(self.layouts.len());
        cx.emit(LayoutsEvent::Changed { layouts: self.layouts.clone(), start: self.start.clone() });
        cx.notify();
    }

    pub fn open(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.current().map(|l| l.name.clone()) else { return };
        self.nav.armed = None;
        cx.emit(LayoutsEvent::Open(name));
        cx.emit(Dismiss);
    }

    pub fn toggle_start_current(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.current().map(|l| l.name.clone()) else { return };
        self.start = toggle_start(self.start.as_deref(), &name);
        self.changed(cx);
    }

    pub fn arm_delete(&mut self, cx: &mut Context<Self>) {
        if self.current().is_none() {
            return;
        }
        self.nav.armed = Some(self.nav.selected);
        cx.notify();
    }

    pub fn confirm_delete(&mut self, cx: &mut Context<Self>) {
        let Some(ix) = self.nav.armed.take() else { return };
        if let Some(name) = remove_at(&mut self.layouts, ix) {
            self.start = after_remove(self.start.as_deref(), &name);
            self.changed(cx);
        }
    }

    pub fn begin_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(from) = self.current().map(|l| l.name.clone()) else { return };
        let input = cx.new(|cx| TextInput::new(t(cx, "layout.nameHint"), None, cx));
        input.update(cx, |i, cx| i.set_text(&from, cx));
        let sub = cx.subscribe(&input, |this, _, _: &InputEvent, cx| {
            this.error = None;
            cx.notify();
        });
        let h = input.focus_handle(cx);
        window.focus(&h, cx);
        self.renaming = Some(Renaming { from, input, _sub: sub });
        self.error = None;
        self.nav.armed = None;
        cx.notify();
    }

    pub fn set_rename_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if let Some(r) = &self.renaming {
            r.input.update(cx, |i, cx| i.set_text(text, cx));
        }
    }

    pub fn commit_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = &self.renaming else { return };
        let (from, text) = (r.from.clone(), r.input.read(cx).text().to_owned());
        match rename(&mut self.layouts, &from, &text) {
            Ok(to) => {
                self.start = after_rename(self.start.as_deref(), &from, &to);
                self.renaming = None;
                self.error = None;
                window.focus(&self.focus, cx);
                self.changed(cx);
            }
            Err(e) => {
                self.error = Some(e);
                cx.notify();
            }
        }
    }

    pub fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.renaming.take().is_some() {
            self.error = None;
            window.focus(&self.focus, cx);
            cx.notify();
        } else if self.nav.armed.take().is_some() {
            cx.notify();
        } else {
            cx.emit(Dismiss);
        }
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let n = self.layouts.len();
        match ev.keystroke.key.as_str() {
            "escape" => self.cancel(window, cx),
            "enter" if self.renaming.is_some() => self.commit_rename(window, cx),
            _ if self.renaming.is_some() => return,
            "down" => self.nav.move_by(n, 1),
            "up" => self.nav.move_by(n, -1),
            "enter" if self.nav.armed.is_some() => self.confirm_delete(cx),
            "enter" => self.open(cx),
            "delete" => self.arm_delete(cx),
            "f2" => self.begin_rename(window, cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn row(&self, i: usize, l: &SavedLayout, cx: &mut Context<Self>) -> gpui::AnyElement {
        let selected = i == self.nav.selected;
        let on_start = self.start.as_deref() == Some(l.name.as_str());
        let armed = self.nav.armed == Some(i);
        let counts = t_args(cx, "layouts.counts", &[("tabs", l.tab_count().to_string()), ("groups", l.groups.len().to_string())]);
        let mut row = kit::menu_item(("layout-row", i), selected, cx)
            .child(kit::icon(Icon::Layout, Tone::Secondary, cx))
            .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(l.name.clone()))))
            .child(kit::caption(counts, cx));
        if on_start {
            row = row.child(kit::tag(t(cx, "layouts.startTag"), cx));
        }
        row = row.on_click(cx.listener(move |this, _, window, cx| {
            if this.renaming.take().is_some() {
                this.error = None;
                window.focus(&this.focus, cx);
            }
            this.nav.selected = i;
            this.nav.armed = None;
            cx.notify();
        }));
        let mut col = div().flex().flex_col().child(row);
        if selected && armed {
            col = col.child(
                kit::notice(t_args(cx, "layouts.deleteAsk", &[("name", l.name.clone())]), cx)
                    .child(kit::button("layouts-del-yes", Some(Icon::Trash), t(cx, "layout.delete"), ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, _, cx| this.confirm_delete(cx)))),
            );
        }
        col.into_any_element()
    }
}

impl Render for LayoutsDialogView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let has = self.current().is_some();
        let mut list = div().id("layouts-list").max_h(crate::ui::tokens::Size::PALETTE_LIST).overflow_y_scroll().flex().flex_col().gap(Space::XS);
        if self.layouts.is_empty() {
            list = list.child(kit::caption(t(cx, "layouts.empty"), cx));
        }
        for (i, l) in self.layouts.clone().iter().enumerate() {
            list = list.child(self.row(i, l, cx));
        }
        let mut body = div().flex().flex_col().gap(Space::MD).child(list);
        if let Some(r) = &self.renaming {
            let mut group = div().flex().flex_col().gap(Space::XS).child(kit::field_group(t(cx, "layouts.rename"), kit::field_box(cx).child(div().flex_1().min_w_0().child(r.input.clone())), cx));
            if let Some(e) = self.error {
                group = group.child(kit::status_label(crate::vm::status::Status::Error, t(cx, e.key()), cx));
            }
            body = body.child(group);
        }
        let footer = kit::button_row()
            .child(kit::caption(t(cx, "layouts.hint"), cx).flex_1())
            .child(kit::button("layouts-rename", Some(Icon::Edit), t(cx, "layouts.rename"), ButtonKind::Secondary, has, cx).on_click(cx.listener(|this, _, window, cx| this.begin_rename(window, cx))))
            .child(kit::button("layouts-start", None, t(cx, "layouts.start"), ButtonKind::Secondary, has, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_start_current(cx))))
            .child(kit::button("layouts-delete", Some(Icon::Trash), t(cx, "layout.delete"), ButtonKind::Secondary, has, cx).on_click(cx.listener(|this, _, _, cx| this.arm_delete(cx))))
            .child(kit::button("layouts-open", Some(Icon::Layout), t(cx, "layouts.open"), ButtonKind::Primary, has, cx).on_click(cx.listener(|this, _, _, cx| this.open(cx))));
        kit::dialog_sized(kit::DialogSize::Xl, Icon::Layout, t(cx, "layouts.title"), body, footer, cx)
            .id("layouts-dialog")
            .key_context("LayoutsDialog")
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}
