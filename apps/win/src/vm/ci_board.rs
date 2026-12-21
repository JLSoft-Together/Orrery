use crate::vm::status::Status;
use gpui::{App, Global};
use std::collections::HashMap;

pub const BOARD_MAX: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardCi {
    Success,
    Failure,
    Pending,
}

impl BoardCi {
    pub fn status(self) -> Status {
        match self {
            BoardCi::Success => Status::Done,
            BoardCi::Failure => Status::Error,
            BoardCi::Pending => Status::Working,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            BoardCi::Success => "w8.ci.success",
            BoardCi::Failure => "w8.ci.failure",
            BoardCi::Pending => "w8.ci.pending",
        }
    }
}

impl BoardCi {
    pub fn short_key(self) -> &'static str {
        match self {
            BoardCi::Success => "w8.ci.short.success",
            BoardCi::Failure => "w8.ci.short.failure",
            BoardCi::Pending => "w8.ci.short.pending",
        }
    }
}

#[derive(Default)]
pub struct CiBoard {
    map: HashMap<(String, String), BoardCi>,
}

impl Global for CiBoard {}

pub fn record(cx: &mut App, repo: &str, branch: &str, state: Option<BoardCi>) {
    let board = cx.default_global::<CiBoard>();
    let key = (repo.to_owned(), branch.to_owned());
    match state {
        Some(s) => {
            if board.map.len() >= BOARD_MAX && !board.map.contains_key(&key) {
                board.map.clear();
            }
            board.map.insert(key, s);
        }
        None => {
            board.map.remove(&key);
        }
    }
}

pub fn state_of(cx: &App, repo: &str, branch: &str) -> Option<BoardCi> {
    cx.try_global::<CiBoard>().and_then(|b| b.map.get(&(repo.to_owned(), branch.to_owned())).copied())
}

pub fn worktree_key(key: &str) -> Option<(&str, &str)> {
    let rest = key.strip_prefix("w:")?;
    let (_, tail) = rest.split_once(':')?;
    tail.rsplit_once('#').filter(|(p, b)| !p.is_empty() && !b.is_empty())
}
