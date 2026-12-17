use super::e2e::e2e_id;
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::{Theme, hsla_of, theme};
use crate::ui::tokens::parts::Badge;
use crate::ui::tokens::{Space, Type};
use gpui::{App, FontWeight, Hsla, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChipTone {
    Working,
    Waiting,
    Error,
    Done,
    Idle,
    Meta,
    Accent,
    Warning,
}

impl ChipTone {
    pub const ALL: [ChipTone; 8] =
        [ChipTone::Working, ChipTone::Waiting, ChipTone::Error, ChipTone::Done, ChipTone::Idle, ChipTone::Meta, ChipTone::Accent, ChipTone::Warning];

    pub fn key(self) -> &'static str {
        match self {
            ChipTone::Working => "working",
            ChipTone::Waiting => "waiting",
            ChipTone::Error => "error",
            ChipTone::Done => "done",
            ChipTone::Idle => "idle",
            ChipTone::Meta => "meta",
            ChipTone::Accent => "accent",
            ChipTone::Warning => "warning",
        }
    }

    pub fn default_icon(self) -> Option<Icon> {
        match self {
            ChipTone::Working => Some(Icon::Working),
            ChipTone::Waiting => Some(Icon::Waiting),
            ChipTone::Error => Some(Icon::Error),
            ChipTone::Done => Some(Icon::Done),
            ChipTone::Idle => Some(Icon::Idle),
            ChipTone::Warning => Some(Icon::Info),
            ChipTone::Meta | ChipTone::Accent => None,
        }
    }
}

pub fn chip_colors(tone: ChipTone, th: &Theme) -> (Hsla, Hsla) {
    let t = th.tokens.as_ref();
    let c = hsla_of;
    match tone {
        ChipTone::Working => (c(t.working_soft), th.working),
        ChipTone::Waiting => (c(t.waiting_soft), th.waiting),
        ChipTone::Error => (c(t.error_soft), th.error),
        ChipTone::Done => (c(t.done_soft), th.done),
        ChipTone::Idle => (th.fill, th.idle),
        ChipTone::Meta => (th.fill, th.ink_muted),
        ChipTone::Accent => (c(t.accent_soft), c(t.accent_ink)),
        ChipTone::Warning => (c(t.warning_soft), c(t.warning)),
    }
}

#[derive(IntoElement)]
pub struct Chip {
    name: SharedString,
    tone: ChipTone,
    glyph: Option<Icon>,
    label: SharedString,
}

impl Chip {
    pub fn new(name: impl Into<SharedString>, tone: ChipTone, label: impl Into<SharedString>) -> Chip {
        Chip { name: name.into(), tone, glyph: tone.default_icon(), label: label.into() }
    }

    pub fn icon(mut self, glyph: Option<Icon>) -> Chip {
        self.glyph = glyph;
        self
    }

    pub fn tone(&self) -> ChipTone {
        self.tone
    }

    pub fn has_icon(&self) -> bool {
        self.glyph.is_some()
    }
}

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (bg, ink) = chip_colors(self.tone, theme(cx));
        let d = div()
            .id(e2e_id("chip", &self.name))
            .debug_selector(|| e2e_id("chip", &self.name).to_string())
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XS)
            .py(Badge::PAD_Y)
            .px(Badge::PAD_X)
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_full()
            .bg(bg)
            .text_color(ink)
            .text_size(Badge::TEXT)
            .line_height(Type::SM_LINE)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap();
        let d = match self.glyph {
            Some(g) => d.child(icon(g, Tone::Secondary, cx).size(Space::XL).text_color(ink)),
            None => d,
        };
        d.child(self.label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeId;

    #[test]
    fn eight_tones_have_distinct_keys() {
        let mut keys: Vec<_> = ChipTone::ALL.iter().map(|t| t.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 8);
    }

    #[test]
    fn status_tones_carry_an_icon_not_only_color() {
        for t in [ChipTone::Working, ChipTone::Waiting, ChipTone::Error, ChipTone::Done, ChipTone::Idle, ChipTone::Warning] {
            assert!(Chip::new("x", t, "l").has_icon(), "{t:?}");
        }
        assert!(!Chip::new("x", ChipTone::Meta, "l").has_icon());
        assert!(!Chip::new("x", ChipTone::Meta, "l").icon(None).has_icon());
    }

    #[test]
    fn colors_resolve_for_every_theme_and_tone() {
        for id in ThemeId::ALL {
            let th = Theme::load(id);
            for t in ChipTone::ALL {
                let (bg, ink) = chip_colors(t, &th);
                assert_ne!(bg, ink, "{} {t:?}", id.as_str());
            }
        }
    }
}
