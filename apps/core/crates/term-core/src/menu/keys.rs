use super::parse::{TermMenu, TermMenuItem, TermMenuKind};

pub const KEY_UP: &str = "\x1b[A";
pub const KEY_DOWN: &str = "\x1b[B";
pub const KEY_ENTER: &str = "\r";
pub const KEY_SPACE: &str = " ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAfter {
    None,
    EnterOnSubmit,
    Focus,
}

impl MenuAfter {
    pub fn as_str(self) -> &'static str {
        match self {
            MenuAfter::None => "none",
            MenuAfter::EnterOnSubmit => "enter-on-submit",
            MenuAfter::Focus => "focus",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuPlan {
    pub keys: String,
    pub after: MenuAfter,
}

fn nav(menu: &TermMenu, to: usize, from_index: Option<usize>) -> Option<String> {
    let from = from_index.or_else(|| menu.items.iter().position(|i| i.selected))?;
    if to >= menu.items.len() {
        return None;
    }
    let key = if to > from { KEY_DOWN } else { KEY_UP };
    Some(key.repeat(to.abs_diff(from)))
}

pub fn plan_menu_keys(menu: &TermMenu, item: usize, from_index: Option<usize>) -> Option<MenuPlan> {
    let it: &TermMenuItem = menu.items.get(item)?;
    if it.is_submit || it.is_other {
        let keys = nav(menu, item, from_index)?;
        let after = if it.is_submit {
            MenuAfter::EnterOnSubmit
        } else {
            MenuAfter::Focus
        };
        return Some(MenuPlan { keys, after });
    }
    if menu.numbered && (1..=9).contains(&it.index) {
        return Some(MenuPlan {
            keys: it.index.to_string(),
            after: MenuAfter::None,
        });
    }
    let keys = nav(menu, item, from_index)?;
    let tail = if menu.kind == TermMenuKind::AskMulti {
        KEY_SPACE
    } else {
        KEY_ENTER
    };
    Some(MenuPlan {
        keys: format!("{keys}{tail}"),
        after: MenuAfter::None,
    })
}

pub fn plan_highlight_keys(
    menu: &TermMenu,
    item: usize,
    from_index: Option<usize>,
) -> Option<String> {
    nav(menu, item, from_index)
}

pub fn plan_confirm_keys(
    menu: &TermMenu,
    item: usize,
    from_index: Option<usize>,
) -> Option<MenuPlan> {
    let it = menu.items.get(item)?;
    if menu.kind == TermMenuKind::AskMulti || it.is_submit || it.is_other {
        return None;
    }
    plan_menu_keys(menu, item, from_index)
}

pub fn menu_layout_key(menu: &TermMenu) -> String {
    let items: Vec<String> = menu
        .items
        .iter()
        .map(|i| format!("{}:{}:{}", i.row, i.index, i.label))
        .collect();
    format!("{}|{}|{}", menu.kind.as_str(), menu.agent, items.join("|"))
}

pub fn menu_state_key(menu: &TermMenu) -> String {
    let flags: Vec<String> = menu
        .items
        .iter()
        .map(|i| {
            format!(
                "{}{}",
                if i.selected { "s" } else { "" },
                if i.checked == Some(true) { "c" } else { "" }
            )
        })
        .collect();
    format!("{}|{}", menu_layout_key(menu), flags.join(","))
}
