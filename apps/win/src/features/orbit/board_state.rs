use super::board_model::{GroupBy, projects};
use crate::vm::machines::SessionRef;
use crate::vm::orbit::OrbitSession;
use gpui::{Bounds, Pixels, Point, SharedString, UniformListScrollHandle};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub text: SharedString,
    pub error: bool,
    pub seq: u64,
}

#[derive(Default)]
pub struct BoardUi {
    pub group_by: GroupBy,
    pub project: Option<String>,
    pub frozen: Vec<String>,
    pub hovering: bool,
    pub hover_card: Option<SessionRef>,
    pub hold: crate::ui::kit::Timer,
    pub deadline: crate::ui::kit::Timer,
    pub turn: super::board_turn::TurnLoader,
    pub done_expanded: bool,
    pub notice: Option<Notice>,
    pub notice_timer: crate::ui::kit::Timer,
    pub subagents: Option<SessionRef>,
    pub edit: Option<super::edit::Edit>,
    pub refocus: bool,
    pub project_menu: Option<Point<Pixels>>,
    pub scrolls: [UniformListScrollHandle; 5],
    pub mouse: Point<Pixels>,
    pub menu_key_at: Option<(Instant, SessionRef)>,
    pub bounds: Rc<RefCell<HashMap<SessionRef, Bounds<Pixels>>>>,
}

impl BoardUi {
    pub fn project_for(&self, by: GroupBy, sessions: &[OrbitSession]) -> Option<String> {
        let p = self.project.as_ref()?;
        (by == GroupBy::Status && projects(sessions).len() > 1 && sessions.iter().any(|s| &s.project == p)).then(|| p.clone())
    }

    pub fn project_pickable(&self, by: GroupBy, sessions: &[OrbitSession]) -> bool {
        by == GroupBy::Status && projects(sessions).len() > 1
    }
}
