use super::elevation::LayerSpec;
use super::generated::{Tokens, NATIVE};
use super::rgba::Rgba;
use super::Scheme;

macro_rules! extra {
    ($($field:ident => $key:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Extra<C = Rgba> {
            $(pub $field: C,)+
        }

        pub const EXTRA_KEYS: &[&str] = &[$($key),+];

        impl<C: Copy> Extra<C> {
            pub fn get(&self, key: &str) -> Option<C> {
                match key {
                    $($key => Some(self.$field),)+
                    _ => None,
                }
            }

            pub fn map<D>(&self, f: impl Fn(C) -> D) -> Extra<D> {
                Extra { $($field: f(self.$field),)+ }
            }
        }
    };
}

extra! {
    editor_surface => "editor-surface",
    app_canvas => "app-canvas",
    side_right => "side-right",
    toolbar_field => "toolbar-field",
    side_divider => "side-divider",
    accent_fill => "accent-fill",
    tab_divider => "tab-divider",
    tab_active_unfocused => "tab-active-unfocused",
    tab_hover => "tab-hover",
    seam => "seam",
    seam_hover => "seam-hover",
    term_divider => "term-divider",
    floating_line => "floating-line",
    panel_line => "panel-line",
    menu_line => "menu-line",
    menu_rule => "menu-rule",
    menu_hover => "menu-hover",
    menu_danger => "menu-danger",
    notice_bg => "notice-bg",
    notice_line => "notice-line",
    diff_add_bg => "diff-add-bg",
    diff_add_gutter => "diff-add-gutter",
    diff_add_word => "diff-add-word",
    diff_del_bg => "diff-del-bg",
    diff_del_gutter => "diff-del-gutter",
    diff_del_word => "diff-del-word",
    git_renamed => "git-renamed",
    git_untracked => "git-untracked",
    git_ignored => "git-ignored",
    graph_ref => "graph-ref",
    graph_remote => "graph-remote",
    graph_base => "graph-base",
    graph_1 => "graph-1",
    graph_2 => "graph-2",
    graph_3 => "graph-3",
    graph_4 => "graph-4",
    graph_5 => "graph-5",
    chat_bg => "chat-bg",
    chat_ink => "chat-ink",
    chat_strong => "chat-strong",
    chat_faint => "chat-faint",
    chat_user => "chat-user",
    chat_user_line => "chat-user-line",
    chat_code => "chat-code",
    chat_code_line => "chat-code-line",
    composer => "composer",
    composer_line => "composer-line",
    link => "link",
    unread => "unread",
    question => "question",
    working_mark => "working-mark",
    rail_hover => "rail-hover",
    rail_selected => "rail-selected",
    palette_selected => "palette-selected",
    file_selected => "file-selected",
    term_cursor => "term-cursor",
    window_close => "window-close",
    scroll_thumb => "scroll-thumb",
    scroll_thumb_hover => "scroll-thumb-hover",
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Menu,
    Popover,
    Dialog,
    Palette,
    Toast,
    Floating,
    Control,
    Card,
}

impl Layer {
    pub const ALL: [Layer; 8] = [Layer::Menu, Layer::Popover, Layer::Dialog, Layer::Palette, Layer::Toast, Layer::Floating, Layer::Control, Layer::Card];
}

#[derive(Debug)]
pub struct Shadows {
    pub menu: &'static [LayerSpec],
    pub popover: &'static [LayerSpec],
    pub dialog: &'static [LayerSpec],
    pub palette: &'static [LayerSpec],
    pub toast: &'static [LayerSpec],
    pub floating: &'static [LayerSpec],
    pub control: &'static [LayerSpec],
    pub card: &'static [LayerSpec],
}

impl Shadows {
    pub fn get(&self, layer: Layer) -> &'static [LayerSpec] {
        match layer {
            Layer::Menu => self.menu,
            Layer::Popover => self.popover,
            Layer::Dialog => self.dialog,
            Layer::Palette => self.palette,
            Layer::Toast => self.toast,
            Layer::Floating => self.floating,
            Layer::Control => self.control,
            Layer::Card => self.card,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corners {
    pub menu: u16,
    pub palette: u16,
    pub toast: u16,
}

#[derive(Debug)]
pub struct NativeDef {
    pub theme: &'static str,
    pub scheme: Scheme,
    pub extra: Extra,
    pub shadows: Shadows,
    pub corners: Corners,
}

pub fn native(theme: &str, scheme: Scheme) -> Option<&'static NativeDef> {
    NATIVE.iter().find(|n| n.theme == theme && n.scheme == scheme)
}

pub fn extra(theme: &str, scheme: Scheme, t: &Tokens) -> Extra {
    native(theme, scheme).map_or_else(|| Extra::derive(t), |n| n.extra)
}

fn faded(c: Rgba, percent: u32) -> Rgba {
    Rgba::rgba8(c.r(), c.g(), c.b(), ((u32::from(c.a()) * percent + 50) / 100) as u8)
}

impl Extra {
    pub fn derive(t: &Tokens) -> Extra {
        Extra {
            editor_surface: t.canvas,
            app_canvas: t.side,
            side_right: t.side,
            toolbar_field: t.control,
            side_divider: t.line,
            accent_fill: t.fill,
            tab_divider: t.line,
            tab_active_unfocused: t.fill,
            tab_hover: t.hover,
            seam: t.line_strong,
            seam_hover: t.focus,
            term_divider: t.line_strong,
            floating_line: t.line_strong,
            panel_line: t.line_strong,
            menu_line: t.line_strong,
            menu_rule: t.line,
            menu_hover: t.hover,
            menu_danger: t.error,
            notice_bg: t.raised,
            notice_line: t.line_strong,
            diff_add_bg: t.diff_add_soft,
            diff_add_gutter: faded(t.diff_add, 28),
            diff_add_word: faded(t.diff_add, 20),
            diff_del_bg: t.diff_del_soft,
            diff_del_gutter: faded(t.diff_del, 28),
            diff_del_word: faded(t.diff_del, 20),
            git_renamed: t.diff_mod,
            git_untracked: t.diff_add,
            git_ignored: t.ink_faint,
            graph_ref: t.cat_1,
            graph_remote: t.cat_7,
            graph_base: t.cat_2,
            graph_1: t.cat_1,
            graph_2: t.cat_2,
            graph_3: t.cat_3,
            graph_4: t.cat_4,
            graph_5: t.cat_5,
            chat_bg: t.canvas,
            chat_ink: t.ink,
            chat_strong: t.ink,
            chat_faint: t.ink_faint,
            chat_user: t.control,
            chat_user_line: t.line,
            chat_code: t.surface,
            chat_code_line: t.line,
            composer: t.control,
            composer_line: t.line_strong,
            link: t.accent,
            unread: t.accent,
            question: t.waiting,
            working_mark: t.working,
            rail_hover: t.hover,
            rail_selected: t.fill_strong,
            palette_selected: t.fill_strong,
            file_selected: t.fill_strong,
            term_cursor: t.accent,
            window_close: t.error,
            scroll_thumb: t.fill_strong,
            scroll_thumb_hover: t.line_strong,
        }
    }
}
