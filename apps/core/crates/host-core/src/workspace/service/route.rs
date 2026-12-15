use crate::workspace::actions::row_of;
use crate::workspace::WorkspaceAction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Native,
    Page,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    P3,
    P4,
    P5,
    P6,
    P7,
    P8,
    P9,
    P10,
    P11,
}

impl Phase {
    pub const ALL: [Phase; 9] = [Phase::P3, Phase::P4, Phase::P5, Phase::P6, Phase::P7, Phase::P8, Phase::P9, Phase::P10, Phase::P11];
}

pub const PHASE: Phase = Phase::P4;

pub fn route(phase: Phase, action: WorkspaceAction) -> Route {
    if phase >= row_of(action).native_from {
        Route::Native
    } else {
        Route::Page
    }
}

pub fn native_actions(phase: Phase) -> Vec<WorkspaceAction> {
    WorkspaceAction::ALL.iter().copied().filter(|a| route(phase, *a) == Route::Native).collect()
}
