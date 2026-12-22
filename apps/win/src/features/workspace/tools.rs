use super::layout::ToolTab;
use gpui::{AnyView, App, AppContext, Window};
use std::path::Path;

pub trait ToolPanes {
    fn create(&self, tool: &ToolTab, window: &mut Window, cx: &mut App) -> AnyView;
    fn reveal(&self, view: &AnyView, path: &str, line: Option<u32>, window: &mut Window, cx: &mut App);
    fn focus(&self, view: &AnyView, window: &mut Window, cx: &mut App) -> bool;

    fn unsaved(&self, _: &AnyView, _: &App) -> bool {
        false
    }

    fn request_close(&self, _: &AnyView, done: Box<dyn FnOnce(&mut App)>, cx: &mut App) {
        done(cx);
    }

    fn location(&self, _: &AnyView, _: &App) -> Option<(String, Option<u32>)> {
        None
    }
}

pub struct NoToolPanes;

impl ToolPanes for NoToolPanes {
    fn create(&self, _: &ToolTab, _: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| gpui::EmptyView).into()
    }

    fn reveal(&self, _: &AnyView, _: &str, _: Option<u32>, _: &mut Window, _: &mut App) {}

    fn focus(&self, _: &AnyView, _: &mut Window, _: &mut App) -> bool {
        false
    }
}

pub fn resolve_link(path: &str, cwd: Option<&str>) -> Option<(String, String)> {
    let p = Path::new(path);
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else if let Some(home) = path.strip_prefix("~/").and_then(|rest| dirs::home_dir().map(|h| h.join(rest))) {
        home
    } else {
        Path::new(cwd?).join(path)
    };
    let root = match cwd {
        Some(c) if abs.starts_with(c) => c.to_owned(),
        _ => abs.parent()?.to_string_lossy().into_owned(),
    };
    Some((root, abs.to_string_lossy().into_owned()))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn links_resolve_against_cwd() {
        assert_eq!(resolve_link("src/a.rs", Some("/r")), Some(("/r".into(), "/r/src/a.rs".into())));
        assert_eq!(resolve_link("/r/src/a.rs", Some("/r")), Some(("/r".into(), "/r/src/a.rs".into())));
        assert_eq!(resolve_link("/etc/hosts", Some("/r")), Some(("/etc".into(), "/etc/hosts".into())));
        assert_eq!(resolve_link("a.rs", None), None);
    }
}
