use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MenuKey {
    Attach,
    Chat,
    Turn,
    Tools,
    Worktree,
    Split,
    Phone,
    Prompts,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct HeadActionCtx {
    pub agent: bool,
    pub attach: bool,
    pub chat: bool,
    pub turn: bool,
    pub tools: bool,
    pub phone: Option<bool>,
}

pub const PINNED_ORDER: [MenuKey; 4] = [MenuKey::Attach, MenuKey::Chat, MenuKey::Turn, MenuKey::Tools];
const KEEP_FIRST: [MenuKey; 4] = [MenuKey::Chat, MenuKey::Attach, MenuKey::Turn, MenuKey::Tools];

fn has(ctx: &HeadActionCtx, k: MenuKey) -> bool {
    match k {
        MenuKey::Attach => ctx.attach,
        MenuKey::Chat => ctx.chat,
        MenuKey::Turn => ctx.turn,
        MenuKey::Tools => ctx.tools,
        _ => false,
    }
}

pub fn pinned_available(ctx: &HeadActionCtx) -> Vec<MenuKey> {
    PINNED_ORDER.into_iter().filter(|k| has(ctx, *k)).collect()
}

pub fn pinned_limit(width: Option<f64>) -> usize {
    match width {
        None => 4,
        Some(w) if w <= 0.0 || w.is_nan() => 4,
        Some(w) if w >= 320.0 => 4,
        Some(w) if w >= 260.0 => 2,
        Some(w) if w >= 200.0 => 1,
        Some(_) => 0,
    }
}

pub fn pinned_shown(ctx: &HeadActionCtx, width: Option<f64>) -> Vec<MenuKey> {
    if !ctx.agent {
        return Vec::new();
    }
    let keep: Vec<MenuKey> = KEEP_FIRST.into_iter().filter(|k| has(ctx, *k)).take(pinned_limit(width)).collect();
    PINNED_ORDER.into_iter().filter(|k| keep.contains(k)).collect()
}

pub fn pinned_hidden(ctx: &HeadActionCtx, width: Option<f64>) -> Vec<MenuKey> {
    let shown = pinned_shown(ctx, width);
    pinned_available(ctx).into_iter().filter(|k| !shown.contains(k)).collect()
}

pub fn demoted_keys(agent: bool, phone: Option<bool>) -> Vec<MenuKey> {
    match (agent, phone == Some(true)) {
        (false, _) => Vec::new(),
        (true, true) => vec![MenuKey::Worktree, MenuKey::Split, MenuKey::Phone],
        (true, false) => vec![MenuKey::Worktree, MenuKey::Split],
    }
}

pub fn menu_keys(ctx: &HeadActionCtx, width: Option<f64>) -> Vec<MenuKey> {
    if !ctx.agent {
        return Vec::new();
    }
    let mut out = pinned_hidden(ctx, width);
    out.extend(demoted_keys(ctx.agent, ctx.phone));
    out.push(MenuKey::Prompts);
    out
}
