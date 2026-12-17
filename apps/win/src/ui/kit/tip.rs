use super::tooltip::Tooltip;
use gpui::{AnyView, App, SharedString, Window, prelude::*};

pub fn tip(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| Tooltip::new(text.clone(), None)).into()
}
