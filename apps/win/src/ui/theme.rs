use super::i18n::t;
use super::term_palette;
use gpui::{App, Global, Hsla, Rgba, SharedString};
use std::sync::Arc;
use ui_base::term_palette::{Rgba8, TermPalette};
use ui_base::theme::elevation::Chrome;
use ui_base::theme::extra::{self, Extra};
use ui_base::theme::generated::{self, Shape, Tokens, Variant};
use ui_base::theme::label::variant_label;
use ui_base::theme::resolve::{ThemeInputs, resolve_default};
use ui_base::theme::rgba::Rgba as TokenRgba;
use ui_base::theme::Scheme;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ThemeId(u8);

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn find(key: &str) -> ThemeId {
    let mut i = 0;
    while i < generated::VARIANTS.len() {
        if same(generated::VARIANTS[i].key, key) {
            return ThemeId(i as u8);
        }
        i += 1;
    }
    panic!("unknown theme variant")
}

const fn all() -> [ThemeId; generated::VARIANTS.len()] {
    let mut out = [ThemeId(0); generated::VARIANTS.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = ThemeId(i as u8);
        i += 1;
    }
    out
}

#[allow(non_upper_case_globals)]
impl ThemeId {
    pub const OrreryLight: ThemeId = find("orrery-light");
    pub const OrreryDark: ThemeId = find("orrery-dark");
    pub const Galaxy: ThemeId = find("galaxy");
    pub const NeutralLight: ThemeId = find("neutral-light");
    pub const NeutralDark: ThemeId = find("neutral-dark");
    pub const CORE: [ThemeId; 5] = [ThemeId::OrreryLight, ThemeId::OrreryDark, ThemeId::Galaxy, ThemeId::NeutralLight, ThemeId::NeutralDark];
    pub const ALL: [ThemeId; generated::VARIANTS.len()] = all();

    pub fn variant(self) -> &'static Variant {
        &generated::VARIANTS[self.0 as usize]
    }

    pub fn as_str(self) -> &'static str {
        self.variant().key
    }

    pub fn parse(s: &str) -> Option<ThemeId> {
        if let Some(i) = generated::VARIANTS.iter().position(|v| v.key == s) {
            return Some(ThemeId(i as u8));
        }
        let def = generated::theme(s)?;
        let scheme = *def.schemes.first()?;
        let i = generated::VARIANTS.iter().position(|v| v.theme == def.id && v.scheme == scheme)?;
        Some(ThemeId(i as u8))
    }

    pub fn source(self) -> (&'static str, Scheme) {
        let v = self.variant();
        (v.theme, v.scheme)
    }

    pub fn is_dark(self) -> bool {
        self.source().1 == Scheme::Dark
    }

    pub fn is_core(self) -> bool {
        Self::CORE.contains(&self)
    }

    pub fn for_os(dark: bool) -> ThemeId {
        if dark { ThemeId::NeutralDark } else { ThemeId::NeutralLight }
    }

    pub fn display_name(self) -> String {
        variant_label(self.variant())
    }
}

pub fn theme_label(id: ThemeId, cx: &App) -> SharedString {
    if id.is_core() { t(cx, &format!("theme.{}", id.as_str())) } else { SharedString::from(id.display_name()) }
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
    pub elev: Chrome,
    pub syntax: SyntaxColors,
    pub term: TermPalette,
    pub tokens: Arc<Tokens>,
    pub shape: Shape,
    pub extra: Extra<Hsla>,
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
    pub punct: Hsla,
}

impl Global for Theme {}

static INPUTS: std::sync::RwLock<Option<ThemeInputs>> = std::sync::RwLock::new(None);

pub fn set_inputs(next: ThemeInputs) {
    if let Ok(mut g) = INPUTS.write() {
        *g = Some(next);
    }
}

fn inputs() -> ThemeInputs {
    INPUTS.read().ok().and_then(|g| g.clone()).unwrap_or_default()
}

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
        SyntaxColors { keyword: r(self.keyword), string: r(self.string), number: r(self.number), comment: r(self.comment), ty: r(self.ty), func: r(self.func), key: r(self.key), punct: r(self.punct) }
    }
}

pub fn hsla(c: Rgba8) -> Hsla {
    Rgba { r: f32::from(c.r) / 255.0, g: f32::from(c.g) / 255.0, b: f32::from(c.b) / 255.0, a: f32::from(c.a) / 255.0 }.into()
}

