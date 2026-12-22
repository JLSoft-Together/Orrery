use std::fmt;

use serde::{Deserialize, Serialize};

mod target;

pub use target::{Rect, node_at, rank, screen_of, tap_point, visible_rect};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct UiNode {
    pub path: String,
    pub index: u32,
    pub text: String,
    pub resource_id: String,
    pub desc: String,
    pub class: String,
    pub package: String,
    pub bounds: (i32, i32, i32, i32),
    pub clickable: bool,
    pub long_clickable: bool,
    pub checkable: bool,
    pub enabled: bool,
    pub checked: bool,
    pub focused: bool,
    pub scrollable: bool,
    pub selected: bool,
    pub password: bool,
    #[serde(default)]
    pub focusable: Option<bool>,
}

impl fmt::Debug for UiNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiNode")
            .field("path", &self.path)
            .field("class", &self.class)
            .field("resource_id", &self.resource_id)
            .field("bounds", &self.bounds)
            .finish_non_exhaustive()
    }
}

impl UiNode {
    pub fn center(&self) -> (i32, i32) {
        let (l, t, r, b) = self.bounds;
        let mid = |x: i32, y: i32| ((i64::from(x) + i64::from(y)) / 2).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        (mid(l, r), mid(t, b))
    }
}

pub fn tappable(n: &UiNode) -> bool {
    let (l, t, r, b) = n.bounds;
    r > l && b > t && n.enabled
}

pub fn meaningful(n: &UiNode) -> bool {
    let (l, t, r, b) = n.bounds;
    if r <= l || b <= t {
        return false;
    }
    !n.text.is_empty() || !n.desc.is_empty() || !n.resource_id.is_empty() || n.clickable || n.scrollable || n.checkable
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(bounds: (i32, i32, i32, i32)) -> UiNode {
        UiNode {
            path: "0".into(),
            index: 0,
            text: "private".into(),
            resource_id: String::new(),
            desc: String::new(),
            class: "android.view.View".into(),
            package: "p".into(),
            bounds,
            clickable: false,
            long_clickable: false,
            checkable: false,
            enabled: true,
            checked: false,
            focused: false,
            scrollable: false,
            selected: false,
            password: false,
            focusable: None,
        }
    }

    #[test]
    fn center_does_not_overflow() {
        assert_eq!(node((i32::MAX - 10, i32::MAX - 4, i32::MAX, i32::MAX)).center(), (i32::MAX - 5, i32::MAX - 2));
        assert_eq!(node((i32::MIN, i32::MIN, i32::MIN + 4, i32::MIN + 2)).center(), (i32::MIN + 2, i32::MIN + 1));
    }

    #[test]
    fn tappable_needs_area_and_enabled() {
        assert!(tappable(&node((0, 0, 10, 10))));
        assert!(!tappable(&node((0, 0, 0, 10))));
        let mut off = node((0, 0, 10, 10));
        off.enabled = false;
        assert!(!tappable(&off));
        assert!(meaningful(&node((0, 0, 10, 10))));
        assert!(!format!("{off:?}").contains("private"));
    }
}
