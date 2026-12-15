use super::term_palette;
use gpui::{App, Global, Hsla, Rgba};
use ui_base::term_palette::{Rgba8, TermPalette};
use ui_base::theme::resolve::{ThemeInputs, resolve_default};
use ui_base::theme::{Scheme, Tokens};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeId {
    OrreryLight,
    OrreryDark,
    Galaxy,
}

impl ThemeId {
    pub const ALL: [ThemeId; 3] = [ThemeId::OrreryLight, ThemeId::OrreryDark, ThemeId::Galaxy];

    pub fn as_str(self) -> &'static str {
        match self {
            ThemeId::OrreryLight => "orrery-light",
            ThemeId::OrreryDark => "orrery-dark",
            ThemeId::Galaxy => "galaxy",
        }
    }

    pub fn parse(s: &str) -> Option<ThemeId> {
        ThemeId::ALL.into_iter().find(|t| t.as_str() == s)
    }

    pub fn source(self) -> (&'static str, Scheme) {
        match self {
            ThemeId::OrreryLight => ("orrery", Scheme::Light),
            ThemeId::OrreryDark => ("orrery", Scheme::Dark),
            ThemeId::Galaxy => ("galaxy", Scheme::Dark),
        }
    }

    pub fn is_dark(self) -> bool {
        self.source().1 == Scheme::Dark
    }

    pub fn for_os(dark: bool) -> ThemeId {
        if dark { ThemeId::Galaxy } else { ThemeId::OrreryLight }
    }
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub id: ThemeId,
    pub canvas: Hsla,
    pub chrome: Hsla,
    pub surface: Hsla,
    pub raised: Hsla,
    pub control: Hsla,
    pub ink: Hsla,
    pub ink_muted: Hsla,
    pub ink_faint: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub hover: Hsla,
    pub fill: Hsla,
    pub fill_strong: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub focus: Hsla,
    pub working: Hsla,
    pub waiting: Hsla,
    pub done: Hsla,
    pub error: Hsla,
    pub idle: Hsla,
    pub scrim: Hsla,
    pub well: Hsla,
    pub well_ink: Hsla,
    pub diff_add: Hsla,
    pub diff_del: Hsla,
    pub shadow: Hsla,
    pub syntax: SyntaxColors,
    pub term: TermPalette,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyntaxColors {
    pub keyword: Hsla,
    pub string: Hsla,
    pub number: Hsla,
    pub comment: Hsla,
    pub ty: Hsla,
    pub func: Hsla,
    pub key: Hsla,
}

impl Global for Theme {}

pub const SYNTAX_MIN_CONTRAST: f32 = 3.2;

fn lum(c: Hsla) -> f32 {
    let r = Rgba::from(c);
    let ch = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * ch(r.r) + 0.7152 * ch(r.g) + 0.0722 * ch(r.b)
}

pub fn contrast_ratio(a: Hsla, b: Hsla) -> f32 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

pub fn readable(c: Hsla, bg: Hsla, min: f32) -> Hsla {
    let darken = lum(bg) > 0.4;
    let mut out = Hsla { a: 1.0, ..c };
    for _ in 0..40 {
        if contrast_ratio(out, bg) >= min {
            break;
        }
        out.l = (out.l + if darken { -0.025 } else { 0.025 }).clamp(0.0, 1.0);
    }
    out
}

impl SyntaxColors {
    fn readable_on(self, bg: Hsla) -> SyntaxColors {
        let r = |c| readable(c, bg, SYNTAX_MIN_CONTRAST);
        SyntaxColors { keyword: r(self.keyword), string: r(self.string), number: r(self.number), comment: r(self.comment), ty: r(self.ty), func: r(self.func), key: r(self.key) }
    }
}

pub fn hsla(c: Rgba8) -> Hsla {
    Rgba { r: f32::from(c.r) / 255.0, g: f32::from(c.g) / 255.0, b: f32::from(c.b) / 255.0, a: f32::from(c.a) / 255.0 }.into()
}

fn color(t: &Tokens, key: &str, fallback: Rgba8) -> Hsla {
    hsla(t.get(key).and_then(|v| Rgba8::parse(v)).unwrap_or(fallback))
}

