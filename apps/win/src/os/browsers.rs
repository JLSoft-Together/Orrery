use crate::vm::browsers::BrowserHost;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const LOCAL: &str = "http://127.0.0.1:";
const DROPPED: &str = "iexplore.exe";

#[derive(Clone, Debug, PartialEq)]
pub struct RawBrowser {
    pub name: String,
    pub exe: PathBuf,
    pub icon: Option<String>,
    pub prog_id: Option<String>,
}

impl RawBrowser {
    pub fn id(&self) -> String {
        self.exe.to_string_lossy().to_lowercase()
    }
}

fn filled(path: &str) -> Option<PathBuf> {
    let path = path.trim();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

pub fn exe_of(command: &str) -> Option<PathBuf> {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"') {
        return filled(rest.split('"').next()?);
    }
    let end = command.to_ascii_lowercase().find(".exe").map_or(command.len(), |i| i + 4);
    filled(&command[..end])
}

pub fn icon_of(spec: &str) -> Option<(PathBuf, i32)> {
    let (path, index) = match spec.rsplit_once(',').map(|(p, i)| (p, i.trim().parse::<i32>())) {
        Some((p, Ok(i))) => (p, i),
        _ => (spec, 0),
    };
    Some((filled(path.trim().trim_matches('"'))?, index))
}

fn is_dropped(exe: &Path) -> bool {
    exe.to_string_lossy().rsplit(['/', '\\']).next().is_some_and(|n| n.eq_ignore_ascii_case(DROPPED))
}

pub fn arrange(found: Vec<RawBrowser>, default_prog_id: Option<&str>) -> Vec<RawBrowser> {
    let mut seen = HashSet::new();
    let mut list: Vec<RawBrowser> = found.into_iter().filter(|b| !is_dropped(&b.exe) && seen.insert(b.id())).collect();
    list.sort_by_cached_key(|b| (default_prog_id.is_none() || b.prog_id.as_deref() != default_prog_id, b.name.to_lowercase()));
    list
}

pub fn openable(url: &str) -> bool {
    let Some((port, _)) = url.strip_prefix(LOCAL).and_then(|r| r.split_once('/')) else { return false };
    port.parse::<u16>().is_ok_and(|p| p > 0) && port.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(windows)]
pub fn host() -> Arc<dyn BrowserHost> {
    Arc::new(super::win::browsers::WinBrowsers::default())
}

#[cfg(not(windows))]
pub fn host() -> Arc<dyn BrowserHost> {
    struct NoBrowsers;
    impl BrowserHost for NoBrowsers {
        fn list(&self) -> Vec<crate::vm::browsers::Browser> {
            Vec::new()
        }
        fn open(&self, _id: &str, _url: &str) -> bool {
            false
        }
    }
    Arc::new(NoBrowsers)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(name: &str, exe: &str, prog: &str) -> RawBrowser {
        RawBrowser { name: name.into(), exe: exe.into(), icon: None, prog_id: Some(prog.into()) }
    }

    fn names(list: &[RawBrowser]) -> Vec<&str> {
        list.iter().map(|b| b.name.as_str()).collect()
    }

    fn four() -> Vec<RawBrowser> {
        vec![
            raw("Microsoft Edge", r"C:\e\msedge.exe", "MSEdgeHTM"),
            raw("Brave", r"C:\b\brave.exe", "BraveHTML"),
            raw("Internet Explorer", r"C:\i\iexplore.exe", "IE.HTTPS"),
            raw("Google Chrome", r"C:\c\chrome.exe", "ChromeHTML"),
        ]
    }

    #[test]
    fn exe_of_reads_quoted_and_bare_commands() {
        assert_eq!(exe_of(r#""C:\Program Files\A\a.exe" --x"#), Some(r"C:\Program Files\A\a.exe".into()));
        assert_eq!(exe_of(r"C:\Program Files\Internet Explorer\iexplore.exe"), Some(r"C:\Program Files\Internet Explorer\iexplore.exe".into()));
        assert_eq!(exe_of(""), None);
        assert_eq!(exe_of(r#""""#), None);
    }

    #[test]
    fn icon_of_reads_the_index() {
        assert_eq!(icon_of(r"C:\a.exe,0"), Some((r"C:\a.exe".into(), 0)));
        assert_eq!(icon_of(r"C:\a.exe,-9"), Some((r"C:\a.exe".into(), -9)));
        assert_eq!(icon_of(r#""C:\x, y\a.exe",2"#), Some((r"C:\x, y\a.exe".into(), 2)));
        assert_eq!(icon_of(r"C:\a.exe"), Some((r"C:\a.exe".into(), 0)));
        assert_eq!(icon_of(""), None);
    }

    #[test]
    fn arrange_puts_the_default_first_and_drops_ie() {
        assert_eq!(names(&arrange(four(), Some("ChromeHTML"))), ["Google Chrome", "Brave", "Microsoft Edge"]);
    }

    #[test]
    fn arrange_drops_the_same_exe_twice() {
        let twice = vec![raw("Chrome", r"C:\c\chrome.exe", "ChromeHTML"), raw("Chrome", r"c:\C\Chrome.exe", "ChromeHTML")];
        assert_eq!(arrange(twice, None).len(), 1);
    }

    #[test]
    fn arrange_without_a_known_default_sorts_by_name() {
        assert_eq!(names(&arrange(four(), Some("Other"))), ["Brave", "Google Chrome", "Microsoft Edge"]);
        assert_eq!(names(&arrange(four(), None)), ["Brave", "Google Chrome", "Microsoft Edge"]);
    }

    #[test]
    fn openable_only_takes_the_local_server() {
        assert!(openable("http://127.0.0.1:5000/t/a.html"));
        for bad in ["file:///c:/a.html", "--flag", "https://example.com", "http://127.0.0.1.example.com/", "http://127.0.0.1:5000@example.com/", "http://127.0.0.1:/x", "http://127.0.0.1:80"] {
            assert!(!openable(bad), "{bad}");
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore]
    fn this_machine_lists_edge_with_an_icon() {
        let host = host();
        let list = host.list();
        assert!(list.iter().any(|b| b.name.contains("Edge") && b.icon.is_some()));
        assert!(list.iter().all(|b| !b.id.to_lowercase().contains("iexplore")));
        assert!(!host.open("missing", "http://127.0.0.1:1/"));
    }
}
