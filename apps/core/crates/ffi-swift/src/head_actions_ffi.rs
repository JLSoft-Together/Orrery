use core_vm::workspace::head_actions::{menu_keys, pinned_hidden, pinned_shown, HeadActionCtx, MenuKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum HeadActionKeyDto {
    Attach,
    Chat,
    Turn,
    Tools,
    Worktree,
    Split,
    Phone,
    Prompts,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct HeadActionCtxDto {
    pub agent: bool,
    pub attach: bool,
    pub chat: bool,
    pub turn: bool,
    pub tools: bool,
    pub phone: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HeadActionsDto {
    pub pinned: Vec<HeadActionKeyDto>,
    pub hidden: Vec<HeadActionKeyDto>,
    pub menu: Vec<HeadActionKeyDto>,
}

fn key_out(k: MenuKey) -> HeadActionKeyDto {
    match k {
        MenuKey::Attach => HeadActionKeyDto::Attach,
        MenuKey::Chat => HeadActionKeyDto::Chat,
        MenuKey::Turn => HeadActionKeyDto::Turn,
        MenuKey::Tools => HeadActionKeyDto::Tools,
        MenuKey::Worktree => HeadActionKeyDto::Worktree,
        MenuKey::Split => HeadActionKeyDto::Split,
        MenuKey::Phone => HeadActionKeyDto::Phone,
        MenuKey::Prompts => HeadActionKeyDto::Prompts,
    }
}

fn keys(list: Vec<MenuKey>) -> Vec<HeadActionKeyDto> {
    list.into_iter().map(key_out).collect()
}

#[uniffi::export]
pub fn head_actions_plan(ctx: HeadActionCtxDto, width: Option<f64>) -> HeadActionsDto {
    let c = HeadActionCtx { agent: ctx.agent, attach: ctx.attach, chat: ctx.chat, turn: ctx.turn, tools: ctx.tools, phone: ctx.phone };
    HeadActionsDto { pinned: keys(pinned_shown(&c, width)), hidden: keys(pinned_hidden(&c, width)), menu: keys(menu_keys(&c, width)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use HeadActionKeyDto as K;

    fn ctx() -> HeadActionCtxDto {
        HeadActionCtxDto { agent: true, attach: true, chat: true, turn: true, tools: true, phone: None }
    }

    #[test]
    fn wide_pane_pins_all_and_menu_keeps_demoted() {
        let p = head_actions_plan(ctx(), Some(400.0));
        assert_eq!(p.pinned, vec![K::Attach, K::Chat, K::Turn, K::Tools]);
        assert!(p.hidden.is_empty());
        assert_eq!(p.menu, vec![K::Worktree, K::Split, K::Prompts]);
    }

    #[test]
    fn narrow_pane_moves_pins_into_menu() {
        let p = head_actions_plan(ctx(), Some(210.0));
        assert_eq!(p.pinned, vec![K::Chat]);
        assert_eq!(p.hidden, vec![K::Attach, K::Turn, K::Tools]);
        assert_eq!(p.menu.first(), Some(&K::Attach));
        assert_eq!(p.menu.last(), Some(&K::Prompts));
    }

    #[test]
    fn plain_shell_gets_nothing() {
        let p = head_actions_plan(HeadActionCtxDto { agent: false, ..ctx() }, None);
        assert!(p.pinned.is_empty() && p.menu.is_empty());
        let phone = head_actions_plan(HeadActionCtxDto { phone: Some(true), ..ctx() }, None);
        assert!(phone.menu.contains(&K::Phone));
    }
}
