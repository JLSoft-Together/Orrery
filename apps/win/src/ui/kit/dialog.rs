use super::controls::kbd;
use super::e2e::{e2e_id, mark};
use super::feedback::Feedback;
use super::overlay::{OverlayModel, OverlayOutcome};
use super::surface::{Elevation, panel, scrim};
use super::text::{Tone, caption, icon, icon_lg};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use core_vm::focus::TrapMove;
use gpui::{AnyElement, App, Div, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton, Pixels, RenderOnce, SharedString, Stateful, Window, div, prelude::*, relative};
use std::rc::Rc;

pub fn dialog(ic: Icon, title: impl Into<SharedString>, body: impl IntoElement, footer: impl IntoElement, cx: &App) -> Div {
    let th = theme(cx);
    let head = div()
        .flex()
        .items_center()
        .gap(Space::MD)
        .px(Space::X3L)
        .py(Space::XXL)
        .border_b_1()
        .border_color(th.line)
        .child(icon_lg(ic, Tone::Secondary, cx).size(Size::ICON))
        .child(div().flex_1().text_size(Type::LG).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(title.into()))
        .child(kbd("Esc", cx));
    let foot = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::MD)
        .px(Space::X3L)
        .py(Space::XL)
        .border_t_1()
        .border_color(th.line)
        .text_size(Type::SM)
        .text_color(th.ink_faint)
        .child(footer);
    panel(Elevation::Floating, cx)
        .bg(th.raised)
        .rounded(shape::radius(Corner::Dialog, cx))
        .w(Size::DIALOG)
        .flex()
        .flex_col()
        .child(head)
        .child(div().flex().flex_col().gap(Space::XXL).px(Space::X3L).py(Space::XXL).child(body))
        .child(foot)
}

pub fn field_group(label: impl Into<SharedString>, content: impl IntoElement, cx: &App) -> Div {
    div().flex().flex_col().gap(Space::SM).min_w_0().child(caption(label, cx)).child(content)
}

pub fn radio(on: bool, cx: &App) -> Div {
    let th = theme(cx);
    let d = div().size(Size::RADIO).flex_none().rounded_full();
    if on { d.border_4().border_color(th.ink) } else { d.border_1().border_color(th.line_strong) }
}

pub struct OptionSpec {
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub selected: bool,
    pub disabled: bool,
    pub compact: bool,
}

pub fn option_card(id: impl Into<ElementId>, spec: OptionSpec, leading: Option<Icon>, trailing: Option<AnyElement>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.hover;
    let mut d = div()
        .id(id)
        .flex()
        .items_center()
        .gap(Space::LG)
        .px(Space::XL)
        .py(Space::XS)
        .min_h(if spec.compact { Size::OPTION_COMPACT } else { Size::OPTION })
        .rounded(if spec.compact { shape::radius(Corner::Control, cx) } else { shape::radius(Corner::Card, cx) })
        .bg(th.surface)
        .text_size(Type::BASE)
        .text_color(th.ink);
    d = if spec.selected { d.border_2().border_color(th.ink) } else { d.border_1().border_color(th.line_strong) };
    d = if spec.disabled { d.opacity(0.55).cursor_not_allowed() } else { d.cursor_pointer().hover(move |s| s.bg(hover)) };
    if !spec.compact {
        d = d.child(radio(spec.selected, cx));
    }
    if let Some(i) = leading {
        d = d.child(icon(i, Tone::Secondary, cx));
    }
    let mut text = div().flex_1().min_w_0().flex().flex_col().child(div().font_weight(FontWeight::MEDIUM).child(spec.title));
    if let Some(sub) = spec.subtitle {
        text = text.child(caption(sub, cx));
    }
    d = d.child(text);
    if let Some(t) = trailing {
        d = d.child(t);
    }
    d
}

