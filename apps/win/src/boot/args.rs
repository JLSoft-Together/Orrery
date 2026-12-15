use crate::ui::theme::ThemeId;
use ui_base::i18n::Locale;

#[derive(Clone, Debug, PartialEq)]
pub enum SourceKind {
    Fixture,
    DevCore(Option<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartOpts {
    pub source: SourceKind,
    pub theme: Option<ThemeId>,
    pub locale: Option<Locale>,
    pub open: Vec<String>,
    pub shell: bool,
    pub chat: bool,
    pub size: (f32, f32),
    pub cache: bool,
}

impl Default for StartOpts {
    fn default() -> Self {
        StartOpts { source: SourceKind::DevCore(None), theme: None, locale: None, open: Vec::new(), shell: false, chat: false, size: (1440.0, 900.0), cache: true }
    }
}

fn parse_size(v: &str) -> Option<(f32, f32)> {
    let (w, h) = v.split_once('x')?;
    Some((w.parse::<f32>().ok()?.clamp(640.0, 4000.0), h.parse::<f32>().ok()?.clamp(400.0, 3000.0)))
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> StartOpts {
    let mut o = StartOpts::default();
    for a in args {
        let (k, v) = a.split_once('=').map_or((a.as_str(), ""), |(k, v)| (k, v));
        match k {
            "--fixture" => o.source = SourceKind::Fixture,
            "--core" if !v.is_empty() => o.source = SourceKind::DevCore(Some(v.to_owned())),
            "--theme" => o.theme = ThemeId::parse(v),
            "--locale" => o.locale = Locale::parse(v),
            "--open" => o.open = v.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect(),
            "--shell" => o.shell = true,
            "--chat" => o.chat = true,
            "--no-cache" => o.cache = false,
            "--size" => o.size = parse_size(v).unwrap_or(o.size),
            _ => {}
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(v: &[&str]) -> StartOpts {
        parse(v.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn defaults_to_dev_core() {
        assert_eq!(p(&[]), StartOpts::default());
    }

    #[test]
    fn parses_flags() {
        let o = p(&["--fixture", "--theme=galaxy", "--locale=vi", "--open=a,b", "--chat", "--size=1200x800", "--bogus"]);
        assert_eq!(o.source, SourceKind::Fixture);
        assert_eq!(o.theme, Some(ThemeId::Galaxy));
        assert_eq!(o.locale, Some(Locale::Vi));
        assert_eq!(o.open, ["a", "b"]);
        assert!(o.chat);
        assert_eq!(o.size, (1200.0, 800.0));
        assert_eq!(p(&["--core=127.0.0.1:9"]).source, SourceKind::DevCore(Some("127.0.0.1:9".into())));
        assert_eq!(p(&["--size=bad"]).size, (1440.0, 900.0));
    }
}
