use super::e2e::{e2e_id, e2e_part, mark};
use super::feedback::Feedback;
use super::overlay::{OverlayModel, OverlayOutcome};
use super::form::{field_look, modal};
use super::surface::scrim;
use super::text::{Tone, caption, icon};
use super::toggle::radio_mark;
use crate::ui::motion;
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::parts::{Button as Btn, Dialog as Spec, Field};
use crate::ui::tokens::{Size, Space, Type};
use core_vm::motion::{Ease, Token};
use gpui::{AnimationExt, AnyElement, App, Div, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton, Pixels, RenderOnce, SharedString, Stateful, Window, div, prelude::*, relative};
use std::rc::Rc;

const MAX_H: f32 = 0.92;
const MAX_W: f32 = 0.96;

fn shows_icon(glyph: Icon, danger: bool) -> bool {
    danger || matches!(glyph, Icon::Error | Icon::Waiting | Icon::Info)
}

fn head(glyph: Option<(Icon, Tone)>, title: SharedString, closes: bool, cx: &App) -> Div {
    let d = div().flex_none().flex().items_center().gap(Space::MD).px(Spec::PAD).pt(Spec::PAD).pb(Space::SM).when(closes, |d| d.pr(Spec::PAD + Spec::CLOSE + Space::XL));
    d.children(glyph.map(|(g, tone)| icon(g, tone, cx).size(Spec::CLOSE)))
        .child(div().flex_1().min_w_0().text_size(Spec::TITLE).line_height(Type::LG_LINE).font_weight(FontWeight::SEMIBOLD).text_color(theme(cx).ink).child(title))
}

fn body_box(id: SharedString, content: impl IntoElement) -> Stateful<Div> {
    div().id(id).flex_auto().min_h_0().overflow_y_scroll().px(Spec::PAD).py(Space::SM).child(div().flex_none().flex().flex_col().gap(Spec::GAP).child(content))
}

fn foot_box() -> Div {
    div().flex_none().flex().items_center().gap(Space::MD).px(Spec::PAD).pt(Space::XXL).pb(Spec::PAD)
}

pub fn dialog(ic: Icon, title: impl Into<SharedString>, body: impl IntoElement, footer: impl IntoElement, cx: &App) -> Div {
    dialog_sized(DialogSize::Lg, ic, title, body, footer, cx)
}

pub fn dialog_sized(size: DialogSize, ic: Icon, title: impl Into<SharedString>, body: impl IntoElement, footer: impl IntoElement, cx: &App) -> Div {
    let glyph = shows_icon(ic, false).then_some((ic, Tone::Secondary));
    let foot = foot_box().text_size(Type::SM).text_color(theme(cx).ink_muted).child(div().debug_selector(|| "kit.dialog.free.foot".into()).flex_1().min_w_0().flex().flex_col().child(footer));
    modal(cx)
        .map(|d| size.apply(d))
        .max_h(relative(MAX_H))
        .debug_selector(|| "kit.dialog.free".into())
        .child(head(glyph, title.into(), false, cx))
        .child(body_box("kit.dialog.free.body".into(), body))
        .child(foot)
}

pub fn field_group(label: impl Into<SharedString>, content: impl IntoElement, cx: &App) -> Div {
    div().flex().flex_col().gap(Space::SM).min_w_0().child(caption(label, cx)).child(content)
}

pub fn radio(on: bool, cx: &App) -> Div {
    radio_mark(on, false, cx)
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
    let d = div().flex().items_center().justify_between().gap(Space::MD).h(Field::H).px(Field::PAD_X).text_color(theme(cx).ink).text_size(Field::TEXT);
    field_look(d, false, false, cx)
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
            DialogSize::Sm => Some(Spec::W_SM),
            DialogSize::Md => Some(Spec::W_MD),
            DialogSize::Lg => Some(Spec::W_LG),
            DialogSize::Xl => Some(Spec::W_XL),
            DialogSize::Full => None,
        }
    }

    fn apply<E: Styled>(self, el: E) -> E {
        match self.width() {
            Some(w) => el.w(w).max_w(relative(1.0)),
            None => el.w(relative(MAX_W)).h(relative(MAX_H)),
        }
    }
}

type Close = Rc<dyn Fn(&mut Window, &mut App)>;

pub fn tab_trap(stops: &[FocusHandle], shift: bool, window: &mut Window, cx: &mut App, model: &OverlayModel) -> bool {
    let at = stops.iter().position(|f| f.is_focused(window));
    match model.tab_step(at, stops.len(), shift) {
        Some(i) => {
            window.focus(&stops[i], cx);
            true
        }
        None => false,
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
        let glyph = shows_icon(self.glyph, danger).then_some((self.glyph, tone));
        let closes = self.on_close.clone().filter(|_| !busy);
        let waiting = self.feedback.spinner().then(|| {
            let label = self.step.clone().filter(|_| self.feedback.step_label());
            let row = div().mr_auto().flex().items_center().gap(Space::SM).child(super::spinner::glyph(&self.name, th.ink_muted, cx));
            row.children(label.map(|l| caption(l, cx)))
        });
        let foot = foot_box().justify_end().children(waiting).child(self.footer);
        let id = e2e_id("dialog", &self.name);
        let shown = if busy { 0.85 } else { 1.0 };
        let mut frame = self
            .size
            .apply(modal(cx))
            .id(id.clone())
            .debug_selector(|| id.to_string())
            .children(mark(id, "dialog").label(self.name.clone()))
            .max_h(relative(MAX_H))
            .when(danger, |d| d.border_color(th.error))
            .opacity(shown)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head(glyph, self.title, closes.is_some(), cx))
            .child(body_box(e2e_part("dialog", &self.name, "body"), self.body).debug_selector(|| e2e_part("dialog", &self.name, "body").to_string()))
            .child(foot)
            .children(closes.map(|c| close_x(&self.name, c, cx)));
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
        let enter = motion::animation(Token::Base, Ease::Enter, cx);
        let frame = match enter {
            Some(a) => frame.with_animation(e2e_part("dialog", &self.name, "enter"), a, move |d, t| d.opacity(shown * t)).into_any_element(),
            None => frame.into_any_element(),
        };
        div().absolute().inset_0().flex().items_center().justify_center().child(shade).child(frame)
    }
}

fn close_x(name: &str, close: Close, cx: &App) -> Stateful<Div> {
    let inset = Spec::CLOSE_INSET - (Btn::XS - Spec::CLOSE) / 2.0;
    let id = e2e_part("dialog", name, "close");
    super::controls::icon_button(id.clone(), Icon::Close, cx)
        .debug_selector(|| id.to_string())
        .absolute()
        .top(inset)
        .right(inset)
        .children(mark(id, "button"))
        .on_click(move |_, window, cx| close(window, cx))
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