pub fn field_box(cx: &App) -> Div {
    let th = theme(cx);
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(Space::MD)
        .h(Size::OPTION_COMPACT)
        .px(Space::XL)
        .rounded(shape::radius(Corner::Card, cx))
        .border_1()
        .border_color(th.line_strong)
        .bg(th.surface)
        .text_color(th.ink)
        .text_size(Type::BASE)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogSize {
    Sm,
    Md,
    Lg,
    Xl,
    Full,
}

impl DialogSize {
    pub const ALL: [DialogSize; 5] = [DialogSize::Sm, DialogSize::Md, DialogSize::Lg, DialogSize::Xl, DialogSize::Full];

    pub fn width(self) -> Option<Pixels> {
        match self {
            DialogSize::Sm => Some(Size::DIALOG_SM),
            DialogSize::Md => Some(Size::MODAL_SM),
            DialogSize::Lg => Some(Size::DIALOG),
            DialogSize::Xl => Some(Size::MODAL_W),
            DialogSize::Full => None,
        }
    }
}

type Close = Rc<dyn Fn(&mut Window, &mut App)>;

pub fn tab_trap(stops: &[FocusHandle], shift: bool, window: &mut Window, cx: &mut App, model: &OverlayModel) -> bool {
    let at = stops.iter().position(|f| f.is_focused(window));
    match model.tab(at, stops.len(), shift) {
        TrapMove::To(i) => {
            window.focus(&stops[i], cx);
            true
        }
        TrapMove::Root | TrapMove::Default => false,
    }
}

pub fn outcome_closes(o: &OverlayOutcome) -> bool {
    matches!(o, OverlayOutcome::Closed(_))
}

#[derive(IntoElement)]
pub struct Dialog {
    name: SharedString,
    size: DialogSize,
    glyph: Icon,
    title: SharedString,
    body: AnyElement,
    footer: AnyElement,
    danger: bool,
    busy: bool,
    feedback: Feedback,
    step: Option<SharedString>,
    focus: Option<FocusHandle>,
    stops: Vec<FocusHandle>,
    on_close: Option<Close>,
}

impl Dialog {
    pub fn new(name: impl Into<SharedString>, glyph: Icon, title: impl Into<SharedString>, body: impl IntoElement, footer: impl IntoElement) -> Dialog {
        Dialog {
            name: name.into(),
            size: DialogSize::Lg,
            glyph,
            title: title.into(),
            body: body.into_any_element(),
            footer: footer.into_any_element(),
            danger: false,
            busy: false,
            feedback: Feedback::IDLE,
            step: None,
            focus: None,
            stops: Vec::new(),
            on_close: None,
        }
    }

    pub fn size(mut self, size: DialogSize) -> Dialog {
        self.size = size;
        self
    }

    pub fn danger(mut self, on: bool) -> Dialog {
        self.danger = on;
        self
    }

    pub fn busy(mut self, on: bool) -> Dialog {
        self.busy = on;
        self
    }

    pub fn feedback(mut self, fb: Feedback, step: Option<SharedString>) -> Dialog {
        self.feedback = fb;
        self.step = step;
        self
    }

    pub fn focus(mut self, handle: FocusHandle, stops: Vec<FocusHandle>) -> Dialog {
        self.focus = Some(handle);
        self.stops = stops;
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Dialog {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Dialog {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let (busy, danger) = (self.busy || self.feedback.blocks_input(), self.danger);
        let tone = if danger { Tone::Status(crate::vm::status::Status::Error) } else { Tone::Secondary };
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .px(Space::X3L)
            .py(Space::XXL)
            .border_b_1()
            .border_color(th.line)
            .child(icon_lg(self.glyph, tone, cx).size(Size::ICON))
            .child(div().flex_1().text_size(Type::LG).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(self.title))
            .child(kbd("Esc", cx));
        let waiting = self.feedback.spinner().then(|| {
            let label = self.step.clone().filter(|_| self.feedback.step_label());
            let row = div().mr_auto().flex().items_center().gap(Space::SM).child(super::spinner::glyph(&self.name, th.ink_muted, cx));
            row.children(label.map(|l| caption(l, cx)))
        });
        let foot = div().flex().items_center().justify_end().gap(Space::MD).px(Space::X3L).py(Space::XL).border_t_1().border_color(th.line).children(waiting).child(self.footer);
        let mut frame = panel(Elevation::Floating, cx)
            .id(e2e_id("dialog", &self.name))
            .children(mark(e2e_id("dialog", &self.name), "dialog").label(self.name.clone()))
            .bg(th.raised)
            .rounded(shape::radius(Corner::Dialog, cx))
            .flex()
            .flex_col()
            .max_h(relative(0.92))
            .overflow_hidden()
            .when(danger, |d| d.border_color(th.error))
            .when(busy, |d| d.opacity(0.85))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(div().flex_1().min_h_0().flex().flex_col().gap(Space::XXL).px(Space::X3L).py(Space::XXL).child(self.body))
            .child(foot);
        frame = match self.size.width() {
            Some(w) => frame.w(w),
            None => frame.w(relative(0.96)).h(relative(0.92)),
        };
        if let Some(f) = &self.focus {
            frame = frame.track_focus(f);
        }
        let (stops, on_close) = (self.stops, self.on_close);
        let key_close = on_close.clone();
        let frame = frame.on_key_down(move |ev: &KeyDownEvent, window, cx| match ev.keystroke.key.as_str() {
            "escape" => {
                cx.stop_propagation();
                if let (Some(c), false) = (&key_close, busy) {
                    c(window, cx);
                }
            }
            "tab" => {
                let mut m = OverlayModel::modal("dialog");
                m.open(None);
                if tab_trap(&stops, ev.keystroke.modifiers.shift, window, cx, &m) {
                    cx.stop_propagation();
                }
            }
            _ => {}
        });
        let mut shade = scrim(cx).id(e2e_id("dialog.scrim", &self.name));
        if let (Some(c), false) = (on_close, busy) {
            shade = shade.on_click(move |_, window, cx| c(window, cx));
        }
        div().absolute().inset_0().flex().items_center().justify_center().child(shade).child(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_sizes_grow_and_full_has_no_fixed_width() {
        let w: Vec<_> = DialogSize::ALL.iter().filter_map(|s| s.width()).collect();
        assert_eq!(w.len(), 4);
        assert!(w.windows(2).all(|p| p[0] < p[1]));
        assert!(DialogSize::Full.width().is_none());
    }

    #[test]
    fn closed_outcome_detected() {
        assert!(outcome_closes(&OverlayOutcome::Closed(None)));
        assert!(!outcome_closes(&OverlayOutcome::Blocked));
    }
}
