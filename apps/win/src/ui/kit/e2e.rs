use gpui::SharedString;

#[cfg(feature = "e2e")]
pub use crate::e2e::mark::mark;

#[cfg(not(feature = "e2e"))]
pub use off::mark;

#[cfg(not(feature = "e2e"))]
mod off {
    use gpui::{AnyElement, SharedString};

    pub struct Mark;

    #[inline(always)]
    pub fn mark(_id: SharedString, _role: &'static str) -> Mark {
        Mark
    }

    impl Mark {
        #[inline(always)]
        pub fn label(self, _label: impl Into<SharedString>) -> Mark {
            self
        }

        #[inline(always)]
        pub fn value(self, _value: impl Into<SharedString>) -> Mark {
            self
        }

        #[inline(always)]
        pub fn enabled(self, _on: bool) -> Mark {
            self
        }

        #[inline(always)]
        pub fn focused(self, _on: bool) -> Mark {
            self
        }
    }

    impl IntoIterator for Mark {
        type Item = AnyElement;
        type IntoIter = std::iter::Empty<AnyElement>;

        fn into_iter(self) -> Self::IntoIter {
            std::iter::empty()
        }
    }
}

pub fn e2e_id(kind: &str, name: &str) -> SharedString {
    SharedString::from(format!("kit.{kind}.{name}"))
}

pub fn e2e_part(kind: &str, name: &str, part: &str) -> SharedString {
    SharedString::from(format!("kit.{kind}.{name}.{part}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_dotted_and_stable() {
        assert_eq!(e2e_id("button", "save"), "kit.button.save");
        assert_eq!(e2e_part("dialog", "quit", "ok"), "kit.dialog.quit.ok");
    }
}