impl Theme {
    pub fn load(id: ThemeId) -> Theme {
        let (src, scheme) = id.source();
        let tokens = resolve_default(src, scheme, &ThemeInputs::default()).unwrap_or_default();
        let dark = scheme == Scheme::Dark;
        let base = if dark { Rgba8::rgb(0x13, 0x13, 0x15) } else { Rgba8::rgb(0xf3, 0xf3, 0xf6) };
        let ink = if dark { Rgba8::rgb(0xec, 0xec, 0xf1) } else { Rgba8::rgb(0x1c, 0x1c, 0x1e) };
        let c = |k: &str, f: Rgba8| color(&tokens, k, f);
        let term = term_palette::for_theme(id);
        Theme {
            id,
            canvas: c("canvas", base),
            chrome: c("side", base),
            surface: c("surface", base),
            raised: c("raised", base),
            control: c("control", base),
            ink: c("ink", ink),
            ink_muted: c("ink-muted", ink),
            ink_faint: c("ink-faint", ink),
            line: c("line", ink.with_alpha(0x18)),
            line_strong: c("line-strong", ink.with_alpha(0x2a)),
            hover: c("hover", ink.with_alpha(0x10)),
            fill: c("fill", ink.with_alpha(0x12)),
            fill_strong: c("fill-strong", ink.with_alpha(0x1f)),
            accent: c("accent", Rgba8::rgb(0xe8, 0x83, 0x5d)),
            on_accent: c("on-accent", Rgba8::rgb(0xff, 0xff, 0xff)),
            focus: c("focus", Rgba8::rgb(0xe8, 0x83, 0x5d)),
            working: c("working", Rgba8::rgb(0x8a, 0xb4, 0xff)),
            waiting: c("waiting", Rgba8::rgb(0xf2, 0xd3, 0x6b)),
            done: c("done", Rgba8::rgb(0x7f, 0xe0, 0xb2)),
            error: c("error", Rgba8::rgb(0xff, 0xa3, 0xab)),
            idle: c("idle", Rgba8::rgb(0xa9, 0xbb, 0xc3)),
            scrim: c("scrim", Rgba8::rgb(0, 0, 0).with_alpha(0x80)),
            well: hsla(term.bg),
            well_ink: hsla(term.fg),
            diff_add: c("diff-add", Rgba8::rgb(0x7f, 0xe0, 0xb2)),
            diff_del: c("diff-del", Rgba8::rgb(0xff, 0xa3, 0xab)),
            shadow: hsla(Rgba8::rgb(0, 0, 0).with_alpha(if dark { 0x8c } else { 0x24 })),
            syntax: SyntaxColors {
                keyword: c("syn-keyword", Rgba8::rgb(0xc6, 0x78, 0xdd)),
                string: c("syn-string", Rgba8::rgb(0x98, 0xc3, 0x79)),
                number: c("syn-number", Rgba8::rgb(0xd1, 0x9a, 0x66)),
                comment: c("syn-comment", ink.with_alpha(0x99)),
                ty: c("syn-type", Rgba8::rgb(0xe5, 0xc0, 0x7b)),
                func: c("syn-func", Rgba8::rgb(0x61, 0xaf, 0xef)),
                key: c("syn-var", Rgba8::rgb(0xe0, 0x6c, 0x75)),
            }
            .readable_on(c("surface", base)),
            term,
        }
        .galaxy_black()
    }

    fn galaxy_black(mut self) -> Theme {
        if self.id == ThemeId::Galaxy {
            let black = hsla(Rgba8::rgb(0, 0, 0));
            self.canvas = black;
            self.chrome = black;
            self.surface = black;
            self.well = black;
        }
        self
    }

    pub fn is_dark(&self) -> bool {
        self.id.is_dark()
    }
}

pub fn mix(base: Hsla, over: Hsla, amount: f32) -> Hsla {
    let (a, b) = (Rgba::from(base), Rgba::from(over));
    let t = amount.clamp(0.0, 1.0);
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rgba { r: l(a.r, b.r), g: l(a.g, b.g), b: l(a.b, b.b), a: a.a }.into()
}

pub fn theme(cx: &App) -> &Theme {
    cx.global::<Theme>()
}

pub fn set_theme(id: ThemeId, cx: &mut App) {
    cx.set_global(Theme::load(id));
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_resolves_from_tokens() {
        for id in ThemeId::ALL {
            let (src, scheme) = id.source();
            assert!(resolve_default(src, scheme, &ThemeInputs::default()).is_some(), "{}", id.as_str());
            assert!(TermPalette::for_theme(src, scheme, &ThemeInputs::default(), false).is_some());
        }
    }

    #[test]
    fn light_and_dark_differ() {
        let light = Theme::load(ThemeId::OrreryLight);
        let dark = Theme::load(ThemeId::OrreryDark);
        assert_ne!(light.canvas, dark.canvas);
        assert!(!light.is_dark());
        assert!(Theme::load(ThemeId::Galaxy).is_dark());
    }

    fn luminance(c: Hsla) -> f32 {
        let r = Rgba::from(c);
        let ch = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * ch(r.r) + 0.7152 * ch(r.g) + 0.0722 * ch(r.b)
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn galaxy_is_pure_black_and_readable() {
        let g = Theme::load(ThemeId::Galaxy);
        let black = hsla(Rgba8::rgb(0, 0, 0));
        assert_eq!(g.canvas, black);
        assert_eq!(g.chrome, black);
        assert_eq!(g.term.bg, Rgba8::rgb(0, 0, 0));
        for ink in [g.ink, g.ink_muted, g.ink_faint, g.working, g.waiting, g.done, g.error] {
            assert!(contrast(ink, g.canvas) >= 4.5);
        }
    }

    #[test]
    fn ink_contrast_in_every_theme() {
        for id in ThemeId::ALL {
            let t = Theme::load(id);
            for bg in [t.canvas, t.surface, t.chrome] {
                assert!(contrast(t.ink, bg) >= 4.5, "{}", id.as_str());
                assert!(contrast(t.ink_faint, bg) >= 4.5, "{}", id.as_str());
            }
        }
    }

    #[test]
    fn syntax_colors_readable() {
        for id in ThemeId::ALL {
            let t = Theme::load(id);
            let s = t.syntax;
            for c in [s.keyword, s.string, s.number, s.comment, s.ty, s.func, s.key] {
                assert!(contrast(c, t.surface) >= 3.0 && contrast(c, t.canvas) >= 3.0, "{} {:?}", id.as_str(), c);
            }
        }
    }

    #[test]
    fn ids_round_trip() {
        for id in ThemeId::ALL {
            assert_eq!(ThemeId::parse(id.as_str()), Some(id));
        }
        assert_eq!(ThemeId::parse("dracula"), None);
    }
}