pub fn hsla_of(c: TokenRgba) -> Hsla {
    hsla(Rgba8::rgb(c.r(), c.g(), c.b()).with_alpha(c.a()))
}

impl Theme {
    pub fn load(id: ThemeId) -> Theme {
        let (src, scheme) = id.source();
        let map = resolve_default(src, scheme, &inputs()).unwrap_or_default();
        let tokens = Arc::new(Tokens::from_map(&map));
        let c = |v: TokenRgba| hsla_of(v);
        let t = tokens.as_ref();
        let term = term_palette::for_theme(id);
        Theme {
            id,
            canvas: c(t.canvas),
            chrome: c(t.side),
            surface: c(t.surface),
            raised: c(t.raised),
            control: c(t.control),
            ink: c(t.ink),
            ink_muted: c(t.ink_muted),
            ink_faint: c(t.ink_faint),
            line: c(t.line),
            line_strong: c(t.line_strong),
            hover: c(t.hover),
            fill: c(t.fill),
            fill_strong: c(t.fill_strong),
            accent: c(t.accent),
            on_accent: c(t.on_accent),
            focus: c(t.focus),
            working: c(t.working),
            waiting: c(t.waiting),
            done: c(t.done),
            error: c(t.error),
            idle: c(t.idle),
            scrim: c(t.scrim),
            well: hsla(term.bg),
            well_ink: hsla(term.fg),
            diff_add: c(t.diff_add),
            diff_del: c(t.diff_del),
            elev: Chrome::of_map(&map, scheme).unwrap_or_else(|| Chrome::of(t, scheme)),
            syntax: SyntaxColors {
                keyword: c(t.syn_keyword),
                string: c(t.syn_string),
                number: c(t.syn_number),
                comment: c(t.syn_comment),
                ty: c(t.syn_type),
                func: c(t.syn_func),
                key: c(t.syn_var),
                punct: hsla(term.fg),
            }
            .readable_on(c(t.surface)),
            term,
            shape: *generated::shape(src),
            extra: extra::extra(src, scheme, t).map(hsla_of),
            tokens,
        }
        .galaxy_black()
        .seamless()
    }

    fn galaxy_black(mut self) -> Theme {
        if self.id == ThemeId::Galaxy {
            let black = hsla(Rgba8::rgb(0, 0, 0));
            self.canvas = black;
            self.chrome = black;
            self.surface = black;
            self.well = black;
            self.extra = Extra { editor_surface: black, app_canvas: black, side_right: black, chat_bg: black, chat_code: black, ..self.extra };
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
    let loaded = Theme::load(id);
    super::theme_component::apply(&loaded, cx);
    cx.set_global(loaded);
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
        for id in ThemeId::CORE {
            let t = Theme::load(id);
            for bg in [t.canvas, t.surface, t.chrome] {
                assert!(contrast(t.ink, bg) >= 4.5, "{}", id.as_str());
                assert!(contrast(t.ink_faint, bg) >= 4.5, "{}", id.as_str());
            }
        }
    }

    #[test]
    fn syntax_colors_readable() {
        for id in ThemeId::CORE {
            let t = Theme::load(id);
            let s = t.syntax;
            for c in [s.keyword, s.string, s.number, s.comment, s.ty, s.func, s.key, s.punct] {
                assert!(contrast(c, t.surface) >= 3.0 && contrast(c, t.canvas) >= 3.0, "{} {:?}", id.as_str(), c);
            }
        }
    }

    #[gpui::test]
    fn switching_every_theme_does_not_panic(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            for id in ThemeId::ALL {
                set_theme(id, cx);
                assert_eq!(theme(cx).id, id);
                assert_eq!(theme(cx).shape, *generated::shape(id.source().0));
            }
        });
    }

    #[test]
    fn every_id_in_themes_json_resolves() {
        let d = ui_base::theme::resolve::db();
        for id in d.ids().chain(d.alias_ids()) {
            let t = ThemeId::parse(id).unwrap_or_else(|| panic!("{id}"));
            assert!(!t.display_name().is_empty());
        }
        assert_eq!(ThemeId::ALL.len(), 30);
    }

    #[test]
    fn ids_round_trip() {
        for id in ThemeId::ALL {
            assert_eq!(ThemeId::parse(id.as_str()), Some(id));
        }
        assert!(ThemeId::parse("dracula").is_some());
        assert_eq!(ThemeId::parse("nebula"), ThemeId::parse("mist-light"));
        assert_eq!(ThemeId::parse("no-such-theme"), None);
    }
}
