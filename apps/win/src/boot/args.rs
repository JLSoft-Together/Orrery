use crate::ui::theme::ThemeId;
use ui_base::i18n::Locale;

#[derive(Clone, Debug, PartialEq)]
pub enum SourceKind {
    Fixture,
    Load { sessions: usize, agents: usize },
    DevCore(Option<String>),
    Core,
}

pub fn default_source() -> SourceKind {
    if cfg!(feature = "host") { SourceKind::Core } else { SourceKind::DevCore(None) }
}

pub fn source_override(current: SourceKind, raw: Option<&str>) -> SourceKind {
    match raw.map(str::trim) {
        Some("dev") => SourceKind::DevCore(None),
        Some("core") => default_source(),
        Some("fixture") => SourceKind::Fixture,
        _ => current,
    }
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
    pub peers: bool,
    pub page: Option<String>,
    pub overlay: Option<String>,
    pub query: Option<String>,
    pub find: Option<String>,
    pub prefs: bool,
    pub pty: bool,
    pub tool: Option<String>,
    pub reveal: Option<String>,
    pub select: Option<String>,
    pub rail: Option<String>,
    pub compact: bool,
    pub board: bool,
    pub away: bool,
    pub focus: bool,
    pub peek: Option<String>,
    pub clash: Option<String>,
    pub disk_map: bool,
    pub agent: Option<String>,
    pub multi: Vec<String>,
}

impl Default for StartOpts {
    fn default() -> Self {
        StartOpts {
            source: default_source(),
            theme: None,
            locale: None,
            open: Vec::new(),
            shell: false,
            chat: false,
            size: (1440.0, 900.0),
            cache: true,
            peers: false,
            page: None,
            overlay: None,
            query: None,
            find: None,
            prefs: true,
            pty: false,
            tool: None,
            reveal: None,
            select: None,
            rail: None,
            compact: false,
            board: false,
            away: false,
            focus: false,
            peek: None,
            clash: None,
            disk_map: false,
            agent: None,
            multi: Vec::new(),
        }
    }
}

fn parse_size(v: &str) -> Option<(f32, f32)> {
    let (w, h) = v.split_once('x')?;
    Some((w.parse::<f32>().ok()?.clamp(640.0, 4000.0), h.parse::<f32>().ok()?.clamp(400.0, 3000.0)))
}

fn parse_load(v: &str) -> SourceKind {
    let (s, a) = v.split_once('x').unwrap_or((v, "6"));
    SourceKind::Load { sessions: s.parse::<usize>().unwrap_or(30).clamp(1, 200), agents: a.parse::<usize>().unwrap_or(6).clamp(0, 20) }
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> StartOpts {
    let mut o = StartOpts { pty: true, ..Default::default() };
    for a in args {
        let (k, v) = a.split_once('=').map_or((a.as_str(), ""), |(k, v)| (k, v));
        match k {
            "--fixture" => o.source = SourceKind::Fixture,
            "--source" => o.source = source_override(o.source, Some(v)),
            "--load" => o.source = parse_load(v),
            "--core" if !v.is_empty() => o.source = SourceKind::DevCore(Some(v.to_owned())),
            "--theme" => o.theme = ThemeId::parse(v),
            "--locale" => o.locale = Locale::parse(v),
            "--open" => o.open = v.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect(),
            "--shell" => o.shell = true,
            "--chat" => o.chat = true,
            "--no-cache" => o.cache = false,
            "--peers" => o.peers = true,
            "--page" => o.page = Some(v.to_owned()),
            "--overlay" => o.overlay = Some(v.to_owned()),
            "--query" => o.query = Some(v.to_owned()),
            "--find" => o.find = Some(v.to_owned()),
            "--no-prefs" => o.prefs = false,
            "--tool" => o.tool = Some(v.to_owned()),
            "--reveal" => o.reveal = Some(v.to_owned()),
            "--select" => o.select = Some(v.to_owned()),
            "--rail" => o.rail = Some(v.to_owned()),
            "--compact" => o.compact = true,
            "--board" => o.board = true,
            "--away" => o.away = true,
            "--focus" => o.focus = true,
            "--peek" => o.peek = Some(v.to_owned()),
            "--clash" => o.clash = Some(v.to_owned()),
            "--disk-map" => o.disk_map = true,
            "--agent" => o.agent = Some(v.to_owned()),
            "--multi" => o.multi = v.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect(),
            "--size" => o.size = parse_size(v).unwrap_or(o.size),
            _ => {}
        }
    }
    o
}

pub fn parse_env<I: IntoIterator<Item = String>>(args: I) -> StartOpts {
    let mut o = parse(args);
    let explicit = !matches!(o.source, SourceKind::Core);
    if !explicit {
        o.source = source_override(o.source, std::env::var("ORRERY_SOURCE").ok().as_deref());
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
    fn defaults_to_the_in_process_core_and_env_can_pick_dev() {
        assert_eq!(p(&[]), StartOpts { pty: true, ..Default::default() });
        assert_eq!(p(&[]).source, default_source());
        assert_eq!(source_override(SourceKind::Core, Some("dev")), SourceKind::DevCore(None));
        assert_eq!(source_override(SourceKind::Core, Some("x")), SourceKind::Core);
        assert_eq!(p(&["--source=dev"]).source, SourceKind::DevCore(None));
        assert_eq!(p(&["--source=fixture"]).source, SourceKind::Fixture);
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
        assert_eq!(p(&["--load=30x6"]).source, SourceKind::Load { sessions: 30, agents: 6 });
        assert_eq!(p(&["--load=999"]).source, SourceKind::Load { sessions: 200, agents: 6 });
        let q = p(&["--peers", "--page=inbox", "--overlay=jump", "--query=crop", "--find=orrery"]);
        assert!(q.peers);
        assert_eq!((q.page.as_deref(), q.overlay.as_deref(), q.query.as_deref(), q.find.as_deref()), (Some("inbox"), Some("jump"), Some("crop"), Some("orrery")));
        let r = p(&["--no-prefs", "--tool=files", "--reveal=src/a.rs:12"]);
        assert!(!r.prefs);
        assert_eq!((r.tool.as_deref(), r.reveal.as_deref()), (Some("files"), Some("src/a.rs:12")));
        let s = p(&["--rail=icons", "--compact", "--board", "--away", "--focus", "--peek=t", "--multi=a,b"]);
        assert_eq!((s.rail.as_deref(), s.compact, s.board, s.away, s.focus, s.peek.as_deref()), (Some("icons"), true, true, true, true, Some("t")));
        assert_eq!(s.multi, ["a", "b"]);
    }
}
