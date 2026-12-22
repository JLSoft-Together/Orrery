use super::switcher::{Esc, SwitchEntry, Switcher};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Dismiss, InputEvent, TextInput, Tone};
use crate::ui::tokens::parts::Palette;
use crate::ui::tokens::{Space, Type};
use crate::vm::status::Status;
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*};

fn row_h() -> gpui::Pixels {
    Palette::ROW_PAD_Y * 2.0 + Type::MD_LINE
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SwitcherEvent {
    Open { machine: String, path: String, new_tab: bool },
}

pub struct ProjectSwitcherView {
    model: Switcher,
    input: Entity<TextInput>,
    _sub: Subscription,
}

impl EventEmitter<Dismiss> for ProjectSwitcherView {}
impl EventEmitter<SwitcherEvent> for ProjectSwitcherView {}

impl Focusable for ProjectSwitcherView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl ProjectSwitcherView {
    pub fn new(entries: Vec<SwitchEntry>, cx: &mut Context<Self>) -> ProjectSwitcherView {
        ProjectSwitcherView::with_model(Switcher::new(entries), cx)
    }

    pub fn with_model(model: Switcher, cx: &mut Context<Self>) -> ProjectSwitcherView {
        let input = cx.new(|cx| TextInput::new(t(cx, "switch.search"), Some(Icon::Search), cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => {
                this.model.set_query(q);
                cx.notify();
            }
        });
        ProjectSwitcherView { model, input, _sub: sub }
    }

    pub fn model(&self) -> &Switcher {
        &self.model
    }

    pub fn move_by(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.model.move_by(delta);
        cx.notify();
    }

    pub fn step(&mut self, back: bool, cx: &mut Context<Self>) {
        self.model.step(back);
        cx.notify();
    }

    pub fn commit(&mut self, new_tab: bool, cx: &mut Context<Self>) {
        let Some(e) = self.model.current() else { return };
        cx.emit(SwitcherEvent::Open { machine: e.machine.clone(), path: e.path.clone(), new_tab });
        cx.emit(Dismiss);
    }

    pub fn escape(&mut self, cx: &mut Context<Self>) {
        match self.model.escape() {
            Esc::Cleared => {
                self.input.update(cx, |i, cx| i.set_text("", cx));
                cx.notify();
            }
            Esc::Close => cx.emit(Dismiss),
        }
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        let m = ks.modifiers;
        match ks.key.as_str() {
            "escape" => self.escape(cx),
            "down" => self.move_by(1, cx),
            "up" => self.move_by(-1, cx),
            "pagedown" => {
                self.model.page(true);
                cx.notify();
            }
            "pageup" => {
                self.model.page(false);
                cx.notify();
            }
            "enter" => self.commit(m.control || m.platform, cx),
            "p" if m.control && m.alt => self.step(m.shift, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn row(&self, i: usize, e: &SwitchEntry, selected: bool, cx: &mut Context<Self>) -> gpui::AnyElement {
        let (machine, path) = (e.machine.clone(), e.path.clone());
        let mut main = div().flex_1().min_w_0().flex().items_center().gap(Space::SM).child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &e.name))));
        if let Some(b) = &e.branch {
            main = main.child(kit::caption(SharedString::from(crate::vm::share::name(cx, b)), cx));
        }
        let mut row = kit::menu_item(("switch-row", i), selected, cx).min_h(row_h()).when(i == 0, |r| r.debug_selector(|| "swi-row".into())).child(kit::icon(Icon::Folder, Tone::Secondary, cx)).child(main);
        if e.needs > 0 {
            row = row.child(kit::status_label(Status::Waiting, SharedString::from(e.needs.to_string()), cx));
        }
        if e.open {
            row = row.child(kit::tag(t(cx, "switch.open"), cx));
        }
        row.child(kit::caption(t_args(cx, "switch.tabs", &[("count", e.sessions.to_string())]), cx))
            .on_click(cx.listener(move |_, ev: &gpui::ClickEvent, _, cx| {
                cx.emit(SwitcherEvent::Open { machine: machine.clone(), path: path.clone(), new_tab: ev.modifiers().control });
                cx.emit(Dismiss);
            }))
            .into_any_element()
    }
}

impl Render for ProjectSwitcherView {
    fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let window = self.model.window();
        let selected = self.model.selected();
        let rows: Vec<(usize, SwitchEntry)> = self.model.filtered().into_iter().enumerate().skip(window.start).take(window.len()).map(|(i, e)| (i, e.clone())).collect();
        let mut list = div().id("switch-list").debug_selector(|| "swi-list".into()).max_h(Palette::LIST_MAX_MAIN).flex().flex_col().overflow_hidden();
        if let Some(key) = self.model.empty_kind() {
            list = list.child(kit::caption(t(cx, key), cx).p(Space::MD));
        }
        for (i, e) in &rows {
            list = list.child(self.row(*i, e, *i == selected, cx));
        }
        let count = t_args(cx, "switch.count", &[("shown", self.model.filtered().len().to_string()), ("total", self.model.total().to_string())]);
        kit::popover(cx)
            .id("project-switcher")
            .key_context("ProjectSwitcher")
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Palette::W.min(win.viewport_size().width * 0.9))
            .debug_selector(|| "swi-frame".into())
            .child(div().px(Space::MD).child(self.input.clone()))
            .child(kit::rule(cx).my(Space::XS))
            .child(list)
            .child(div().flex().items_center().justify_between().px(Space::MD).pt(Space::SM).child(kit::caption(t(cx, "switch.hint"), cx)).child(kit::caption(count, cx)))
    }
}
