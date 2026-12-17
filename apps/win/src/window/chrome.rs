use gpui::{SharedString, TitlebarOptions, WindowControlArea};

pub fn icon_font(win11: bool) -> &'static str {
    if win11 { "Segoe Fluent Icons" } else { "Segoe MDL2 Assets" }
}

pub const fn own_titlebar() -> bool {
    cfg!(windows)
}

pub fn titlebar(title: impl Into<SharedString>) -> TitlebarOptions {
    TitlebarOptions { title: Some(title.into()), appears_transparent: own_titlebar(), ..Default::default() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caption {
    Minimize,
    Maximize,
    Close,
}

impl Caption {
    pub const ALL: [Caption; 3] = [Caption::Minimize, Caption::Maximize, Caption::Close];

    pub fn id(self) -> &'static str {
        match self {
            Caption::Minimize => "titlebar.minimize",
            Caption::Maximize => "titlebar.maximize",
            Caption::Close => "titlebar.close",
        }
    }

    pub fn area(self) -> WindowControlArea {
        match self {
            Caption::Minimize => WindowControlArea::Min,
            Caption::Maximize => WindowControlArea::Max,
            Caption::Close => WindowControlArea::Close,
        }
    }

    pub fn glyph(self, maximized: bool) -> &'static str {
        match self {
            Caption::Minimize => "\u{e921}",
            Caption::Maximize if maximized => "\u{e923}",
            Caption::Maximize => "\u{e922}",
            Caption::Close => "\u{e8bb}",
        }
    }

    pub fn label(self, maximized: bool) -> &'static str {
        match self {
            Caption::Minimize => "window.minimize",
            Caption::Maximize if maximized => "window.restore",
            Caption::Maximize => "window.maximize",
            Caption::Close => "window.close",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_caption_button_asks_windows_for_its_own_action() {
        let areas: Vec<_> = Caption::ALL.iter().map(|c| c.area()).collect();
        assert_eq!(areas, [WindowControlArea::Min, WindowControlArea::Max, WindowControlArea::Close]);
    }

    #[test]
    fn only_the_maximize_button_changes_when_maximized() {
        for c in Caption::ALL {
            let same = c.glyph(true) == c.glyph(false) && c.label(true) == c.label(false);
            assert_eq!(same, c != Caption::Maximize, "{c:?}");
        }
    }

    #[test]
    fn windows_10_uses_the_icon_font_it_ships() {
        assert_eq!(icon_font(true), "Segoe Fluent Icons");
        assert_eq!(icon_font(false), "Segoe MDL2 Assets");
    }

    #[test]
    fn the_system_title_stays_for_the_taskbar() {
        let t = titlebar("Orrery");
        assert_eq!(t.title.as_deref(), Some("Orrery"));
        assert_eq!(t.appears_transparent, cfg!(windows));
    }
}
