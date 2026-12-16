pub const NATIVE_ROUTES: [&str; 12] = [
    "view:inbox",
    "view:orbit",
    "view:usage",
    "view:history",
    "view:files",
    "view:changes",
    "view:disk",
    "view:devices",
    "view:run",
    "dialog:settings",
    "dialog:shortcuts",
    "dialog:update",
];

pub const FORCE_WEB_MAX: usize = NATIVE_ROUTES.len();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    Native,
    Web,
}

pub const fn gate_open() -> bool {
    cfg!(debug_assertions)
}

pub fn is_native(route: &str) -> bool {
    NATIVE_ROUTES.contains(&route)
}

pub fn renderer(route: &str, force_web: &[String], gate: bool) -> Renderer {
    if !is_native(route) || (gate && force_web.iter().any(|r| r == route)) { Renderer::Web } else { Renderer::Native }
}

pub fn sanitize_force_web(v: &[String]) -> Vec<String> {
    NATIVE_ROUTES.iter().filter(|r| v.iter().any(|x| x == *r)).map(|r| (*r).to_owned()).collect()
}

pub fn set_force_web(cur: &[String], route: &str, on: bool) -> Vec<String> {
    let mut next: Vec<String> = cur.iter().filter(|r| *r != route).cloned().collect();
    if on && is_native(route) {
        next.push(route.to_owned());
    }
    sanitize_force_web(&next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn truth_table() {
        let forced = v(&["view:orbit"]);
        assert_eq!(renderer("view:orbit", &forced, true), Renderer::Web);
        assert_eq!(renderer("view:orbit", &forced, false), Renderer::Native);
        assert_eq!(renderer("view:usage", &forced, true), Renderer::Native);
        assert_eq!(renderer("view:unknown", &[], true), Renderer::Web);
        assert_eq!(renderer("view:unknown", &[], false), Renderer::Web);
    }

    #[test]
    fn toggle_dedups_sorts_and_drops_unknown() {
        let a = set_force_web(&[], "view:usage", true);
        let b = set_force_web(&a, "view:inbox", true);
        assert_eq!(b, v(&["view:inbox", "view:usage"]));
        assert_eq!(set_force_web(&b, "view:usage", true), b);
        assert_eq!(set_force_web(&b, "view:inbox", false), v(&["view:usage"]));
        assert_eq!(set_force_web(&b, "view:nope", true), b);
        assert_eq!(sanitize_force_web(&v(&["x", "view:usage", "view:usage"])), v(&["view:usage"]));
        assert_eq!(FORCE_WEB_MAX, 12);
    }
}
