use super::registry::{self, Rec};
use e2e_proto::Bounds;
use gpui::{AnyElement, IntoElement, SharedString, Styled, canvas};

pub struct Mark {
    id: SharedString,
    role: &'static str,
    label: SharedString,
    value: SharedString,
    enabled: bool,
    focused: bool,
}

pub fn mark(id: SharedString, role: &'static str) -> Mark {
    Mark { id, role, label: SharedString::default(), value: SharedString::default(), enabled: true, focused: false }
}

impl Mark {
    pub fn label(mut self, label: impl Into<SharedString>) -> Mark {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Mark {
        self.value = value.into();
        self
    }

    pub fn enabled(mut self, on: bool) -> Mark {
        self.enabled = on;
        self
    }

    pub fn focused(mut self, on: bool) -> Mark {
        self.focused = on;
        self
    }

    fn element(self) -> AnyElement {
        let Mark { id, role, label, value, enabled, focused } = self;
        canvas(
            move |b, window, cx| {
                let wid = window.window_handle().window_id();
                let bounds = Bounds { x: f64::from(f32::from(b.origin.x)), y: f64::from(f32::from(b.origin.y)), w: f64::from(f32::from(b.size.width)), h: f64::from(f32::from(b.size.height)) };
                let rec = Rec { id: id.to_string(), role: role.to_owned(), label: label.to_string(), value: value.to_string(), enabled, focused, bounds, order: 0, frame: 0 };
                registry::with(cx, |r| r.record(wid, rec));
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}

impl IntoIterator for Mark {
    type Item = AnyElement;
    type IntoIter = std::option::IntoIter<AnyElement>;

    fn into_iter(self) -> Self::IntoIter {
        Some(self.element()).into_iter()
    }
}
